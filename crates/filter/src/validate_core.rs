#![forbid(unsafe_code)]

//! Safe kernels for ext/filter logical_filters.c. The unsafe
//! adapters own zval/option/exception handling and hand plain
//! slices in here.

/// php_filter_parse_hex core: parse a hex string into a zend_long,
/// None on a non-hex byte or overflow past ULONG_MAX (the
/// original bound is `!(zend_long)0` cast to zend_ulong, i.e.
/// u64::MAX, so values wrap into negative zend_longs).
pub fn parse_hex(src: &[u8]) -> Option<i64> {
    let mut ctx: u64 = 0;
    for &c in src {
        let n = match c {
            b'0'..=b'9' => (c - b'0') as u64,
            b'a'..=b'f' => (c - (b'a' - 10)) as u64,
            b'A'..=b'F' => (c - (b'A' - 10)) as u64,
            _ => return None,
        };
        if ctx > u64::MAX / 16 {
            return None;
        }
        ctx = ctx.wrapping_mul(16);
        if ctx > u64::MAX.wrapping_sub(n) {
            return None;
        }
        ctx = ctx.wrapping_add(n);
    }
    Some(ctx as i64)
}

/// php_filter_validate_mac shape/hex core: 14-byte dotted form
/// (3 tokens of 4) or 17-byte `-`/`:` form (6 tokens of 2), each
/// token hex, separators consistent. `exp_separator` is the
/// validated one-byte "separator" option when set.
pub fn validate_mac(input: &[u8], exp_separator: Option<u8>) -> bool {
    let (tokens, length, separator) = if input.len() == 14 {
        (3usize, 4usize, b'.')
    } else if input.len() == 17 && input[2] == b'-' {
        (6, 2, b'-')
    } else if input.len() == 17 && input[2] == b':' {
        (6, 2, b':')
    } else {
        return false;
    };
    if let Some(exp) = exp_separator {
        if separator != exp {
            return false;
        }
    }
    for i in 0..tokens {
        let offset = i * (length + 1);
        if i < tokens - 1 && input[offset + length] != separator {
            return false;
        }
        if parse_hex(&input[offset..offset + length]).is_none() {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parse() {
        assert_eq!(parse_hex(b"ff"), Some(255));
        assert_eq!(parse_hex(b"FF"), Some(255));
        assert_eq!(parse_hex(b""), Some(0));
        assert_eq!(parse_hex(b"7fffffffffffffff"), Some(i64::MAX));
        assert_eq!(parse_hex(b"8000000000000000"), Some(i64::MIN));
        assert_eq!(parse_hex(b"ffffffffffffffff"), Some(-1));
        assert_eq!(parse_hex(b"10000000000000000"), None);
        assert_eq!(parse_hex(b"fg"), None);
    }

    #[test]
    fn mac_shapes() {
        assert!(validate_mac(b"01:23:45:67:89:ab", None));
        assert!(validate_mac(b"01-23-45-67-89-AB", None));
        assert!(validate_mac(b"0123.4567.89ab", None));
        assert!(validate_mac(b"01:23:45:67:89:ab", Some(b':')));
        assert!(!validate_mac(b"01:23:45:67:89:ab", Some(b'-')));
        assert!(!validate_mac(b"01:23-45:67:89:ab", None));
        assert!(!validate_mac(b"01:23:45:67:89:ag", None));
        assert!(!validate_mac(b"0123:4567:89ab", None));
        assert!(!validate_mac(b"01:23:45:67:89", None));
        assert!(!validate_mac(b"", None));
    }
}
