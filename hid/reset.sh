#!/usr/bin/env bash

doas dfu-programmer atmega16u2 erase
doas dfu-programmer atmega16u2 flash stock_uno_16u2.hex
doas dfu-programmer atmega16u2 reset

printf "Now Replug and press enter..."
read

arduino-cli compile --fqbn arduino:avr:uno uno_relay
arduino-cli upload --fqbn arduino:avr:uno -p /dev/ttyACM0 uno_relay

printf "Short the pins and confirm in lsusb, then press enter..."
read

doas dfu-programmer atmega16u2 erase
doas dfu-programmer atmega16u2 flash serial_hid.hex
doas dfu-programmer atmega16u2 reset
