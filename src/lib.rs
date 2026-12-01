#![no_std]

pub const fn count_lines(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut line_count = 0;
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            line_count += 1;
        }
        index += 1;
    }
    if !bytes.is_empty() && bytes[bytes.len() - 1] != b'\n' {
        line_count += 1;
    }
    line_count
}

pub const fn round_to_power_of_two(num: usize) -> usize {
    match usize::checked_ilog2(num) {
        Some(p) => 2 << (p + 1),
        None => 1,
    }
}
