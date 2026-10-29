#include <Stepper.h>

// Motor Constants
#define STEPS_PER_REVOLUTION 2048
#define PRESSED_POSITION -1100
#define HOME_POSITION -800
#define SCAN_POSITION -1070
#define ZERO_SPEED 2
#define ZERO_STEPS 6
#define DEFAULT_SPEED 1

//Pin map
#define ZERO_SWITCH_PIN 12
#define IN1_PIN 8
#define IN2_PIN 10
#define IN3_PIN 9
#define IN4_PIN 11

//Global Variables
int position = 0;
bool has_zeroed = false;


// Pins entered in sequence IN1-IN3-IN2-IN4 for proper step sequence
Stepper stepper = Stepper(
        STEPS_PER_REVOLUTION,
        IN1_PIN,
        IN2_PIN,
        IN3_PIN,
        IN4_PIN
        );

void zero_stepper() {
    pinMode(ZERO_SWITCH_PIN, INPUT);
    stepper.setSpeed(ZERO_SPEED);
    while (!digitalRead(ZERO_SWITCH_PIN))
        stepper.step(ZERO_STEPS);
    position = 0;
    has_zeroed = true;
    Serial.println("Zeroed.");
}

static void move(int pos, int speed) {
    if (!has_zeroed) zero_stepper();
    stepper.setSpeed(speed);
    stepper.step(pos-position);
    position = pos;
}

static void move(int pos) { move(pos, DEFAULT_SPEED); }
void release() { move(HOME_POSITION); }

void press() { move(PRESSED_POSITION); }
void press(int hold_ms) {
    press();
    delay(hold_ms);
    release();
}

void scan() { move(SCAN_POSITION); }
void scan(int hold_ms) {
    scan();
    delay(hold_ms);
    release();
}

//This can hang indefinitely, need some kind of scheduling
void decode_serial(uint8_t buf[11]) {
    uint8_t action = buf[3];
    uint8_t duration_ms = buf[4];
    switch (action) {
        case 0x01:
            zero_stepper();
            break;
        case 0x02:
            press(duration_ms);
            break;
        case 0x03:
            release();
            break;
        case 0x04:
            scan(duration_ms);
            break;
    }
}
