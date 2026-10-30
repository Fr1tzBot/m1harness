#include <AccelStepper.h>

// Motor Constants
#define STEPS_PER_REVOLUTION 2048
#define PRESSED_POSITION -1100
#define HOME_POSITION -800
#define SCAN_POSITION -1070
#define ZERO_SPEED 2
#define DEFAULT_SPEED 1
#define MAX_ACCEL 500.0

//Pin map
#define ZERO_SWITCH_PIN 12
#define IN1_PIN 8
#define IN2_PIN 10
#define IN3_PIN 9
#define IN4_PIN 11

#define ACTION_ZERO 0x01
#define ACTION_PRESS 0x02
#define ACTION_RELEASE 0x04
#define ACTION_SCAN 0x08


// Pins entered in sequence IN1-IN3-IN2-IN4 for proper step sequence
AccelStepper stepper(
        AccelStepper::FULL4WIRE,
        IN1_PIN,
        IN2_PIN,
        IN3_PIN,
        IN4_PIN);
unsigned long release_time = 0;

static void move_to(uint8_t action, uint8_t hold_ms) {
    //Set Speed:
    if (action == ACTION_ZERO) {
        stepper.setSpeed(ZERO_SPEED);
    } else {
        stepper.setSpeed(DEFAULT_SPEED);
    }

    switch (action) {
        case ACTION_ZERO:
            stepper.moveTo(STEPS_PER_REVOLUTION);
            break;
        case ACTION_PRESS:
            stepper.moveTo(PRESSED_POSITION);
            break;
        case ACTION_RELEASE:
            stepper.moveTo(HOME_POSITION);
            break;
        case ACTION_SCAN:
            stepper.moveTo(SCAN_POSITION);
            break;
    }

    if (hold_ms > 0) {
        release_time = millis() + hold_ms;
    }
}

//This can hang indefinitely, need some kind of scheduling
void decode_serial(uint8_t buf[11]) {
    uint8_t action = buf[3];
    uint8_t duration_ms = buf[4];
    move_to(action, duration_ms);
}

void stepper_setup() {
    pinMode(ZERO_SWITCH_PIN, INPUT); //Can use internal pull up here
    stepper.setMaxSpeed(STEPS_PER_REVOLUTION * 0.25);
    stepper.setAcceleration(MAX_ACCEL);
    move_to(ACTION_ZERO, 0);
}

void stepper_loop() {
    if (digitalRead(ZERO_SWITCH_PIN)) {
        stepper.setCurrentPosition(0);
    }
    if (millis() >= release_time && release_time != 0) {
        move_to(ACTION_RELEASE, 0);
        release_time = 0;
    }
    stepper.run();
}
