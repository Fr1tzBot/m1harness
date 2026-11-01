/*
 * Serial -> USB HID bridge for the ATmega16U2 on an Arduino Uno R3.
 * Based on the LUFA KeyboardMouse class-driver demo.
 *
 * UART (USART1, 115200 8N1) receives frames from the 328P:
 *   [0xAA] [TYPE] [PAYLOAD...] [XOR of TYPE and PAYLOAD]
 *   TYPE 0x01: keyboard, 8 bytes  [mods, 0, k1..k6]
 *   TYPE 0x02: mouse,    4 bytes  [buttons, dx, dy, wheel] (int8)
 *   TYPE 0x08: abs mouse, 6 bytes [buttons, x lo, x hi, y lo, y hi, wheel] (x/y uint16 0..32767)
 */

#include <avr/io.h>
#include <avr/wdt.h>
#include <avr/power.h>
#include <avr/interrupt.h>
#include <stdbool.h>
#include <string.h>

#include "Descriptors.h"
#include <LUFA/Drivers/USB/USB.h>
#include <LUFA/Platform/Platform.h>

#define UART_BAUD   115200UL
#define SYNC_BYTE   0xAA
#define TYPE_KEY    0x01
#define TYPE_MOUSE  0x02
#define TYPE_MOUSE_ABS 0x08
#define ABS_MAX     32767

typedef struct
{
	uint8_t Button;
	int8_t  X;
	int8_t  Y;
	int8_t  Wheel;
} ATTR_PACKED Mouse4Report_t;

typedef struct
{
	uint8_t  Button;
	uint16_t X; /* little-endian on AVR, same as the wire format */
	uint16_t Y;
	int8_t   Wheel;
} ATTR_PACKED AbsMouseReport_t;

/* ---- UART receive ring buffer (filled in ISR) ---- */
#define RX_SIZE 128 /* power of two */
static volatile uint8_t rx_buf[RX_SIZE];
static volatile uint8_t rx_head, rx_tail;

ISR(USART1_RX_vect)
{
	uint8_t b = UDR1;
	uint8_t next = (rx_head + 1) & (RX_SIZE - 1);
	if (next != rx_tail) { rx_buf[rx_head] = b; rx_head = next; }
	/* if full, drop the byte; the parser will resync on the next 0xAA */
}

static void uart_init(void)
{
	UBRR1  = (F_CPU / (8UL * UART_BAUD)) - 1; /* U2X mode */
	UCSR1A = (1 << U2X1);
	UCSR1B = (1 << RXEN1) | (1 << RXCIE1);
	UCSR1C = (1 << UCSZ11) | (1 << UCSZ10);   /* 8N1 */
}

static bool uart_get(uint8_t* out)
{
	if (rx_head == rx_tail) return false;
	*out = rx_buf[rx_tail];
	rx_tail = (rx_tail + 1) & (RX_SIZE - 1);
	return true;
}

/* ---- Current reports, updated by the parser ---- */
static USB_KeyboardReport_Data_t KeyboardState;
static Mouse4Report_t            MouseState;      /* buttons persist; motion is one-shot */
static volatile bool             MousePending;    /* a new mouse report must be sent */
static AbsMouseReport_t          AbsMouseState;   /* buttons + position persist; wheel is one-shot */
static volatile bool             AbsMousePending; /* a new absolute mouse report must be sent */

/* ---- Frame parser (non-blocking, one byte at a time) ---- */
static void parse_byte(uint8_t b)
{
	static uint8_t buf[9];   /* buf[0]=TYPE, buf[1..need]=payload */
	static uint8_t pos = 0, need = 0;

	if (pos == 0)
	{
		if (b == SYNC_BYTE) pos = 1;
		return;
	}
	if (pos == 1)
	{
		buf[0] = b;
		need = (b == TYPE_KEY) ? 8 : (b == TYPE_MOUSE) ? 4 : (b == TYPE_MOUSE_ABS) ? 6 : 0;
		pos = need ? 2 : 0;
		return;
	}
	if (pos - 2 < need)
	{
		buf[pos - 1] = b;
		pos++;
		return;
	}

	/* This byte is the checksum */
	uint8_t chk = buf[0];
	for (uint8_t i = 1; i <= need; i++) chk ^= buf[i];

	if (chk == b)
	{
		if (buf[0] == TYPE_KEY)
		{
			KeyboardState.Modifier = buf[1];
			KeyboardState.Reserved = 0;
			memcpy(KeyboardState.KeyCode, &buf[3], 6);
		}
		else if (buf[0] == TYPE_MOUSE)
		{
			MouseState.Button = buf[1] & 0x07;
			/* accumulate motion so a burst of frames isn't lost between USB polls */
			int16_t x = MouseState.X + (int8_t)buf[2];
			int16_t y = MouseState.Y + (int8_t)buf[3];
			int16_t w = MouseState.Wheel + (int8_t)buf[4];
			MouseState.X     = x < -127 ? -127 : x > 127 ? 127 : x;
			MouseState.Y     = y < -127 ? -127 : y > 127 ? 127 : y;
			MouseState.Wheel = w < -127 ? -127 : w > 127 ? 127 : w;
			MousePending = true;
		}
		else if (buf[0] == TYPE_MOUSE_ABS)
		{
			AbsMouseState.Button = buf[1] & 0x07;
			/* position is absolute, so the newest frame wins */
			uint16_t x = buf[2] | ((uint16_t)buf[3] << 8);
			uint16_t y = buf[4] | ((uint16_t)buf[5] << 8);
			int16_t  w = AbsMouseState.Wheel + (int8_t)buf[6];
			AbsMouseState.X     = x > ABS_MAX ? ABS_MAX : x;
			AbsMouseState.Y     = y > ABS_MAX ? ABS_MAX : y;
			AbsMouseState.Wheel = w < -127 ? -127 : w > 127 ? 127 : w;
			AbsMousePending = true;
		}
	}
	pos = 0;
	/* A frame that failed its checksum is simply discarded. */
	if (chk != b && b == SYNC_BYTE) pos = 1;
}

/* ---- HID interfaces ---- */
static uint8_t PrevKeyboardHIDReportBuffer[sizeof(USB_KeyboardReport_Data_t)];
static uint8_t PrevMouseHIDReportBuffer[sizeof(Mouse4Report_t)];
static uint8_t PrevAbsMouseHIDReportBuffer[sizeof(AbsMouseReport_t)];

USB_ClassInfo_HID_Device_t Keyboard_HID_Interface =
{
	.Config =
	{
		.InterfaceNumber        = INTERFACE_ID_Keyboard,
		.ReportINEndpoint       =
		{
			.Address            = KEYBOARD_IN_EPADDR,
			.Size               = HID_EPSIZE,
			.Banks              = 1,
		},
		.PrevReportINBuffer     = PrevKeyboardHIDReportBuffer,
		.PrevReportINBufferSize = sizeof(PrevKeyboardHIDReportBuffer),
	},
};

USB_ClassInfo_HID_Device_t Mouse_HID_Interface =
{
	.Config =
	{
		.InterfaceNumber        = INTERFACE_ID_Mouse,
		.ReportINEndpoint       =
		{
			.Address            = MOUSE_IN_EPADDR,
			.Size               = HID_EPSIZE,
			.Banks              = 1,
		},
		.PrevReportINBuffer     = PrevMouseHIDReportBuffer,
		.PrevReportINBufferSize = sizeof(PrevMouseHIDReportBuffer),
	},
};

USB_ClassInfo_HID_Device_t AbsMouse_HID_Interface =
{
	.Config =
	{
		.InterfaceNumber        = INTERFACE_ID_AbsMouse,
		.ReportINEndpoint       =
		{
			.Address            = ABSMOUSE_IN_EPADDR,
			.Size               = HID_EPSIZE,
			.Banks              = 1,
		},
		.PrevReportINBuffer     = PrevAbsMouseHIDReportBuffer,
		.PrevReportINBufferSize = sizeof(PrevAbsMouseHIDReportBuffer),
	},
};

static void SetupHardware(void)
{
	MCUSR &= ~(1 << WDRF);
	wdt_disable();
	clock_prescale_set(clock_div_1);

	uart_init();
	USB_Init();
}

int main(void)
{
	SetupHardware();
	GlobalInterruptEnable();

	for (;;)
	{
		uint8_t b;
		while (uart_get(&b)) parse_byte(b);

		HID_Device_USBTask(&Keyboard_HID_Interface);
		HID_Device_USBTask(&Mouse_HID_Interface);
		HID_Device_USBTask(&AbsMouse_HID_Interface);
		USB_USBTask();
	}
}

void EVENT_USB_Device_ConfigurationChanged(void)
{
	HID_Device_ConfigureEndpoints(&Keyboard_HID_Interface);
	HID_Device_ConfigureEndpoints(&Mouse_HID_Interface);
	HID_Device_ConfigureEndpoints(&AbsMouse_HID_Interface);
	USB_Device_EnableSOFEvents();
}

void EVENT_USB_Device_ControlRequest(void)
{
	HID_Device_ProcessControlRequest(&Keyboard_HID_Interface);
	HID_Device_ProcessControlRequest(&Mouse_HID_Interface);
	HID_Device_ProcessControlRequest(&AbsMouse_HID_Interface);
}

void EVENT_USB_Device_StartOfFrame(void)
{
	HID_Device_MillisecondElapsed(&Keyboard_HID_Interface);
	HID_Device_MillisecondElapsed(&Mouse_HID_Interface);
	HID_Device_MillisecondElapsed(&AbsMouse_HID_Interface);
}

bool CALLBACK_HID_Device_CreateHIDReport(USB_ClassInfo_HID_Device_t* const HIDInterfaceInfo,
                                         uint8_t* const ReportID,
                                         const uint8_t ReportType,
                                         void* ReportData,
                                         uint16_t* const ReportSize)
{
	if (HIDInterfaceInfo == &Keyboard_HID_Interface)
	{
		memcpy(ReportData, &KeyboardState, sizeof(KeyboardState));
		*ReportSize = sizeof(USB_KeyboardReport_Data_t);
		return false; /* the class driver sends it only when it changes */
	}

	if (HIDInterfaceInfo == &AbsMouse_HID_Interface)
	{
		if (!AbsMousePending)
		{
			*ReportSize = 0;
			return false;
		}

		AbsMouseReport_t abs_out;
		uint8_t abs_sreg = SREG;
		cli();
		abs_out = AbsMouseState;
		AbsMouseState.Wheel = 0; /* wheel is one-shot, position and buttons persist */
		AbsMousePending = false;
		SREG = abs_sreg;

		/* Non-boot interface, always the full report */
		*ReportSize = sizeof(AbsMouseReport_t);
		memcpy(ReportData, &abs_out, *ReportSize);
		return true;
	}

	/* Mouse */
	if (!MousePending)
	{
		*ReportSize = 0;
		return false;
	}

	Mouse4Report_t out;
	uint8_t sreg = SREG;
	cli();
	out = MouseState;
	MouseState.X = MouseState.Y = MouseState.Wheel = 0; /* motion is one-shot */
	MousePending = false;
	SREG = sreg;

	/* Boot protocol (e.g. BIOS) expects the 3-byte report */
	*ReportSize = HIDInterfaceInfo->State.UsingReportProtocol ? sizeof(Mouse4Report_t) : 3;
	memcpy(ReportData, &out, *ReportSize);
	return true;
}

void CALLBACK_HID_Device_ProcessHIDReport(USB_ClassInfo_HID_Device_t* const HIDInterfaceInfo,
                                          const uint8_t ReportID,
                                          const uint8_t ReportType,
                                          const void* ReportData,
                                          const uint16_t ReportSize)
{
	/* Keyboard LED state from the host is ignored. */
}
