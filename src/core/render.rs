//! Native QR renderers: merged-path SVG, 1-bit grayscale PNG, and Unicode half-block ASCII.

use std::fmt::Write as _;

const PNG_SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB88320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

#[inline]
fn crc32(parts: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for part in parts {
        for &b in *part {
            crc = CRC32_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
        }
    }
    !crc
}

#[inline]
fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let c = crc32(&[tag, data]);
    out.extend_from_slice(&c.to_be_bytes());
}

/// Render QR matrix as a single merged-`<path>` SVG document (UTF-8 bytes).
pub fn render_svg(modules: &[u8], size: usize, box_size: usize, border: usize) -> Vec<u8> {
    let total_mm = (size + 2 * border) * box_size;
    // Heuristic capacity: ~14 bytes per horizontal dark run + header
    let mut s = String::with_capacity(256 + size * size * 4);
    let _ = write!(
        s,
        r#"<svg width="{total_mm}mm" height="{total_mm}mm" version="1.1" viewBox="0 0 {total_mm} {total_mm}" xmlns="http://www.w3.org/2000/svg"><path d=""#
    );

    for r in 0..size {
        let row = &modules[r * size..(r + 1) * size];
        let y = (r + border) * box_size;
        let mut c = 0;
        while c < size {
            if row[c] != 0 {
                let start = c;
                while c < size && row[c] != 0 {
                    c += 1;
                }
                let x = (start + border) * box_size;
                let w = (c - start) * box_size;
                let _ = write!(s, "M{x},{y}h{w}v{box_size}h-{w}z");
            } else {
                c += 1;
            }
        }
    }

    s.push_str(r##"" id="qr-path" fill="#000000" fill-opacity="1" stroke="none"/></svg>"##);
    s.into_bytes()
}

/// Render QR matrix as a 1-bit grayscale PNG (`color_type=0`, `bit_depth=1`).
pub fn render_png(modules: &[u8], size: usize, box_size: usize, border: usize) -> Vec<u8> {
    let total_mods = size + 2 * border;
    let px = total_mods * box_size;
    let row_bytes = (px + 7) >> 3;
    let stride = 1 + row_bytes; // +1 for filter byte 0x00

    let mut raw = vec![0xFFu8; stride * px];

    // Pre-build a white border scanline template (filter=0x00, pixels=1s, trailing pad=0)
    let mut white_row = vec![0xFFu8; stride];
    white_row[0] = 0x00;
    let rem_bits = px & 7;
    if rem_bits != 0 {
        white_row[stride - 1] = 0xFF << (8 - rem_bits);
    }

    // Fill top & bottom borders
    let border_px = border * box_size;
    for y in 0..border_px {
        raw[y * stride..(y + 1) * stride].copy_from_slice(&white_row);
    }
    for y in (px - border_px)..px {
        raw[y * stride..(y + 1) * stride].copy_from_slice(&white_row);
    }

    // Fill QR module rows
    let mut row_buf = vec![0xFFu8; stride];
    for r in 0..size {
        row_buf.copy_from_slice(&white_row);
        let mod_row = &modules[r * size..(r + 1) * size];
        for (c, &m) in mod_row.iter().enumerate().take(size) {
            if m != 0 {
                // Dark module -> bit 0 in 1-bit grayscale
                let x_start = (c + border) * box_size;
                let x_end = x_start + box_size;
                for x in x_start..x_end {
                    let byte_idx = 1 + (x >> 3);
                    let bit_mask = !(0x80u8 >> (x & 7));
                    row_buf[byte_idx] &= bit_mask;
                }
            }
        }
        let y_start = (r + border) * box_size;
        for dy in 0..box_size {
            let dst = (y_start + dy) * stride;
            raw[dst..dst + stride].copy_from_slice(&row_buf);
        }
    }

    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&raw, 1);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&(px as u32).to_be_bytes());
    ihdr[4..8].copy_from_slice(&(px as u32).to_be_bytes());
    ihdr[8] = 1; // bit depth = 1
    ihdr[9] = 0; // grayscale
    ihdr[10] = 0;
    ihdr[11] = 0;
    ihdr[12] = 0;

    let mut png = Vec::with_capacity(8 + 25 + compressed.len() + 24);
    png.extend_from_slice(&PNG_SIG);
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &compressed);
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

/// Render QR matrix as Unicode half-block ASCII art (matching `qrcode.QRCode.print_ascii`).
pub fn render_ascii(modules: &[u8], size: usize, border: usize, invert: bool) -> String {
    let total = size + 2 * border;
    let mut out = String::with_capacity((total + 1) * total.div_ceil(2) * 3);

    let is_dark = |r: isize, c: isize| -> bool {
        let rr = r - (border as isize);
        let cc = c - (border as isize);
        let dark = if rr >= 0 && rr < (size as isize) && cc >= 0 && cc < (size as isize) {
            modules[(rr as usize) * size + (cc as usize)] != 0
        } else {
            false
        };
        if invert {
            !dark
        } else {
            dark
        }
    };

    let mut r = 0isize;
    while r < total as isize {
        for c in 0..(total as isize) {
            let top = is_dark(r, c);
            let bot = if r + 1 < total as isize {
                is_dark(r + 1, c)
            } else {
                invert
            };
            let ch = match (top, bot) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => '\u{00A0}',
            };
            out.push(ch);
        }
        out.push('\n');
        r += 2;
    }
    out
}
