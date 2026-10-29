#include "serial.h"
#include "actuator.h"

//Setup pins and zero motor
void setup() {
    serial_setup();
    zero_stepper();
}


void loop() {
  serial_loop();
}
