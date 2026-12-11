//! QR code matrix construction, function patterns, BCH format/version info, and data placement.

use super::encoder::create_data;
use super::mask::{mask_bit, penalty_score};
use super::tables::{ErrorCorrection, PATTERN_POSITION_TABLE};

const G15: u32 = 0x537;
const G18: u32 = 0x1F25;
const G15_MASK: u32 = 0x5412;

#[inline]
const fn bch_digit(mut data: u32) -> u32 {
    let mut digit = 0;
    while data != 0 {
        digit += 1;
        data >>= 1;
    }
    digit
}

const fn bch_type_info(data: u32) -> u32 {
    let mut d = data << 10;
    let g15_bits = bch_digit(G15);
    while bch_digit(d) >= g15_bits {
        d ^= G15 << (bch_digit(d) - g15_bits);
    }
    ((data << 10) | d) ^ G15_MASK
}

const fn bch_type_number(version: u32) -> u32 {
    let mut d = version << 12;
    let g18_bits = bch_digit(G18);
    while bch_digit(d) >= g18_bits {
        d ^= G18 << (bch_digit(d) - g18_bits);
    }
    (version << 12) | d
}

/// Bit 1 (`0x02`) marks a function/reserved module; bit 0 (`0x01`) is module color (1 = dark).
const FUNC_LIGHT: u8 = 0x02;
const FUNC_DARK: u8 = 0x03;

#[inline(always)]
fn set_func(modules: &mut [u8], size: usize, r: usize, c: usize, dark: bool) {
    modules[r * size + c] = if dark { FUNC_DARK } else { FUNC_LIGHT };
}

fn setup_position_probe_pattern(modules: &mut [u8], size: usize, row: isize, col: isize) {
    for r in -1isize..=7 {
        let rr = row + r;
        if rr < 0 || rr >= size as isize {
            continue;
        }
        for c in -1isize..=7 {
            let cc = col + c;
            if cc < 0 || cc >= size as isize {
                continue;
            }
            let dark = (0..=6).contains(&r) && (c == 0 || c == 6)
                || (0..=6).contains(&c) && (r == 0 || r == 6)
                || (2..=4).contains(&r) && (2..=4).contains(&c);
            set_func(modules, size, rr as usize, cc as usize, dark);
        }
    }
}

fn setup_timing_pattern(modules: &mut [u8], size: usize) {
    for i in 8..(size - 8) {
        let dark = (i & 1) == 0;
        if modules[i * size + 6] == 0 {
            set_func(modules, size, i, 6, dark);
        }
        if modules[6 * size + i] == 0 {
            set_func(modules, size, 6, i, dark);
        }
    }
}

fn setup_position_adjust_pattern(modules: &mut [u8], size: usize, version: u8) {
    let pos = PATTERN_POSITION_TABLE[(version as usize) - 1];
    for &row in pos {
        for &col in pos {
            let r = row as usize;
            let c = col as usize;
            if (modules[r * size + c] & 0x02) != 0 {
                continue;
            }
            for dr in -2isize..=2 {
                for dc in -2isize..=2 {
                    let dark = dr == -2 || dr == 2 || dc == -2 || dc == 2 || (dr == 0 && dc == 0);
                    set_func(
                        modules,
                        size,
                        (r as isize + dr) as usize,
                        (c as isize + dc) as usize,
                        dark,
                    );
                }
            }
        }
    }
}

fn setup_type_number(modules: &mut [u8], size: usize, version: u8, test: bool) {
    let bits = bch_type_number(version as u32);
    for i in 0..18usize {
        let dark = !test && ((bits >> i) & 1) == 1;
        let r = i / 3;
        let c = (i % 3) + size - 8 - 3;
        set_func(modules, size, r, c, dark);
        set_func(modules, size, c, r, dark);
    }
}

fn setup_type_info(modules: &mut [u8], size: usize, ec: ErrorCorrection, mask: u8, test: bool) {
    let data = ((ec as u32) << 3) | (mask as u32);
    let bits = bch_type_info(data);

    for i in 0..15usize {
        let dark = !test && ((bits >> i) & 1) == 1;
        // Vertical
        if i < 6 {
            set_func(modules, size, i, 8, dark);
        } else if i < 8 {
            set_func(modules, size, i + 1, 8, dark);
        } else {
            set_func(modules, size, size - 15 + i, 8, dark);
        }
        // Horizontal
        if i < 8 {
            set_func(modules, size, 8, size - i - 1, dark);
        } else if i < 9 {
            set_func(modules, size, 8, 15 - i - 1 + 1, dark);
        } else {
            set_func(modules, size, 8, 15 - i - 1, dark);
        }
    }
    // Fixed dark module
    set_func(modules, size, size - 8, 8, !test);
}

fn map_data(modules: &mut [u8], size: usize, data: &[u8]) {
    let mut inc: isize = -1;
    let mut row: isize = (size as isize) - 1;
    let mut bit_index: usize = 7;
    let mut byte_index: usize = 0;

    let mut col: isize = (size as isize) - 1;
    while col > 0 {
        if col == 6 {
            col -= 1;
        }
        loop {
            for c in 0..2isize {
                let cc = (col - c) as usize;
                let rr = row as usize;
                if (modules[rr * size + cc] & 0x02) == 0 {
                    let dark = if byte_index < data.len() {
                        ((data[byte_index] >> bit_index) & 1) == 1
                    } else {
                        false
                    };
                    modules[rr * size + cc] = dark as u8;
                    if bit_index == 0 {
                        byte_index += 1;
                        bit_index = 7;
                    } else {
                        bit_index -= 1;
                    }
                }
            }
            row += inc;
            if row < 0 || row >= size as isize {
                row -= inc;
                inc = -inc;
                break;
            }
        }
        col -= 2;
    }
}

/// Build complete QR matrix (`size x size` flat `Vec<u8>` with `0` = light, `1` = dark).
pub fn build_matrix(
    data: &[u8],
    ec: ErrorCorrection,
    version: Option<u8>,
    optimize: usize,
    mask_override: Option<u8>,
) -> Result<(u8, usize, Vec<u8>), &'static str> {
    let (ver, codewords) = create_data(data, ec, version, optimize)?;
    let size = (ver as usize) * 4 + 17;
    let mut modules = vec![0u8; size * size];

    setup_position_probe_pattern(&mut modules, size, 0, 0);
    setup_position_probe_pattern(&mut modules, size, (size as isize) - 7, 0);
    setup_position_probe_pattern(&mut modules, size, 0, (size as isize) - 7);
    setup_position_adjust_pattern(&mut modules, size, ver);
    setup_timing_pattern(&mut modules, size);

    // Reserve format & version info (test=true during mask evaluation to match qrcode.best_mask_pattern)
    setup_type_info(&mut modules, size, ec, 0, true);
    if ver >= 7 {
        setup_type_number(&mut modules, size, ver, true);
    }

    map_data(&mut modules, size, &codewords);

    let best_mask = match mask_override {
        Some(m) => m & 7,
        None => {
            let mut min_score = usize::MAX;
            let mut best = 0u8;
            for m in 0..8u8 {
                let score = penalty_score(&modules, size, m);
                if score < min_score {
                    min_score = score;
                    best = m;
                }
            }
            best
        }
    };

    // Apply winning mask + final format/version info + strip function bit
    setup_type_info(&mut modules, size, ec, best_mask, false);
    if ver >= 7 {
        setup_type_number(&mut modules, size, ver, false);
    }
    for r in 0..size {
        let row_off = r * size;
        for c in 0..size {
            let cell = &mut modules[row_off + c];
            if (*cell & 0x02) == 0 {
                if mask_bit(best_mask, r, c) {
                    *cell ^= 1;
                }
            } else {
                *cell &= 1;
            }
        }
    }

    Ok((ver, size, modules))
}
