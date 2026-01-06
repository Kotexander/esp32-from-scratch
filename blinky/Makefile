blinky.elf: blinky.c
	xtensa-esp32-elf-gcc blinky.c -Wall -Wextra -nostdlib -O3 -T link.ld -o blinky.elf

blinky.bin: blinky.elf
	esptool.py --chip esp32 elf2image blinky.elf --flash_size 4MB --flash_mode dio --flash_freq 40m


# Helper commands
.PHONY: flash dump image_info readelf clean

flash: blinky.bin
	esptool.py write_flash 0x1000 blinky.bin
	cargo run -- -m

dump: blinky.elf
	xtensa-esp32-elf-objdump blinky.elf -d -m xtensa -S

image_info: blinky.bin
	esptool.py --chip esp32 image_info blinky.bin --version 2

readelf: blinky.elf
	xtensa-esp32-elf-readelf -a blinky.elf

clean:
	rm -f blinky.elf blinky.bin
