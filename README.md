# ESP32 from Scratch

This repository contains the bare minimum to get something running on an ESP32 chip from scratch.

In the `blinky` directory you can find the minimum code required to blink an LED. The peripheral registers are manually configured without any external libraries or SDKs.
The address of the registers can be found in the [ESP32 Technical Reference Manual](https://documentation.espressif.com/esp32_technical_reference_manual_en.pdf).
In addition, a linker script is provided to correctly place the code in memory.

The main project is a tool written in Rust following the [esp32 serial protocol specification](https://docs.espressif.com/projects/esptool/en/latest/esp32/advanced-topics/serial-protocol.html).
The tool is meant to be an alternative to `esptool.py`; howerever, it is still a work in progress and can only echo out serial to stdout or send SYNC packets which is required to do any other commands in the future.

## Requirements

- Rust toolchain with `cargo` to monitor the serial output however not required to flash the chip
- ESP-IDF for `esptool.py` to flash and convert ELF to ESP binary format, and the build tools like `xtensa-esp32-elf-gcc`
