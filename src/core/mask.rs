//! QR code mask patterns (0..=7) and ISO 18004 N1-N4 penalty scoring.

#[inline(always)]
#[allow(clippy::manual_is_multiple_of)]
pub const fn mask_bit(mask: u8, r: usize, c: usize) -> bool {
    match mask {
        0 => (r + c) & 1 == 0,
        1 => r & 1 == 0,
        2 => c % 3 == 0,
        3 => (r + c) % 3 == 0,
        4 => ((r >> 1) + (c / 3)) & 1 == 0,
        5 => ((r * c) & 1) + ((r * c) % 3) == 0,
        6 => (((r * c) & 1) + ((r * c) % 3)) & 1 == 0,
        7 => (((r * c) % 3) + ((r + c) & 1)) & 1 == 0,
        _ => false,
    }
}

/// Evaluate module darkness `(0 or 1)` at `(r, c)` under `mask` without cloning `modules`.
/// `modules[idx]` has bit 0 = color, bit 1 = is_function (unmasked).
#[inline(always)]
fn eval_at(modules: &[u8], size: usize, mask: u8, r: usize, c: usize) -> u8 {
    let cell = unsafe { *modules.get_unchecked(r * size + c) };
    if (cell & 0x02) != 0 {
        cell & 1
    } else {
        (cell & 1) ^ (mask_bit(mask, r, c) as u8)
    }
}

/// Compute ISO 18004 penalty score (N1 + N2 + N3 + N4) for `modules` under `mask`.
pub fn penalty_score(modules: &[u8], size: usize, mask: u8) -> usize {
    let mut score = 0usize;
    let mut dark_count = 0usize;

    // N1 (rows) + N3 (rows) + dark_count
    for r in 0..size {
        let mut prev = eval_at(modules, size, mask, r, 0);
        let mut run_len = 0usize;
        let mut win: u16 = 0;

        for c in 0..size {
            let v = eval_at(modules, size, mask, r, c);
            dark_count += v as usize;

            if v == prev {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    score += run_len - 2;
                }
                run_len = 1;
                prev = v;
            }

            win = ((win << 1) | (v as u16)) & 0x7FF;
            if c >= 10 && (win == 0x5D0 || win == 0x05D) {
                score += 40;
            }
        }
        if run_len >= 5 {
            score += run_len - 2;
        }
    }

    // N1 (cols) + N3 (cols)
    for c in 0..size {
        let mut prev = eval_at(modules, size, mask, 0, c);
        let mut run_len = 0usize;
        let mut win: u16 = 0;

        for r in 0..size {
            let v = eval_at(modules, size, mask, r, c);
            if v == prev {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    score += run_len - 2;
                }
                run_len = 1;
                prev = v;
            }

            win = ((win << 1) | (v as u16)) & 0x7FF;
            if r >= 10 && (win == 0x5D0 || win == 0x05D) {
                score += 40;
            }
        }
        if run_len >= 5 {
            score += run_len - 2;
        }
    }

    // N2: 2x2 same-color blocks
    for r in 0..(size - 1) {
        let mut c = 0;
        while c < size - 1 {
            let tr = eval_at(modules, size, mask, r, c + 1);
            let br = eval_at(modules, size, mask, r + 1, c + 1);
            if tr != br {
                c += 2;
                continue;
            }
            let tl = eval_at(modules, size, mask, r, c);
            if tr == tl && tr == eval_at(modules, size, mask, r + 1, c) {
                score += 3;
            }
            c += 1;
        }
    }

    // N4: dark module ratio deviation from 50%
    let total = (size * size) as f64;
    let percent = (dark_count as f64) / total;
    let rating = ((percent * 100.0 - 50.0).abs() / 5.0) as usize;
    score += rating * 10;

    score
}
