#include <AccelStepper.h>

// Motor Constants
//Pin map
#define ZERO_SWITCH_PIN 12
#define IN1_PIN 8
#define IN2_PIN 10
#define IN3_PIN 9
#define IN4_PIN 11

//Position (Steps)
//Press/scan/home positions come from the host in every packet (src/actuator.rs), so they can be tuned without reflashing.
#define STEPS_PER_REVOLUTION 2048
#define DEFAULT_HOME_POSITION -800 //only used after the power-on zero, before any packet arrives
//Safe travel range: packets with positions outside it are ignored. Must match POSITION_MIN/MAX in src/actuator.rs
#define POSITION_MIN -1400
#define POSITION_MAX 0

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
static long home_position = DEFAULT_HOME_POSITION; //where RELEASE (and the end of a PRESS/SCAN) goes
static bool outputs_on = true;       //coils energized (AccelStepper enables them on construction)

///Run an action (decoded from a VALID serial code)
///PRESS and SCAN move to target and always release to home_position after hold_s seconds (0 = release as soon as we arrive)
static void move_to(uint8_t action, uint8_t hold_s, long target) {
    //Set Speed:
    if (action == ACTION_ZERO) {
        stepper.setMaxSpeed(ZERO_MAX_SPEED);
    } else {
        stepper.setMaxSpeed(RUN_MAX_SPEED);
    }
    stepper.enableOutputs();
    outputs_on = true;

    switch (action) {
        case ACTION_ZERO:
            stepper.moveTo(STEPS_PER_REVOLUTION);
            is_zeroing = true;
            return;
        case ACTION_PRESS:
        case ACTION_SCAN:
            stepper.moveTo(target);
            break;
        case ACTION_RELEASE:
            stepper.moveTo(home_position);
            return;
    }

    hold_s_cache = hold_s;
    await_arrival = true;
}

void decode_serial(const uint8_t *buf) {
    if (is_zeroing) return;
    uint8_t action = buf[2];
    if (action != ACTION_ZERO && action != ACTION_PRESS &&
        action != ACTION_RELEASE && action != ACTION_SCAN) return;
    //Payload: [action, hold_s, target lo, target hi, home lo, home hi], positions are little-endian int16
    int16_t target = (int16_t)(buf[4] | ((uint16_t)buf[5] << 8));
    int16_t home   = (int16_t)(buf[6] | ((uint16_t)buf[7] << 8));
    if (target < POSITION_MIN || target > POSITION_MAX || home < POSITION_MIN || home > POSITION_MAX) return;
    await_arrival = release_pending = false;
    hold_s_cache = 0;
    home_position = home;
    move_to(action, buf[3], target);
}

void stepper_setup() {
    pinMode(ZERO_SWITCH_PIN, INPUT_PULLUP);
    stepper.setAcceleration(MAX_ACCEL);
    move_to(ACTION_ZERO, 0, 0);
}

void stepper_loop() {
    if (is_zeroing) {
        if (!digitalRead(ZERO_SWITCH_PIN)) {
            stepper.setCurrentPosition(0);
            is_zeroing = false;
            move_to(ACTION_RELEASE, 0, 0);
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
        move_to(ACTION_RELEASE, 0, 0);
    }
    stepper.run();

    //Cut coil current at rest: idle holding current is what heats the motor and costs torque,
    //and the gearbox holds position unpowered. Coils stay on through moves, zeroing and press/scan holds.
    if (outputs_on && !is_zeroing && !await_arrival && !release_pending && stepper.distanceToGo() == 0) {
        stepper.disableOutputs();
        outputs_on = false;
    }
}
