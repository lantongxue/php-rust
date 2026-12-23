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

/// php_filter_validate_domain_ex core. `is_alnum` is the locale
/// ctype predicate supplied by the adapter (non-C locale
/// behaviour unchanged). Reads past the logical end in the
/// original (stripped trailing dot / NUL terminator) are
/// reproduced via the full slice plus a 0 fallback.
pub fn validate_domain(domain: &[u8], hostname: bool, is_alnum: impl Fn(u8) -> bool) -> bool {
    let mut l = domain.len();
    if l > 0 && domain[l - 1] == b'.' {
        l -= 1;
    }
    if l > 253 {
        return false;
    }
    let first = domain.first().copied().unwrap_or(0);
    if first == b'.' || (hostname && !is_alnum(first)) {
        return false;
    }
    let next = |idx: usize| domain.get(idx + 1).copied().unwrap_or(0);
    let mut i: u8 = 1;
    for idx in 0..l {
        let c = domain[idx];
        if c == b'.' {
            if next(idx) == b'.'
                || (hostname && (!is_alnum(domain[idx - 1]) || !is_alnum(next(idx))))
            {
                return false;
            }
            i = 1;
        } else {
            if i > 63
                || (hostname && (c != b'-' || next(idx) == 0) && !is_alnum(c))
            {
                return false;
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

/// is_userinfo_valid core (validate_url user/password parts).
/// Locale predicates from the adapter. Faithful quirks: a NUL
/// byte matches the strchr terminator and counts as valid, and
/// the first %-escape hex digit is checked with isdigit only.
pub fn is_userinfo_valid(
    s: &[u8],
    is_alpha: impl Fn(u8) -> bool,
    is_digit: impl Fn(u8) -> bool,
    is_xdigit: impl Fn(u8) -> bool,
) -> bool {
    const VALID: &[u8] = b"-._~!$&'()*+,;=:";
    let mut idx = 0;
    while idx < s.len() {
        let c = s[idx];
        if is_alpha(c) || is_digit(c) || c == 0 || VALID.contains(&c) {
            idx += 1;
        } else if c == b'%'
            && idx + 2 < s.len()
            && is_digit(s[idx + 1])
            && is_xdigit(s[idx + 2])
        {
            idx += 3;
        } else {
            return false;
        }
    }
    true
}

/// php_filter_is_valid_ipv6_hostname bracket check: returns the
/// inner slice for a `[..]` host, None otherwise. The adapter
/// runs the IPv6 validator on the inner part.
pub fn ipv6_hostname_inner(s: &[u8]) -> Option<&[u8]> {
    if s.len() >= 2 && s[0] == b'[' && s[s.len() - 1] == b']' {
        Some(&s[1..s.len() - 1])
    } else {
        None
    }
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
    #[test]
    fn domain_shapes() {
        let alnum = |c: u8| c.is_ascii_alphanumeric();
        assert!(validate_domain(b"example.com", true, alnum));
        assert!(validate_domain(b"example.com.", true, alnum));
        assert!(validate_domain(b"", false, alnum));
        assert!(!validate_domain(b"", true, alnum));
        assert!(!validate_domain(b".example.com", false, alnum));
        assert!(!validate_domain(b"example..com", false, alnum));
        assert!(!validate_domain(b"-example.com", true, alnum));
        assert!(validate_domain(b"-example.com", false, alnum));
        assert!(!validate_domain(b"example-.com", true, alnum));
        assert!(validate_domain(b"a-b.example", true, alnum));
        assert!(!validate_domain(b"example.com-", true, alnum));
        assert!(validate_domain(b"example.com-", false, alnum));
        assert!(!validate_domain(b"exa mple.com", true, alnum));
        assert!(validate_domain(&[b'a'; 63], true, alnum));
        assert!(!validate_domain(&[b'a'; 64], true, alnum));
        let d253 = [vec![b'a'; 63], vec![b'.'], vec![b'a'; 63], vec![b'.'],
                    vec![b'a'; 63], vec![b'.'], vec![b'a'; 61]].concat();
        assert_eq!(d253.len(), 253);
        assert!(validate_domain(&d253, false, alnum));
        let mut d254 = d253.clone(); d254.push(b'a');
        assert!(!validate_domain(&d254, false, alnum));
        assert!(!validate_domain(&[b'a'; 253], false, alnum));
    }

    #[test]
    fn userinfo_shapes() {
        let alpha = |c: u8| c.is_ascii_alphabetic();
        let digit = |c: u8| c.is_ascii_digit();
        let xdigit = |c: u8| c.is_ascii_hexdigit();
        assert!(is_userinfo_valid(b"user.name-1_~!$&'()*+,;=:", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"a%1fb", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%afb", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%1", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a%", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a b", alpha, digit, xdigit));
        assert!(!is_userinfo_valid(b"a/b", alpha, digit, xdigit));
        assert!(is_userinfo_valid(b"a\0b", alpha, digit, xdigit));
    }

    #[test]
    fn ipv6_hostname_brackets() {
        assert_eq!(ipv6_hostname_inner(b"[::1]"), Some(&b"::1"[..]));
        assert_eq!(ipv6_hostname_inner(b"[]"), Some(&b""[..]));
        assert_eq!(ipv6_hostname_inner(b"::1"), None);
        assert_eq!(ipv6_hostname_inner(b"["), None);
        assert_eq!(ipv6_hostname_inner(b""), None);
        assert_eq!(ipv6_hostname_inner(b"[::1"), None);
    }
}
