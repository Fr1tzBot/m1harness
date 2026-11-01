#include <AccelStepper.h>

// Motor Constants
//Pin map
#define ZERO_SWITCH_PIN 12
#define IN1_PIN 8
#define IN2_PIN 10
#define IN3_PIN 9
#define IN4_PIN 11

//Position (Steps)
#define STEPS_PER_REVOLUTION 2048
#define PRESSED_POSITION -1100
#define HOME_POSITION -800
#define SCAN_POSITION -1070

//Speed (Steps/Second)
#define ZERO_MAX_SPEED 69 //Yes really
#define RUN_MAX_SPEED 35

//Acceleration (Seps/Sec^2)
#define MAX_ACCEL 500.0

//Serial Action Codes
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
static unsigned long release_time = 0;
static uint8_t hold_s_cache = 0;
static bool await_arrival = false;   //PRESS/SCAN sent, release timer starts once we reach position
static bool release_pending = false; //release timer armed
static bool is_zeroing = false;

///Move to a given position (decoded from a VALID serial code)
///PRESS and SCAN always release after hold_s seconds (0 = release as soon as we arrive)
static void move_to(uint8_t action, uint8_t hold_s) {
    //Set Speed:
    if (action == ACTION_ZERO) {
        stepper.setMaxSpeed(ZERO_MAX_SPEED);
    } else {
        stepper.setMaxSpeed(RUN_MAX_SPEED);
    }

    switch (action) {
        case ACTION_ZERO:
            stepper.moveTo(STEPS_PER_REVOLUTION);
            is_zeroing = true;
            return;
        case ACTION_PRESS:
            stepper.moveTo(PRESSED_POSITION);
            break;
        case ACTION_RELEASE:
            stepper.moveTo(HOME_POSITION);
            return;
        case ACTION_SCAN:
            stepper.moveTo(SCAN_POSITION);
            break;
    }

    hold_s_cache = hold_s;
    await_arrival = true;
}

void decode_serial(const uint8_t *buf) {
    if (is_zeroing) return;
    uint8_t action = buf[2];
    if (action != ACTION_ZERO && action != ACTION_PRESS &&
        action != ACTION_RELEASE && action != ACTION_SCAN) return;
    await_arrival = release_pending = false;
    hold_s_cache = 0;
    move_to(action, buf[3]);
}

void stepper_setup() {
    pinMode(ZERO_SWITCH_PIN, INPUT_PULLUP);
    stepper.setAcceleration(MAX_ACCEL);
    move_to(ACTION_ZERO, 0);
}

void stepper_loop() {
    if (is_zeroing) {
        if (!digitalRead(ZERO_SWITCH_PIN)) {
            stepper.setCurrentPosition(0);
            is_zeroing = false;
            move_to(ACTION_RELEASE, 0);
        } else if (stepper.distanceToGo() == 0) {
            //Intentional hard stop: halts HID relaying too, so nothing keeps driving the
            //machine unattended with an uncalibrated actuator that could cause damage
            stepper.disableOutputs();
            exit(1);
        }
    }

    if (await_arrival && stepper.distanceToGo() == 0) {
        release_time = millis() + ((unsigned long)hold_s_cache*1000);
        await_arrival = false;
        release_pending = true;
    } else if (release_pending && (long)(millis() - release_time) >= 0) {
        release_pending = false;
        move_to(ACTION_RELEASE, 0);
    }
    stepper.run();
}
