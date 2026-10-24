// Link quality meter for the Uno's ATmega328P. Use with the STOCK 16U2 firmware
// (stock_uno_16u2.hex) so the USB serial monitor works. Not for HID use.
//
// Monitor at 115200. Send a character to change settings without re-uploading:
//   1=2400  2=4800  3=9600  4=19200  5=38400 baud on pin 2     0=reset counters
// Run `hidtest PORT BAUD stress` on the RS-232 PC; it sends 200 frames (2200 bytes).
// LED 13 lights whenever ANY byte arrives on pin 2 (stays on 100 ms after the last one),
// so you get a live link light even before reading the counts.
// Results print about half a second after traffic stops (printing while receiving
// would disturb SoftwareSerial). Healthy link: good=200 bad=0.
#include <SoftwareSerial.h>

SoftwareSerial link(2, 3, true);        // RX=2, inverted (RS-232 polarity)
const long BAUDS[] = {2400, 4800, 9600, 19200, 38400};
uint8_t bi = 2;

uint8_t buf[11];
uint8_t pos = 0, total = 0;
unsigned long ledOffAt = 0;
unsigned long rxBytes = 0, printedBytes = 0, good = 0, bad = 0, timeouts = 0, lastByte = 0;

void resetFrame() { pos = 0; total = 0; }

void handle(uint8_t b) {
  if (pos == 0) { if (b == 0xAA) buf[pos++] = b; return; }
  buf[pos++] = b;
  if (pos == 2) {
    if (b == 0x01) total = 11;
    else if (b == 0x02) total = 7;
    else { bad++; resetFrame(); }
    return;
  }
  if (pos == total) {
    uint8_t chk = 0;
    for (uint8_t i = 1; i < total - 1; i++) chk ^= buf[i];
    if (chk == buf[total - 1]) good++; else bad++;
    resetFrame();
  }
}

void clearCounters() {
  rxBytes = printedBytes = good = bad = timeouts = 0;
  resetFrame();
}

void setup() {
  pinMode(LED_BUILTIN, OUTPUT);
  Serial.begin(115200);
  link.begin(BAUDS[bi]);
  Serial.print(F("ready, baud=")); Serial.println(BAUDS[bi]);
}

void loop() {
  while (link.available()) {
    handle(link.read()); rxBytes++; lastByte = millis();
    digitalWrite(LED_BUILTIN, HIGH); ledOffAt = lastByte + 100;
  }
  if (ledOffAt && (long)(millis() - ledOffAt) > 0) { digitalWrite(LED_BUILTIN, LOW); ledOffAt = 0; }
  if (pos && millis() - lastByte > 50) { timeouts++; resetFrame(); }

  if (Serial.available()) {
    char c = Serial.read();
    if (c >= '1' && c <= '5') {
      bi = c - '1';
      link.end(); link.begin(BAUDS[bi]);
      clearCounters();
      Serial.print(F("baud=")); Serial.println(BAUDS[bi]);
    } else if (c == '0') { clearCounters(); Serial.println(F("counters reset")); }
  }

  if (rxBytes != printedBytes && millis() - lastByte > 500) {
    printedBytes = rxBytes;
    Serial.print(F("baud=")); Serial.print(BAUDS[bi]);
    Serial.print(F(" bytes=")); Serial.print(rxBytes);
    Serial.print(F(" good=")); Serial.print(good);
    Serial.print(F(" bad=")); Serial.print(bad);
    Serial.print(F(" timeouts=")); Serial.println(timeouts);
  }
}
