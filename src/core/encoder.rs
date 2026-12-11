//! ISO 18004 data encoding, optimal chunking, bit-packing, padding, and RS block interleaving.

use super::reed_solomon::{generator_polynomial, rs_encode_with_gen};
use super::tables::{rs_blocks, ErrorCorrection};

const ALPHA_LUT: [i8; 256] = {
    let mut lut = [-1i8; 256];
    let chars = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let mut i = 0;
    while i < chars.len() {
        lut[chars[i] as usize] = i as i8;
        i += 1;
    }
    lut
};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Mode {
    Numeric = 1,
    Alphanumeric = 2,
    Byte = 4,
}

impl Mode {
    #[inline(always)]
    pub const fn length_bits(self, version: u8) -> usize {
        if version < 10 {
            match self {
                Mode::Numeric => 10,
                Mode::Alphanumeric => 9,
                Mode::Byte => 8,
            }
        } else if version < 27 {
            match self {
                Mode::Numeric => 12,
                Mode::Alphanumeric => 11,
                Mode::Byte => 16,
            }
        } else {
            match self {
                Mode::Numeric => 14,
                Mode::Alphanumeric => 13,
                Mode::Byte => 16,
            }
        }
    }

    #[inline(always)]
    pub const fn payload_bits(self, byte_len: usize) -> usize {
        match self {
            Mode::Numeric => {
                (byte_len / 3) * 10
                    + match byte_len % 3 {
                        1 => 4,
                        2 => 7,
                        _ => 0,
                    }
            }
            Mode::Alphanumeric => (byte_len / 2) * 11 + (byte_len % 2) * 6,
            Mode::Byte => byte_len * 8,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Chunk<'a> {
    pub mode: Mode,
    pub data: &'a [u8],
}

/// Fast bit-buffer writing MSB-first into a byte vector.
pub struct BitBuffer {
    pub bytes: Vec<u8>,
    pub bit_len: usize,
}

impl BitBuffer {
    pub fn with_capacity_bytes(cap: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(cap),
            bit_len: 0,
        }
    }

    #[inline(always)]
    pub fn put(&mut self, value: u32, length: usize) {
        let mut remaining = length;
        while remaining > 0 {
            let bit_idx = self.bit_len & 7;
            if bit_idx == 0 {
                self.bytes.push(0);
            }
            let space = 8 - bit_idx;
            let take = remaining.min(space);
            let shift = remaining - take;
            let bits = ((value >> shift) & ((1u32 << take) - 1)) as u8;
            let last = self.bytes.last_mut().unwrap();
            *last |= bits << (space - take);
            self.bit_len += take;
            remaining -= take;
        }
    }

    #[inline(always)]
    pub fn put_zero_bits(&mut self, count: usize) {
        self.bit_len += count;
        let needed_bytes = (self.bit_len + 7) >> 3;
        if needed_bytes > self.bytes.len() {
            self.bytes.resize(needed_bytes, 0);
        }
    }
}

#[inline(always)]
fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

#[inline(always)]
fn is_alpha(b: u8) -> bool {
    ALPHA_LUT[b as usize] >= 0
}

/// Split `data` into optimal (Numeric / Alphanumeric / Byte) chunks matching `qrcode.util.optimal_data_chunks`.
pub fn optimal_chunks<'a>(data: &'a [u8], minimum: usize) -> Vec<Chunk<'a>> {
    if data.is_empty() {
        return Vec::new();
    }
    if minimum == 0 {
        return vec![Chunk {
            mode: Mode::Byte,
            data,
        }];
    }

    // Special case when total length <= minimum: whole string must match to use Numeric/Alpha.
    if data.len() <= minimum {
        if data.iter().all(|&b| is_digit(b)) {
            return vec![Chunk {
                mode: Mode::Numeric,
                data,
            }];
        }
        if data.iter().all(|&b| is_alpha(b)) {
            return vec![Chunk {
                mode: Mode::Alphanumeric,
                data,
            }];
        }
        return vec![Chunk {
            mode: Mode::Byte,
            data,
        }];
    }

    let mut chunks = Vec::new();
    // First pass: split runs of digits of length >= minimum
    let mut non_num_start = 0;
    let mut i = 0;
    while i < data.len() {
        if is_digit(data[i]) {
            let run_start = i;
            while i < data.len() && is_digit(data[i]) {
                i += 1;
            }
            if i - run_start >= minimum {
                if non_num_start < run_start {
                    split_alpha(&data[non_num_start..run_start], minimum, &mut chunks);
                }
                chunks.push(Chunk {
                    mode: Mode::Numeric,
                    data: &data[run_start..i],
                });
                non_num_start = i;
            }
        } else {
            i += 1;
        }
    }
    if non_num_start < data.len() {
        split_alpha(&data[non_num_start..], minimum, &mut chunks);
    }
    chunks
}

fn split_alpha<'a>(data: &'a [u8], minimum: usize, out: &mut Vec<Chunk<'a>>) {
    let mut non_alpha_start = 0;
    let mut i = 0;
    while i < data.len() {
        if is_alpha(data[i]) {
            let run_start = i;
            while i < data.len() && is_alpha(data[i]) {
                i += 1;
            }
            if i - run_start >= minimum {
                if non_alpha_start < run_start {
                    out.push(Chunk {
                        mode: Mode::Byte,
                        data: &data[non_alpha_start..run_start],
                    });
                }
                out.push(Chunk {
                    mode: Mode::Alphanumeric,
                    data: &data[run_start..i],
                });
                non_alpha_start = i;
            }
        } else {
            i += 1;
        }
    }
    if non_alpha_start < data.len() {
        out.push(Chunk {
            mode: Mode::Byte,
            data: &data[non_alpha_start..],
        });
    }
}

fn total_bits_for_version(chunks: &[Chunk<'_>], version: u8) -> usize {
    chunks
        .iter()
        .map(|c| 4 + c.mode.length_bits(version) + c.mode.payload_bits(c.data.len()))
        .sum()
}

pub fn select_version(chunks: &[Chunk<'_>], ec: ErrorCorrection) -> Result<u8, &'static str> {
    for v in 1u8..=40 {
        let needed = total_bits_for_version(chunks, v);
        let bit_limit: usize = rs_blocks(v, ec)
            .iter()
            .map(|b| (b.count as usize) * (b.data_count as usize) * 8)
            .sum();
        if needed <= bit_limit {
            return Ok(v);
        }
    }
    Err("Data overflow: payload exceeds Version 40 capacity")
}

/// Encode `data` into interleaved data + Reed-Solomon EC codewords for `(version, ec)`.
/// If `version` is `None`, selects the smallest fitting version `1..=40`.
pub fn create_data(
    data: &[u8],
    ec: ErrorCorrection,
    version: Option<u8>,
    optimize: usize,
) -> Result<(u8, Vec<u8>), &'static str> {
    let chunks = optimal_chunks(data, optimize);
    let ver = match version {
        Some(v) => {
            if !(1..=40).contains(&v) {
                return Err("Version must be in 1..=40");
            }
            v
        }
        None => select_version(&chunks, ec)?,
    };

    let blocks = rs_blocks(ver, ec);
    let total_data_bytes: usize = blocks
        .iter()
        .map(|b| (b.count as usize) * (b.data_count as usize))
        .sum();
    let bit_limit = total_data_bytes * 8;

    let mut buf = BitBuffer::with_capacity_bytes(total_data_bytes);
    for chunk in &chunks {
        buf.put(chunk.mode as u32, 4);
        buf.put(chunk.data.len() as u32, chunk.mode.length_bits(ver));
        match chunk.mode {
            Mode::Numeric => {
                let mut i = 0;
                while i + 3 <= chunk.data.len() {
                    let v = (chunk.data[i] - b'0') as u32 * 100
                        + (chunk.data[i + 1] - b'0') as u32 * 10
                        + (chunk.data[i + 2] - b'0') as u32;
                    buf.put(v, 10);
                    i += 3;
                }
                match chunk.data.len() - i {
                    1 => buf.put((chunk.data[i] - b'0') as u32, 4),
                    2 => {
                        let v =
                            (chunk.data[i] - b'0') as u32 * 10 + (chunk.data[i + 1] - b'0') as u32;
                        buf.put(v, 7);
                    }
                    _ => {}
                }
            }
            Mode::Alphanumeric => {
                let mut i = 0;
                while i + 2 <= chunk.data.len() {
                    let a = ALPHA_LUT[chunk.data[i] as usize] as u32;
                    let b = ALPHA_LUT[chunk.data[i + 1] as usize] as u32;
                    buf.put(a * 45 + b, 11);
                    i += 2;
                }
                if i < chunk.data.len() {
                    buf.put(ALPHA_LUT[chunk.data[i] as usize] as u32, 6);
                }
            }
            Mode::Byte => {
                for &b in chunk.data {
                    buf.put(b as u32, 8);
                }
            }
        }
    }

    if buf.bit_len > bit_limit {
        return Err("Code length overflow for specified version");
    }

    // Terminator (up to 4 zero bits) + byte-align
    let term = (bit_limit - buf.bit_len).min(4);
    buf.put_zero_bits(term);
    let rem_bits = buf.bit_len & 7;
    if rem_bits != 0 {
        buf.put_zero_bits(8 - rem_bits);
    }

    // Alternating 0xEC / 0x11 padding
    let pad_bytes = (bit_limit - buf.bit_len) / 8;
    for i in 0..pad_bytes {
        buf.bytes.push(if i & 1 == 0 { 0xEC } else { 0x11 });
    }
    buf.bit_len = bit_limit;

    // Interleave data codewords + RS EC codewords
    let total_blocks: usize = blocks.iter().map(|b| b.count as usize).sum();
    let total_codewords: usize = blocks
        .iter()
        .map(|b| (b.count as usize) * (b.total_count as usize))
        .sum();

    let mut dc_slices: Vec<&[u8]> = Vec::with_capacity(total_blocks);
    let mut ec_blocks: Vec<Vec<u8>> = Vec::with_capacity(total_blocks);

    let mut offset = 0usize;
    let mut max_dc = 0usize;
    let mut max_ec = 0usize;

    // Cache generator polynomial for the common ec_count across blocks (all blocks in a version/EC have same ec_count)
    let first_ec_count = (blocks[0].total_count - blocks[0].data_count) as usize;
    let gen = generator_polynomial(first_ec_count);
    let gen_tail = &gen[1..];

    for spec in blocks {
        let dc_count = spec.data_count as usize;
        let ec_count = (spec.total_count - spec.data_count) as usize;
        max_dc = max_dc.max(dc_count);
        max_ec = max_ec.max(ec_count);

        for _ in 0..spec.count {
            let dc = &buf.bytes[offset..offset + dc_count];
            offset += dc_count;
            dc_slices.push(dc);

            let mut ec_out = vec![0u8; ec_count];
            if ec_count == first_ec_count {
                rs_encode_with_gen(dc, gen_tail, &mut ec_out);
            } else {
                let g = generator_polynomial(ec_count);
                rs_encode_with_gen(dc, &g[1..], &mut ec_out);
            }
            ec_blocks.push(ec_out);
        }
    }

    let mut interleaved = Vec::with_capacity(total_codewords);
    for i in 0..max_dc {
        for dc in &dc_slices {
            if i < dc.len() {
                interleaved.push(dc[i]);
            }
        }
    }
    for i in 0..max_ec {
        for ec_blk in &ec_blocks {
            if i < ec_blk.len() {
                interleaved.push(ec_blk[i]);
            }
        }
    }

    Ok((ver, interleaved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iso18004_v1_m_numeric() {
        let (ver, out) = create_data(b"01234567", ErrorCorrection::M, Some(1), 20).unwrap();
        assert_eq!(ver, 1);
        assert_eq!(out.len(), 26);
        assert_eq!(
            &out[16..],
            &[0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55]
        );
    }
}
