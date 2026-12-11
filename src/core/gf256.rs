//! Galois Field GF(2^8) arithmetic with primitive polynomial 0x11D (x^8 + x^4 + x^3 + x^2 + 1).

const fn build_tables() -> ([u8; 512], [u8; 256]) {
    let mut exp = [0u8; 512];
    let mut log = [0u8; 256];
    let mut x: u16 = 1;
    let mut i = 0;
    while i < 255 {
        exp[i] = x as u8;
        exp[i + 255] = x as u8;
        log[x as usize] = i as u8;
        x <<= 1;
        if x >= 256 {
            x ^= 0x11D;
        }
        i += 1;
    }
    // Wraparound convenience for indices >= 510
    exp[510] = exp[0];
    exp[511] = exp[1];
    (exp, log)
}

const TABLES: ([u8; 512], [u8; 256]) = build_tables();
pub const EXP: [u8; 512] = TABLES.0;
pub const LOG: [u8; 256] = TABLES.1;

#[inline(always)]
pub const fn mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        EXP[LOG[a as usize] as usize + LOG[b as usize] as usize]
    }
}

#[inline(always)]
pub const fn exp(i: usize) -> u8 {
    EXP[i % 255]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exp_log_roundtrip() {
        for a in 1u8..=255 {
            assert_eq!(EXP[LOG[a as usize] as usize], a);
        }
        assert_eq!(mul(0, 123), 0);
        assert_eq!(mul(123, 0), 0);
        assert_eq!(mul(1, 200), 200);
        // Associativity & commutativity sample
        assert_eq!(mul(0x57, 0x83), mul(0x83, 0x57));
    }
}
