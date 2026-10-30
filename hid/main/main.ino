#include "serial.h"
#include "actuator.h"

//Setup pins and zero motor
void setup() {
    serial_setup();
    stepper_setup();
}


void loop() {
  serial_loop();
  stepper_loop();
}
