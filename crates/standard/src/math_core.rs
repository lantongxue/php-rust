#![forbid(unsafe_code)]

//! Safe kernels for ext/standard math.c. The unsafe adapters in
//! ext_standard_math.rs own zend_string allocation, locale/libc
//! formatting calls and overflow-checked sizing, and hand plain
//! slices/values in here.

/// number_format write core shared by _php_math_number_format_ex
/// (float path: `integral`/`fraction` split at the locale decimal
/// point of the %.*F rendering) and _php_math_number_format_long
/// (integer path: `fraction` empty). Writes
/// `[-]grouped-integral[dec_point fraction zero-padded to
/// `decimals`]` plus a NUL terminator into `out`, which the
/// adapter sized with the original zend_safe_addmult arithmetic,
/// and returns the length without the terminator. A `None`
/// separator/point mirrors the C NULL pointer (no grouping, no
/// decimal point); `decimals == 0` writes no fraction at all.
pub fn write_number_format(
    integral: &[u8],
    fraction: &[u8],
    decimals: usize,
    dec_point: Option<&[u8]>,
    thousand_sep: Option<&[u8]>,
    negative: bool,
    out: &mut [u8],
) -> usize {
    let mut pos = 0usize;
    let put = |out: &mut [u8], bytes: &[u8], pos: &mut usize| {
        out[*pos..*pos + bytes.len()].copy_from_slice(bytes);
        *pos += bytes.len();
    };
    if negative {
        put(out, b"-", &mut pos);
    }
    for (i, &digit) in integral.iter().enumerate() {
        if let Some(sep) = thousand_sep {
            if i > 0 && (integral.len() - i) % 3 == 0 {
                put(out, sep, &mut pos);
            }
        }
        put(out, &[digit], &mut pos);
    }
    if decimals != 0 {
        if let Some(point) = dec_point {
            put(out, point, &mut pos);
        }
        put(out, fraction, &mut pos);
        for _ in fraction.len()..decimals {
            put(out, b"0", &mut pos);
        }
    }
    out[pos] = 0;
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(
        integral: &[u8],
        fraction: &[u8],
        decimals: usize,
        dec_point: Option<&[u8]>,
        thousand_sep: Option<&[u8]>,
        negative: bool,
    ) -> Vec<u8> {
        let mut buf = vec![0u8; 128];
        let len = write_number_format(
            integral,
            fraction,
            decimals,
            dec_point,
            thousand_sep,
            negative,
            &mut buf,
        );
        assert_eq!(buf[len], 0);
        buf[..len].to_vec()
    }

    #[test]
    fn number_format_grouping_and_padding() {
        // Oracle-measured shapes: number_format(1234567.891, 2),
        // number_format(-1234.5, 2, ',', ' '), integer path
        // number_format(1234567, 2), no-separator and
        // no-decimal-point variants.
        assert_eq!(
            render(b"1234567", b"89", 2, Some(b"."), Some(b","), false),
            b"1,234,567.89"
        );
        assert_eq!(
            render(b"1234", b"50", 2, Some(b","), Some(b" "), true),
            b"-1 234,50"
        );
        assert_eq!(
            render(b"1234567", b"", 2, Some(b"."), Some(b","), false),
            b"1,234,567.00"
        );
        assert_eq!(
            render(b"1234567", b"89", 2, Some(b"."), None, false),
            b"1234567.89"
        );
        assert_eq!(
            render(b"1234567", b"89", 2, None, Some(b","), false),
            b"1,234,56789"
        );
        assert_eq!(
            render(b"100", b"", 0, Some(b"."), Some(b","), false),
            b"100"
        );
        assert_eq!(
            render(b"0", b"5", 3, Some(b"."), Some(b","), false),
            b"0.500"
        );
        assert_eq!(
            render(b"12", b"", 0, Some(b"."), Some(b"--"), true),
            b"-12"
        );
        assert_eq!(
            render(b"1234", b"", 0, Some(b"."), Some(b"--"), false),
            b"1--234"
        );
    }
}
