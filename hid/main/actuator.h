#ifndef ACTUATOR_H
#define ACTUATOR_H

void decode_serial(uint8_t buf[11]);

void stepper_setup();
void stepper_loop();

#endif
