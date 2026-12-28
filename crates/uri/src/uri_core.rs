#![forbid(unsafe_code)]
//! Pure RFC3986 port-text parsing for ext/uri, extracted on
//! the pure-Rust line. The adapter owns the uriparser text
//! range; this kernel is the exact upstream
//! `port_str_to_zend_long_checked`: strip leading zeros
//! (keeping one), reject more than MAX_LENGTH_OF_LONG (20)
//! remaining bytes, then strtoull base 10 with saturation,
//! rejecting anything above ZEND_LONG_MAX as -1.

/// Parse port text to a zend_long, or -1 when out of range,
/// exactly as upstream (including strtoull's whitespace /
/// sign / stop-at-non-digit behaviour on the stripped text).
pub fn port_str_to_long_checked(text: &[u8]) -> i64 {
    let mut text = text;
    while text.len() > 1 && text[0] == b'0' {
        text = &text[1..];
    }
    if text.len() > 20 {
        return -1;
    }
    // strtoull: skip C whitespace, optional sign, digits;
    // no digits yields 0; overflow saturates at u64::MAX.
    let mut i = 0;
    while i < text.len() && matches!(text[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut negative = false;
    if i < text.len() && (text[i] == b'+' || text[i] == b'-') {
        negative = text[i] == b'-';
        i += 1;
    }
    let mut result: u64 = 0;
    let mut any = false;
    while i < text.len() && text[i].is_ascii_digit() {
        any = true;
        result = result
            .saturating_mul(10)
            .saturating_add((text[i] - b'0') as u64);
        i += 1;
    }
    if !any {
        result = 0;
    } else if negative {
        result = result.wrapping_neg();
    }
    if result > i64::MAX as u64 {
        return -1;
    }
    result as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(port_str_to_long_checked(b"80"), 80);
        assert_eq!(port_str_to_long_checked(b"00080"), 80);
        assert_eq!(port_str_to_long_checked(b"0"), 0);
        assert_eq!(port_str_to_long_checked(b"0000"), 0);
        assert_eq!(port_str_to_long_checked(b""), 0);
        assert_eq!(port_str_to_long_checked(b"65535"), 65535);
        assert_eq!(port_str_to_long_checked(b"9223372036854775807"), i64::MAX);
        assert_eq!(port_str_to_long_checked(b"9223372036854775808"), -1);
        // 21 digits after zero-strip: length reject.
        assert_eq!(port_str_to_long_checked(b"100000000000000000000"), -1);
        // Leading zeros do not count toward the length.
        assert_eq!(port_str_to_long_checked(b"00000000000000000000080"), 80);
        // strtoull stop-at-non-digit and sign quirks preserved.
        assert_eq!(port_str_to_long_checked(b"80abc"), 80);
        assert_eq!(port_str_to_long_checked(b"abc"), 0);
        assert_eq!(port_str_to_long_checked(b"-1"), -1);
        assert_eq!(port_str_to_long_checked(b" 42"), 42);
    }
}
