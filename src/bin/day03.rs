#![no_std]
#![no_main]
#![allow(unused_variables, unused_imports)]

use core::{
    array,
    ops::{Index, IndexMut},
};

use defmt::{debug, error, info, warn};
use defmt_rp2040_usb::{StringDescriptors, UsbVidPid};
use heapless::Vec;
use panic_probe as _;
use rp2040_aoc::round_to_power_of_two;
use seeeduino_xiao_rp2040::{XOSC_CRYSTAL_FREQ, entry, hal, hal::pac};

const INPUT: &str = include_str!("../../inputs/03.in");
const ROWS: usize = 141;
const COLUMNS: usize = 141;

fn get_index(row: usize, col: usize, cols: usize) -> usize {
    row * cols + col
}

fn parse(input: &str) -> [bool; ROWS * COLUMNS] {
    let mut forest = array::repeat(false);

    for (i, c) in input
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .enumerate()
    {
        if i >= ROWS * COLUMNS {
            defmt::panic!("Out of bounds");
        };
        forest[i] = match c {
            '#' => true,
            '.' => false,
            _ => defmt::panic!("Unknown char {}", c),
        };
    }

    forest
}

fn check_square(
    forest: &[bool; ROWS * COLUMNS],
    (row, col): (usize, usize),
    sl: usize,
    r: usize,
) -> bool {
    forest[get_index(row, col + r, COLUMNS)]
        && forest[get_index(row + sl - r, col, COLUMNS)]
        && forest[get_index(row + r, col + sl, COLUMNS)]
        && forest[get_index(row + sl, col + sl - r, COLUMNS)]
}

fn count_squares(forest: &[bool; ROWS * COLUMNS]) -> usize {
    let mut count = 0;
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            for sl in 1..core::cmp::min(ROWS - row, COLUMNS - col) {
                if check_square(forest, (row, col), sl, 0) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn count_squares_rot(forest: &[bool; ROWS * COLUMNS]) -> usize {
    let mut count = 0;
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            for sl in 1..core::cmp::min(ROWS - row, COLUMNS - col) {
                for r in 0..sl {
                    if check_square(forest, (row, col), sl, r) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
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

    // Super-duper ugly solution
    // I think a lin-alg solution exists, at least for the first problem but I've not had time to
    // check and this still runs in a few seconds on the MCU.
    let forest = parse(INPUT);
    let answer_1 = count_squares(&forest);
    let answer_2 = count_squares_rot(&forest);

    info!("{}", answer_1);
    info!("{}", answer_2);

    loop {
        core::hint::spin_loop();
    }
}
