.PHONY: build usb usb-clean clean deploy monitor setup
#use uno for actual deploy
baud := 38400
board := uno
chipset := atmega16u2
project := main
tty_port := /dev/ttyACM0
#pass hex=serial_hid.hex to flash the old prebuilt firmware
hex ?= usb/serial_hid.hex

build:
	arduino-cli compile --fqbn arduino:avr:$(board) $(project)
usb:
	$(MAKE) -C usb all
usb-clean:
	$(MAKE) -C usb clean
clean:
	doas dfu-programmer $(chipset) erase
	doas dfu-programmer $(chipset) flash stock_uno_16u2.hex
	doas dfu-programmer $(chipset) reset
	$(warning "Replug Required")
deploy: build usb
	arduino-cli upload --fqbn arduino:avr:$(board) -p $(tty_port) $(project)
	$(warning "Short the pins and confirm you see dfu in lsusb")
	read -r
	doas dfu-programmer $(chipset) erase
	doas dfu-programmer $(chipset) flash $(hex)
	doas dfu-programmer $(chipset) reset
monitor:
	arduino-cli monitor -p $(tty_port) -c baudrate=$(baud)
setup:
	arduino-cli config init

