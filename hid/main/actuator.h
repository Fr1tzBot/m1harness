#ifndef ACTUATOR_H
#define ACTUATOR_H

#include <stdint.h>

void decode_serial(const uint8_t *buf);

void stepper_setup();
void stepper_loop();

#endif
