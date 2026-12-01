//! Template for solutions

#![no_std]
#![no_main]
#![allow(unused_variables, unused_imports)]

use defmt::{debug, error, info, warn};
use defmt_rp2040_usb::{StringDescriptors, UsbVidPid};
use panic_probe as _;
use seeeduino_xiao_rp2040::{XOSC_CRYSTAL_FREQ, entry, hal, hal::pac};

const INPUT: &str = include_str!("../inputs/00.in");

#[entry]
fn main() -> ! {
    let mut peripherals = pac::Peripherals::take().unwrap();
    let clocks = hal::clocks::init_clocks_and_plls(
        XOSC_CRYSTAL_FREQ,
        peripherals.XOSC,
        peripherals.CLOCKS,
        peripherals.PLL_SYS,
        peripherals.PLL_USB,
        &mut peripherals.RESETS,
        &mut hal::Watchdog::new(peripherals.WATCHDOG),
    )
    .unwrap();

    defmt_rp2040_usb::init(
        peripherals.USBCTRL_REGS,
        peripherals.USBCTRL_DPRAM,
        clocks.usb_clock,
        true,
        &mut peripherals.RESETS,
        UsbVidPid(0x16c0, 0x27dd),
        StringDescriptors::default(),
    );

    cortex_m::asm::delay(XOSC_CRYSTAL_FREQ * 10);
    info!("Input: {}", INPUT);

    loop {
        core::hint::spin_loop();
    }
}
