// Runs on the Uno's ATmega328P.
// Receives inverted RS-232-level serial on pin 2, assembles complete frames,
// verifies the checksum, and only then forwards each good frame to the 16U2.
// Forwarding between frames keeps the hardware-UART interrupts from disturbing
// SoftwareSerial reception. LED 13 flashes for every good frame.
#include <SoftwareSerial.h>
#include "actuator.h"

#define UART_BAUD 115200 //Matches Firmare
#define RX_PIN 2
#define TX_PIN 3
#define RS232_INVERT true
#define BIT_STALL_TIMEOUT 50
#define LED_BLINK_MS 30
const long LINK_BAUD = 38400; //Baud for the RS-232 connection, matches rust code

SoftwareSerial link(RX_PIN, TX_PIN, RS232_INVERT);

uint8_t buf[11]; //Array of 11 Bytes
uint8_t pos = 0; //Counter for which byte in the current packet we are on
uint8_t packet_size = 0; //Number of bytes in the current packet, wastes a byte for easier indexing

//Timestamps
unsigned long lastByte = 0;
unsigned long ledOffAt = 0;

void reset() {
    pos = packet_size = 0;
}

//Setup pins and zero motor
void setup() {
    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(UART_BAUD);
    link.begin(LINK_BAUD);
    zero();
}

//Parse a single byte of recieved data
//This function does wayyy too much IMO
void handle(uint8_t b) {
    //Special case for fresh byte
    if (pos == 0) {
        //Detect 0b01010101010101
        if (b == 0xAA) {
            pos += 1; //Move to the next byte
            buf[pos] = b; //Shove er in the buffer
        }

        return; //No further parsing for byte 1
    }

    //Load byte into buffer
    pos += 1;
    buf[pos] = b;

    //Special Case for TYPE data on byte 2.
    //Notice this checks with the updated pos instead of the actual position
    if (pos == 2) {
        //Type 0x01 is an 11-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2-9 - Data
        //10 - Checksum
        if (b == 0x01) {
            packet_size = 11;
        }
        //Type 0x02 is a 7-byte packet with bytes:
        //0 - Sync
        //1 - Type
        //2-5 - Data
        //6 - Checksum
        else if (b == 0x02) {
            packet_size = 7;
        }

        //Reset on invalid TYPE
        else reset();

        return;
    }

    //Final Special case for checksum byte
    if (pos == packet_size) {
        uint8_t chk = 0;

        //Bitwise OR the non-checksum bytes together
        for (uint8_t i = 1; i < packet_size - 1; i++) {
            chk ^= buf[i];
        }

        //Ceck if our calculated checksum matches the one we recieved
        if (chk == buf[packet_size - 1]) {
            //Write data to USB
            Serial.write(buf, packet_size);

            //Toggle LED off to guarantee some blinking when data is being sent
            digitalWrite(LED_BUILTIN, HIGH);
            ledOffAt = millis() + LED_BLINK_MS;
        }
        reset();
    }
}

void loop() {
    //Loop through all recieved, buffered bytes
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
