#ifndef ACTUATOR_H
#define ACTUATOR_H

void zero_stepper();

void release();

void press();
void press(int hold_ms);

void scan();
void scan(int hold_ms);

#endif
