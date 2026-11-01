// Runs on the Uno's ATmega328P.
// Receives inverted RS-232-level serial on pin 2, assembles complete frames,
// verifies the checksum, and only then forwards each good frame to the 16U2.
// Forwarding between frames keeps the hardware-UART interrupts from disturbing
// SoftwareSerial reception. LED 13 flashes for every good frame.

#include <SoftwareSerial.h>
#include "actuator.h"

#define UART_BAUD 115200 //Matches Firmware
#define RX_PIN 2
#define TX_PIN 3
#define RS232_INVERT true
#define BIT_STALL_TIMEOUT 50
#define LED_BLINK_MS 30
const long LINK_BAUD = 38400; //Baud for the RS-232 connection, matches rust code

SoftwareSerial link(RX_PIN, TX_PIN, RS232_INVERT);

uint8_t buf[11]; //Array of 11 Bytes
uint8_t pos = 0; //Counter for which byte in the current packet we are on
uint8_t packet_size = 0; //Number of bytes in the current packet

//Timestamps
unsigned long lastByte = 0;
unsigned long ledOffAt = 0;

static void reset() {
    pos = packet_size = 0;
}

void serial_setup() {

    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(UART_BAUD);
    link.begin(LINK_BAUD);
}

//Parse a single byte of received data
static void handle(uint8_t b) {
    //Special case for SYNC on a fresh packet
    if (pos == 0) {
        //Detect 0b10101010
        if (b == 0xAA) {
            buf[pos++] = b; //Shove er in the buffer
        }

        return; //No further parsing for byte 1
    }

    //Load byte into buffer
    buf[pos++] = b;

    //Special Case for TYPE data
    //Notice this checks with the updated pos instead of the actual position
    if (pos == 2) {
        //Type 0x01 - Keyboard is an 11-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2-9 - Data (HID encoded)
        //10 - Checksum
        if (b == 0x01) { //Keyboard Packet
            packet_size = 11;
        }
        //Type 0x02 - Mouse is a 7-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2-5 - Data (HID Encoded)
        //6 - Checksum
        else if (b == 0x02) {
            packet_size = 7;
        }
        //Type 0x04 - Actuator is a 9-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2 - Action (Zero, Press, Release, Scan)
        //3 - Duration as a u8
        //4-5 - Target position as a little-endian int16 (Press/Scan)
        //6-7 - Home position as a little-endian int16 (where Release/Zero and the end of Press/Scan go)
        //8 - Checksum
        else if (b == 0x04) {
            packet_size = 9;
        }
        //Type 0x08 - Absolute Mouse is a 9-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2 - Buttons
        //3-4 - X as a little-endian u16 (0-32767)
        //5-6 - Y as a little-endian u16 (0-32767)
        //7 - Wheel as an i8
        //8 - Checksum
        else if (b == 0x08) {
            packet_size = 9;
        }

        //Reset on invalid TYPE
        else reset();

        return;
    }

    //Final Special case for checksum byte
    if (pos == packet_size) {
        uint8_t chk = 0;

        //Bitwise XOR the non-checksum bytes together
        for (uint8_t i = 1; i < packet_size - 1; i++) {
            chk ^= buf[i];
        }

        //Check if our calculated checksum matches the one we received
        if (chk == buf[packet_size - 1]) {
            switch (buf[1]) {
              case 0x01:
              case 0x02:
              case 0x08:
                  //Write data to USB
                  Serial.write(buf, packet_size);
                  break;
              case 0x04:
                  decode_serial(buf);
                  break;
            }

            //Toggle LED on to guarantee some blinking when data is being sent
            digitalWrite(LED_BUILTIN, HIGH);
            ledOffAt = millis() + LED_BLINK_MS;
        }
        reset();
    }
}

void serial_loop() {
    //Loop through all received, buffered bytes
    while (link.available() > 0) {
        handle(link.read());
        lastByte = millis(); //Store the timestamp of this byte
    }

    //Stall mid-byte detection
    if (pos > 0 && millis() - lastByte > BIT_STALL_TIMEOUT) {
        reset();
    }

    //Toggle led Off whenever we are between byte reads
    if (ledOffAt > 0 && (long)(millis() - ledOffAt) > 0) {
        digitalWrite(LED_BUILTIN, LOW);
        ledOffAt = 0;
    }
}

