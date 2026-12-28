#![forbid(unsafe_code)]
//! Pure lexbor encoding / punycode scalar helpers.

pub fn decode_utf8_length(data: u8) -> u8 {
    if data < 0x80 {
        1
    } else if data & 0xe0 == 0xc0 {
        2
    } else if data & 0xf0 == 0xe0 {
        3
    } else if data & 0xf8 == 0xf0 {
        4
    } else {
        0
    }
}

pub fn encode_utf8_length(cp: u32) -> i8 {
    if cp < 0x80 {
        1
    } else if cp < 0x800 {
        2
    } else if cp < 0x10000 {
        3
    } else if cp < 0x110000 {
        4
    } else {
        0
    }
}

pub fn punycode_encode_digit(d: usize) -> i8 {
    d.wrapping_add(22)
        .wrapping_add(75 * (d < 26) as usize) as i8
}

pub fn punycode_decode_digit(cp: u32) -> usize {
    // BASE = 36 for invalid digits (upstream).
    if cp.wrapping_sub(48) < 10 {
        cp.wrapping_sub(22) as usize
    } else if cp.wrapping_sub(65) < 26 {
        cp.wrapping_sub(65) as usize
    } else if cp.wrapping_sub(97) < 26 {
        cp.wrapping_sub(97) as usize
    } else {
        36
    }
}

pub fn punycode_adapt(mut delta: usize, numpoints: usize, firsttime: bool) -> usize {
    // BASE=36 TMIN=1 TMAX=26 SKEW=38 DAMP=700 (upstream constants).
    delta = if firsttime {
        delta.wrapping_div(700)
    } else {
        delta >> 1
    };
    delta = delta.wrapping_add(delta.wrapping_div(numpoints));
    let mut k = 0usize;
    while delta > ((36 - 1) * 26 / 2) as usize {
        delta = delta.wrapping_div((36 - 1) as usize);
        k = k.wrapping_add(36);
    }
    k.wrapping_add(
        ((36 - 1 + 1) as usize)
            .wrapping_mul(delta)
            .wrapping_div(delta.wrapping_add(38)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexbor_core_vectors() {
        assert_eq!(decode_utf8_length(0x41), 1);
        assert_eq!(decode_utf8_length(0xc3), 2);
        assert_eq!(decode_utf8_length(0xe2), 3);
        assert_eq!(decode_utf8_length(0xf0), 4);
        assert_eq!(decode_utf8_length(0x80), 0);
        assert_eq!(decode_utf8_length(0xff), 0);
        assert_eq!(encode_utf8_length(0x7f), 1);
        assert_eq!(encode_utf8_length(0x80), 2);
        assert_eq!(encode_utf8_length(0x800), 3);
        assert_eq!(encode_utf8_length(0x10000), 4);
        assert_eq!(encode_utf8_length(0x110000), 0);
        assert_eq!(punycode_encode_digit(0), b'a' as i8);
        assert_eq!(punycode_encode_digit(25), b'z' as i8);
        assert_eq!(punycode_encode_digit(26), b'0' as i8);
        assert_eq!(punycode_encode_digit(35), b'9' as i8);
        assert_eq!(punycode_decode_digit(b'a' as u32), 0);
        assert_eq!(punycode_decode_digit(b'Z' as u32), 25);
        assert_eq!(punycode_decode_digit(b'0' as u32), 26);
        assert_eq!(punycode_decode_digit(b'9' as u32), 35);
        assert_eq!(punycode_decode_digit(b'-' as u32), 36);
        // RFC 3492 adapt examples / known values.
        assert_eq!(punycode_adapt(0, 1, true), 0);
        assert_eq!(punycode_adapt(700, 1, true), 1);
        assert_eq!(punycode_adapt(100, 2, false), 23);
    }
}
