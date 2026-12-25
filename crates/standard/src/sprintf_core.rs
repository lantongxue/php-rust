#![forbid(unsafe_code)]

//! Safe kernels for ext/standard/formatted_print.c integer
//! formatting. The unsafe adapters own zend_string buffer
//! growth and padding/alignment via php_sprintf_appendstring.

/// php_sprintf_appendint digit core: write the decimal form of
/// `number` (with '-' or, when always_sign, '+') into the tail
/// of `out`, returning (start index, negative). `out` must hold
/// at least 21 bytes; the original uses a 500-byte numbuf and
/// stops at i > 1, which never binds for a 64-bit long.
pub fn format_int(number: i64, always_sign: bool, out: &mut [u8]) -> (usize, bool) {
    let neg = php_zend_type_core::value_is_negative(number);
    let mut magn = if neg {
        (-(number + 1) as u64).wrapping_add(1)
    } else {
        number as u64
    };
    let mut i = out.len() - 1;
    out[i] = 0;
    loop {
        let nmagn = magn / 10;
        i -= 1;
        out[i] = (magn - nmagn * 10) as u8 + b'0';
        magn = nmagn;
        if !(php_zend_type_core::value_is_positive(magn) && i > 1) {
            break;
        }
    }
    if neg {
        i -= 1;
        out[i] = b'-';
    } else if always_sign {
        i -= 1;
        out[i] = b'+';
    }
    (i, neg)
}

/// php_sprintf_appenduint digit core: decimal form of `number`
/// into the tail of `out`, returning the start index.
pub fn format_uint(number: u64, out: &mut [u8]) -> usize {
    let mut magn = number;
    let mut i = out.len() - 1;
    out[i] = 0;
    loop {
        let nmagn = magn / 10;
        i -= 1;
        out[i] = (magn - nmagn * 10) as u8 + b'0';
        magn = nmagn;
        if !(php_zend_type_core::value_is_positive(magn) && php_zend_type_core::value_is_positive(i)) {
            break;
        }
    }
    i
}

/// php_sprintf_append2n digit core: base-2^n form of `number`
/// (as unsigned) using `chartable` digits, into the tail of
/// `out`, returning the start index.
pub fn format_2n(number: i64, n: u32, chartable: &[u8], out: &mut [u8]) -> usize {
    let andbits = (1u64 << n) - 1;
    let mut num = number as u64;
    let mut i = out.len() - 1;
    out[i] = 0;
    loop {
        i -= 1;
        out[i] = chartable[(num & andbits) as usize];
        num >>= n;
        if php_zend_type_core::value_is_zero(num) {
            break;
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_uint_2n() {
        let mut buf = [0u8; 500];
        let s = |buf: &[u8], i: usize| buf[i..buf.len() - 1].to_vec();
        let (i, neg) = format_int(0, false, &mut buf);
        assert_eq!((s(&buf, i), neg), (b"0".to_vec(), false));
        let (i, neg) = format_int(i64::MIN, false, &mut buf);
        assert_eq!((s(&buf, i), neg), (b"-9223372036854775808".to_vec(), true));
        let (i, _) = format_int(42, true, &mut buf);
        assert_eq!(s(&buf, i), b"+42");
        let (i, _) = format_int(-42, true, &mut buf);
        assert_eq!(s(&buf, i), b"-42");
        let i = format_uint(u64::MAX, &mut buf);
        assert_eq!(s(&buf, i), b"18446744073709551615");
        let i = format_2n(-1, 4, b"0123456789abcdef", &mut buf);
        assert_eq!(s(&buf, i), b"ffffffffffffffff");
        let i = format_2n(8, 3, b"01234567", &mut buf);
        assert_eq!(s(&buf, i), b"10");
        let i = format_2n(5, 1, b"01", &mut buf);
        assert_eq!(s(&buf, i), b"101");
        let i = format_2n(0, 4, b"0123456789ABCDEF", &mut buf);
        assert_eq!(s(&buf, i), b"0");
    }
}
