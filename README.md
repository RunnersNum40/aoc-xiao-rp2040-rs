# Advent of Code on the Seeed Studio XIAO RP2040

A project to solve [Advent of Code](https://adventofcode.com/) [2026](https://adventofcode.com/2026/) in Rust on the [Seeed Studio XIAO RP2040 Board](https://wiki.seeedstudio.com/XIAO-RP2040/). Solutions run on the MCU with `#[no_std]`.

## Structure

`src/main.rs` has a template for starter files. `src/bin/` has each day's solution. Inputs are embedded into the binary at compile time with `include_str` rather than being loaded in when running.

I'm using [`just`](https://just.systems/) to manage common tasks. `just run <day N>` will flash the board over USB and then display defmt logs.

## Dependencies

- [Cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html)
- [`just`](https://just.systems/man/en/installation.html)
- [defmt-print](https://crates.io/crates/defmt-print)
- [elf2uf2-rs](https://crates.io/crates/elf2uf2-rs)

## Logging

Currently I'm using my own [defmt](https://defmt.ferrous-systems.com/) logger over USB serial at [https://github.com/RunnersNum40/defmt_rp2040_usb](https://github.com/RunnersNum40/defmt_rp2040_usb). It's minimal and I'm not committing to supporting it, it's just a convenience project for this. It allocates 8 KiB of memory for a write buffer.
