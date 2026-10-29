// Runs on the Uno's ATmega328P.
// Receives inverted RS-232-level serial on pin 2, assembles complete frames,
// verifies the checksum, and only then forwards each good frame to the 16U2.
// Forwarding between frames keeps the hardware-UART interrupts from disturbing
// SoftwareSerial reception. LED 13 flashes for every good frame.
#include <SoftwareSerial.h>
#include "actuator.h"

#define UART_BAUD 115200 //Matches Firmare
const long LINK_BAUD = 38400;            // PC -> Uno. Must match the PC side.
SoftwareSerial link(2, 3, true);        // RX=2, inverted (RS-232 polarity)

uint8_t buf[11];                        // AA TYPE PAYLOAD... CHK (max 8-byte payload)
uint8_t pos = 0, total = 0;
unsigned long lastByte = 0, ledOffAt = 0;

void reset() {
    pos = total = 0;
}

void setup() {
    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(UART_BAUD);
    link.begin(LINK_BAUD);
    zero();
}

void handle(uint8_t b) {
    if (pos == 0) {
        if (b == 0xAA)
            buf[pos++] = b;
        return;
    }

    buf[pos++] = b;

    if (pos == 2) {                        // TYPE byte
        if (b == 0x01)
            total = 11;           // sync + type + 8 + chk
        else if (b == 0x02)
            total = 7;       // sync + type + 4 + chk
        else reset();

        return;
    }

    if (pos == total) {
        uint8_t chk = 0;

        for (uint8_t i = 1; i < total - 1; i++)
            chk ^= buf[i];

        if (chk == buf[total - 1]) {
            Serial.write(buf, total);          // good frame: forward in one burst
            digitalWrite(LED_BUILTIN, HIGH);
            ledOffAt = millis() + 30;
        }
        reset();
    }
}

void loop() {
    while (link.available()) {
        handle(link.read());
        lastByte = millis();
    }

    if (pos && millis() - lastByte > 50) {
        reset();     // stalled frame: resync
    }

    if (ledOffAt && (long)(millis() - ledOffAt) > 0) {
        digitalWrite(LED_BUILTIN, LOW);
        ledOffAt = 0;
    }
}
