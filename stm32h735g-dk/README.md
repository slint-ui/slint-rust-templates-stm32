# Slint Rust Template for STM32H735G-DK

A template for a Rust application that uses [Slint](https://slint.dev) for the user interface and runs on the [STM32H735G-DK](https://www.st.com/en/evaluation-tools/stm32h735g-dk.html) Discovery kit from STMicroelectronics.
The same application also runs on your computer.

## Prerequisites

- [Rust](https://www.rust-lang.org/learn/get-started)
- [probe-rs](https://probe.rs), which writes the application to the board
- On Linux, the development package of fontconfig, for example `libfontconfig-dev` on Debian and Ubuntu

## Get the Template

Download the [ZIP archive of this repository](https://github.com/slint-ui/slint-rust-templates-stm32/archive/refs/heads/main.zip), and copy the `stm32h735g-dk` directory out of it.

## Run on Your Computer

```sh
cargo run
```

## Run on the Board

Connect the board through its ST-LINK USB port, then run:

```sh
cargo run --release --target thumbv7em-none-eabihf
```

Messages printed with `defmt` appear in the terminal.

The board has 1 MB of internal flash.
If your images and fonts don't fit, put them into the 64 MB external flash by setting `SLINT_ASSET_SECTION=.slint_assets` when you build.

## Files

- `ui/app-window.slint`: the user interface
- `src/main.rs`: the application
- `src/board.rs`: the display, touch screen, clock, and memory of the board
- `memory.x`: the memory layout

## License

You can use, change, and sell the code in this template, and you don't have to keep a copyright notice for it.
The `LICENSE` file is for your application, not for this template.
It's an MIT license to fill in: add the year and your name, or replace the file with the license you choose.

Slint has its own licenses, some of them free of charge. See [Slint's licensing options](https://slint.dev/pricing).

## Next Steps

We hope that this template helps you get started, and that you enjoy exploring making user interfaces with Slint. To learn more
about the Slint APIs and the `.slint` markup language, check out our [online documentation](https://slint.dev/docs).

Don't forget to edit this readme to replace it by yours, and edit the `name =` field in `Cargo.toml` to match the name of your
project.
