//! Reed-Solomon error correction encoding over GF(2^8).

use super::gf256::{exp, mul};

/// Build the monic Reed-Solomon generator polynomial of degree `ec_count`:
/// prod_{i=0}^{ec_count-1} (x - alpha^i).
/// Returned slice has length `ec_count + 1` with `gen[0] == 1`.
pub fn generator_polynomial(ec_count: usize) -> Vec<u8> {
    let mut gen = Vec::with_capacity(ec_count + 1);
    gen.push(1);

    for i in 0..ec_count {
        let root = exp(i);
        // Multiply `gen` by (x + root) in-place from high degree to low.
        gen.push(0);
        for j in (1..gen.len()).rev() {
            gen[j] ^= mul(gen[j - 1], root);
        }
    }
    gen
}

/// Compute `ec_count` Reed-Solomon error-correction bytes for `data`.
pub fn rs_encode(data: &[u8], ec_count: usize) -> Vec<u8> {
    if ec_count == 0 {
        return Vec::new();
    }
    let gen = generator_polynomial(ec_count);
    let mut rem = vec![0u8; ec_count];
    rs_encode_with_gen(data, &gen[1..], &mut rem);
    rem
}

/// In-place LFSR Reed-Solomon encoder using precomputed `gen_tail` (`gen[1..]`).
/// `out` must have length `ec_count` and will be overwritten.
#[inline]
pub fn rs_encode_with_gen(data: &[u8], gen_tail: &[u8], out: &mut [u8]) {
    let ec_count = gen_tail.len();
    debug_assert_eq!(out.len(), ec_count);
    out.fill(0);

    for &byte in data {
        let factor = byte ^ out[0];
        out.copy_within(1.., 0);
        out[ec_count - 1] = 0;
        if factor != 0 {
            for j in 0..ec_count {
                out[j] ^= mul(gen_tail[j], factor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iso18004_hello_world_v1_m() {
        // ISO/IEC 18004 Annex I example: Version 1-M "01234567" -> 16 data, 10 EC
        let data = [
            0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
            0xEC, 0x11,
        ];
        let ec = rs_encode(&data, 10);
        assert_eq!(
            ec,
            vec![0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55]
        );
    }
}
