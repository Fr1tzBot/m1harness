## hid code

### Summary
this code runs on an arduino uno r3, receives input from an rs232 port on the main controller.

### Wiring:
- Pin 5 on the DB9 connector (GND) is tied to the arduino ground
- Pin 3 on the DB9 connector (TXD) is connected to pin 2 on the arduino with a 20K ohm resistor
- An IN4148 diode on ground, with its cathode on arduino pin 2

### Notes:
- this is an incredibly overcomplicated way of doing this, and only persists because I don't have any microcontrollers with proper USB chips.
- even just a usb-serial cable would make this 10x easier

