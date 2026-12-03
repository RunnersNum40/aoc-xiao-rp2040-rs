#![no_std]
#![no_main]

use core::{fmt::Debug, hash::Hash};
use defmt::info;
use defmt_rp2040_usb::{StringDescriptors, UsbVidPid};
use heapless::index_map::FnvIndexMap;
use panic_probe as _;
use seeeduino_xiao_rp2040::{XOSC_CRYSTAL_FREQ, entry, hal, hal::pac};

use rp2040_aoc::round_to_power_of_two;

const INPUT: &str = include_str!("../../inputs/02.in");
const COLORS: [u8; 6] = *b"roygbv";

/// Number of steps to a new waypoint
const fn steps_to(current: u8, next: u8) -> u8 {
    if next > current {
        next - current
    } else {
        COLORS.len() as u8 - (current - next)
    }
}

fn waypoint_from_color(color: u8) -> u8 {
    match COLORS.iter().position(|&index| color == index) {
        Some(i) => i as u8,
        None => defmt::panic!("Unexpected color {}", color),
    }
}

fn counter<T, const N: usize>(items: impl Iterator<Item = T>) -> FnvIndexMap<T, usize, N>
where
    T: Eq + Hash + Debug + Clone,
{
    let mut map = FnvIndexMap::<T, usize, N>::new();

    for item in items {
        if let Some(count) = map.get_mut(&item) {
            *count += 1;
        } else {
            map.insert(item.clone(), 1).unwrap();
        }
    }

    map
}

/// From a given waypoint find the next waypoint that would maximize steps
/// would give
///
/// Using this relies on the greedy property of the overall problem
fn max_next<'a>(current: u8, options: impl Iterator<Item = &'a u8>) -> u8 {
    *options
        .max_by_key(|&&next| steps_to(current, next))
        .unwrap()
}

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

    let positions = INPUT
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .map(waypoint_from_color);

    let answer_1: u64 = positions
        .clone()
        .fold((0, 0), |(current, sum), next| {
            (next, steps_to(current, next) as u64 + sum)
        })
        .1;

    let mut counts = counter::<_, { round_to_power_of_two(COLORS.len()) }>(positions);
    let mut answer_2 = 0u64;
    let mut current = 0;

    // So I did some looking afterwards and this is conceptually pretty easy but all the work is
    // not needed. If you model it as telescoping sums then you can do it in a closed form function
    // of the counts. Still O(n) since you need the counts but with a lower constant factor.
    while !counts.is_empty() {
        let next = max_next(current, counts.keys());
        let count = counts.swap_remove(&next).unwrap();
        let step = steps_to(current, next);

        answer_2 += ((count - 1) * COLORS.len()) as u64 + step as u64;
        current = next;
    }

    info!("Answer 1: {}", answer_1);
    info!("Answer 2: {}", answer_2);

    loop {
        core::hint::spin_loop();
    }
}
