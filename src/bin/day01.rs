#![no_std]
#![no_main]

use core::cmp::Reverse;
use core::{fmt::Debug, hash::Hash};
use defmt::info;
use defmt_rp2040_usb::{StringDescriptors, UsbVidPid};
use heapless::VecView;
use panic_probe as _;
use seeeduino_xiao_rp2040::{XOSC_CRYSTAL_FREQ, entry, hal, hal::pac};

use heapless::{Vec, index_map::FnvIndexMap};
use rp2040_aoc::{count_lines, round_to_power_of_two};

const INPUT: &str = include_str!("../../inputs/01.in");
// I think technically I could solve the whole problem at compile time since the input is known.
// Where I draw the line kinda depends on me. If I didn't do this I'd just be sizing things off of
// my knowledge of the problem which in practice would just mean looking at how long the input is.
const LINES: usize = round_to_power_of_two(count_lines(INPUT));

/// I think this speaks for itself
fn parse_to_nums(input: &str) -> Vec<usize, LINES> {
    input
        .lines()
        .map(|line| lexical::parse(line).unwrap())
        .collect()
}

/// Count the number of instances of each line
///
/// The size of the map being the same as the input is likely a large overestimate but at least it's
/// not an underestimate.
fn count_instances<T: Hash + Eq + Debug + Copy>(nums: &VecView<T>) -> Vec<(usize, T), LINES> {
    let mut counts = FnvIndexMap::<T, usize, LINES>::new();

    for num in nums {
        if let Some(x) = counts.get_mut(num) {
            *x += 1;
        } else {
            counts.insert(*num, 1).unwrap();
        }
    }

    counts.iter().map(|(&k, &v)| (v, k)).collect()
}

/// Get the top N values of a vector ordered by a key
///
/// This is O(N*log(N) * len(values)) assuming that F is O(1). It would be
/// possible to get it down to O(N + len(values)) but since I know N is 3 I'm not
/// bothering.
///
/// I also don't bother caching the keys since in this particular case the function is no slower
/// than a simple memory lookup.
///
/// # Panics
///
/// If the length of the passed values is less than N
fn top_n_by_key<T, F, K, const N: usize>(values: &VecView<T>, mut key: F) -> [&T; N]
where
    F: FnMut(&T) -> K,
    K: Ord,
{
    let mut values = values.iter();

    // Initialize our first guess
    let mut top: [&T; N] = core::array::from_fn(|_| values.next().unwrap());
    top.sort_unstable_by_key(|v| key(v));

    for value in values {
        if key(value) > key(top[0]) {
            top[0] = value;
            top.sort_unstable_by_key(|v| key(v));
        };
    }

    top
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

    let nums = parse_to_nums(INPUT);
    let counts = count_instances(&nums);

    let top_3 = top_n_by_key::<_, _, _, 3>(&counts, |(k, _)| *k).map(|(_, v)| v);
    let answer_1 = top_3.iter().fold(1u64, |acc, &&v| v as u64 * acc);

    let bottom_3 = top_n_by_key::<_, _, _, 3>(&counts, |(k, _)| Reverse(*k)).map(|(_, v)| v);
    let answer_2 = bottom_3.iter().fold(1u64, |acc, &&v| v as u64 * acc);

    info!("Answer 1: {}", answer_1);
    info!("Answer 2: {}", answer_2);

    loop {
        core::hint::spin_loop();
    }
}
