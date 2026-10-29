#ifndef ACTUATOR_H
#define ACTUATOR_H

void zero();

void move(int pos, int speed);
void move(int pos);

void release();

void press();
void press(int hold_ms);

void scan();
void scan(int hold_ms);

#endif
