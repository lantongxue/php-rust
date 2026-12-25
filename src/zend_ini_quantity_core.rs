#![forbid(unsafe_code)]

//! Safe kernel for Zend/zend_ini.c zend_ini_parse_quantity_internal
//! (and its zend_ini_consume_quantity_prefix helper). The unsafe
//! adapter in zend_ini.rs owns the zend_string reads/writes; the
//! locale isdigit predicate and the escaped-string writer are
//! passed in as closures so non-C-locale behaviour and the exact
//! error-string bytes are preserved.
//!
//! Faithful points: strtoull base-0 semantics (leading 0 is octal,
//! so "010" is 8 and "08" stops at the 8), saturation on ERANGE,
//! the signed/unsigned overflow adjustments, K/M/G multipliers
//! taken from the last non-whitespace byte, and reads of the byte
//! at/past the trimmed end (the C code reads the whitespace or
//! NUL terminator there).

fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// zend_ini_consume_quantity_prefix: index just past any
/// whitespace/sign/base-prefix starting at `digits`, or `digits`
/// itself when there is none. `byte_at` reads past the trimmed
/// end the way the C code reads the terminator.
fn consume_quantity_prefix(
    digits: usize,
    end: usize,
    base: u32,
    byte_at: &dyn Fn(usize) -> u8,
    isdigit: &dyn Fn(u8) -> bool,
) -> usize {
    let mut i = digits;
    while i < end && is_whitespace(byte_at(i)) {
        i += 1;
    }
    if byte_at(i) == b'+' || byte_at(i) == b'-' {
        i += 1;
    }
    if byte_at(i) == b'0' && !isdigit(byte_at(i + 1)) {
        if i + 1 == end {
            return i;
        }
        match byte_at(i + 1) {
            b'x' | b'X' | b'o' | b'O' => i += 2,
            b'b' | b'B' => {
                if base != 16 {
                    i += 2;
                }
            }
            _ => {}
        }
    }
    i
}

/// strtoull over value[start..] with the given base (0 = C
/// auto-detect). The caller guarantees value[start] is a digit,
/// so no leading whitespace/sign handling is needed. Returns
/// (value, end_index, erange); saturates to u64::MAX on overflow
/// and keeps consuming valid digits, like glibc.
fn strtoull(value: &[u8], start: usize, base: u32) -> (u64, usize, bool) {
    let mut i = start;
    let mut base = base;
    if crate::zend_type_core::value_is_zero(base) {
        if value[i] == b'0'
            && i + 2 < value.len()
            && matches!(value[i + 1], b'x' | b'X')
            && (value[i + 2] as char).is_ascii_hexdigit()
        {
            base = 16;
            i += 2;
        } else if value[i] == b'0' {
            base = 8;
        } else {
            base = 10;
        }
    }
    let mut retval: u64 = 0;
    let mut erange = false;
    let mut any = false;
    while i < value.len() {
        let c = value[i];
        let digit = match c {
            b'0'..=b'9' => (c - b'0') as u32,
            b'a'..=b'z' => (c - b'a') as u32 + 10,
            b'A'..=b'Z' => (c - b'A') as u32 + 10,
            _ => break,
        };
        if digit >= base {
            break;
        }
        any = true;
        if !erange {
            match retval
                .checked_mul(base as u64)
                .and_then(|v| v.checked_add(digit as u64))
            {
                Some(v) => retval = v,
                None => {
                    retval = u64::MAX;
                    erange = true;
                }
            }
        }
        i += 1;
    }
    if !any {
        return (0, start, false);
    }
    (retval, i, erange)
}

fn escaped(value: &[u8], escape: &dyn Fn(&[u8], &mut Vec<u8>)) -> Vec<u8> {
    let mut out = Vec::new();
    escape(value, &mut out);
    out
}

fn message(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

/// zend_ini_parse_quantity_internal. Returns the quantity bits
/// and the error string bytes (None when the C code sets
/// *errstr to NULL).
pub fn parse_quantity(
    value: &[u8],
    unsigned_result: bool,
    isdigit: &dyn Fn(u8) -> bool,
    escape: &dyn Fn(&[u8], &mut Vec<u8>),
) -> (u64, Option<Vec<u8>>) {
    let byte_at = |i: usize| -> u8 {
        if i < value.len() {
            value[i]
        } else {
            0
        }
    };
    let mut digits = 0usize;
    let mut end = value.len();
    while digits < end && is_whitespace(value[digits]) {
        digits += 1;
    }
    while digits < end && is_whitespace(value[end - 1]) {
        end -= 1;
    }
    if digits == end {
        return (0, None);
    }
    let mut is_negative = false;
    if byte_at(digits) == b'+' {
        digits += 1;
    } else if byte_at(digits) == b'-' {
        is_negative = true;
        digits += 1;
    }
    if !isdigit(byte_at(digits)) {
        let invalid = escaped(value, escape);
        return (
            0,
            Some(message(&[
                b"Invalid quantity \"",
                &invalid,
                b"\": no valid leading digits, interpreting as \"0\" for backwards compatibility",
            ])),
        );
    }
    let mut base: u32 = 0;
    if byte_at(digits) == b'0' && !isdigit(byte_at(digits + 1)) {
        if digits + 1 == end {
            return (0, None);
        }
        match byte_at(digits + 1) {
            b'g' | b'G' | b'm' | b'M' | b'k' | b'K' => {}
            b'x' | b'X' | b'o' | b'O' | b'b' | b'B' => {
                base = match byte_at(digits + 1) {
                    b'x' | b'X' => 16,
                    b'o' | b'O' => 8,
                    _ => 2,
                };
                digits += 2;
                if digits == end
                    || digits != consume_quantity_prefix(digits, end, base, &byte_at, isdigit)
                {
                    let invalid = escaped(value, escape);
                    return (
                        0,
                        Some(message(&[
                            b"Invalid quantity \"",
                            &invalid,
                            b"\": no digits after base prefix, interpreting as \"0\" for backwards compatibility",
                        ])),
                    );
                }
            }
            other => {
                return (
                    0,
                    Some(message(&[
                        b"Invalid prefix \"0",
                        &[other],
                        b"\", interpreting as \"0\" for backwards compatibility",
                    ])),
                );
            }
        }
    }
    let (mut retval, mut digits_end, erange) = strtoull(value, digits, base);
    let mut overflow = false;
    if erange {
        overflow = true;
    } else if unsigned_result {
        if is_negative {
            if crate::zend_type_core::value_is_one(retval) && digits_end == end {
                retval = u64::MAX;
            } else {
                overflow = true;
            }
        }
    } else if is_negative && retval == (i64::MAX as u64) + 1 {
        retval = 0u64.wrapping_sub(retval);
    } else if (retval as i64) < 0 {
        overflow = true;
    } else if is_negative {
        retval = 0u64.wrapping_sub(retval);
    }
    if digits_end == digits {
        let invalid = escaped(value, escape);
        return (
            0,
            Some(message(&[
                b"Invalid quantity \"",
                &invalid,
                b"\": no valid leading digits, interpreting as \"0\" for backwards compatibility",
            ])),
        );
    }
    while digits_end < end && is_whitespace(value[digits_end]) {
        digits_end += 1;
    }
    if digits_end != end {
        let factor: u64 = match value[end - 1] {
            b'g' | b'G' => 1 << 30,
            b'm' | b'M' => 1 << 20,
            b'k' | b'K' => 1 << 10,
            _ => {
                let invalid = escaped(value, escape);
                let interpreted = escaped(&value[..digits_end], escape);
                let chr = escaped(&value[end - 1..end], escape);
                return (
                    retval,
                    Some(message(&[
                        b"Invalid quantity \"",
                        &invalid,
                        b"\": unknown multiplier \"",
                        &chr,
                        b"\", interpreting as \"",
                        &interpreted,
                        b"\" for backwards compatibility",
                    ])),
                );
            }
        };
        if !overflow {
            if !unsigned_result {
                let sretval = retval as i64;
                if crate::zend_type_core::value_is_positive(sretval) {
                    overflow = sretval > i64::MAX / factor as i64;
                } else {
                    overflow = sretval < i64::MIN / factor as i64;
                }
            } else {
                overflow = retval > u64::MAX / factor;
            }
        }
        retval = retval.wrapping_mul(factor);
        if digits_end != end - 1 {
            let invalid = escaped(value, escape);
            let interpreted = escaped(&value[..digits_end], escape);
            let chr = escaped(&value[end - 1..end], escape);
            return (
                retval,
                Some(message(&[
                    b"Invalid quantity \"",
                    &invalid,
                    b"\", interpreting as \"",
                    &interpreted,
                    &chr,
                    b"\" for backwards compatibility",
                ])),
            );
        }
    }
    if overflow {
        let invalid = escaped(value, escape);
        return (
            retval,
            Some(message(&[
                b"Invalid quantity \"",
                &invalid,
                b"\": value is out of range, using overflow result for backwards compatibility",
            ])),
        );
    }
    (retval, None)
}


/// zend_ini_parse_bool: exact-length case-insensitive
/// "true"/"yes"/"on" (zend_binary_strcasecmp ASCII tolower
/// map), else atoi(value) != 0. atoi is (int)strtol: locale
/// isspace skipping (passed in), sign, decimal digits with
/// long saturation, then truncation to int.
pub fn parse_bool(value: &[u8], isspace: &dyn Fn(u8) -> bool) -> bool {
    fn eq_ci(value: &[u8], word: &[u8]) -> bool {
        value.len() == word.len()
            && value
                .iter()
                .zip(word.iter())
                .all(|(&a, &b)| a.to_ascii_lowercase() == b)
    }
    if eq_ci(value, b"true") || eq_ci(value, b"yes") || eq_ci(value, b"on") {
        return true;
    }
    let byte_at = |i: usize| -> u8 {
        if i < value.len() {
            value[i]
        } else {
            0
        }
    };
    let mut i = 0usize;
    while isspace(byte_at(i)) && i < value.len() {
        i += 1;
    }
    let mut neg = false;
    if byte_at(i) == b'-' {
        neg = true;
        i += 1;
    } else if byte_at(i) == b'+' {
        i += 1;
    }
    let mut acc: u64 = 0;
    let mut any = false;
    let mut saturated = false;
    while byte_at(i).is_ascii_digit() {
        any = true;
        if !saturated {
            match acc
                .checked_mul(10)
                .and_then(|v| v.checked_add((byte_at(i) - b'0') as u64))
            {
                Some(v) => acc = v,
                None => saturated = true,
            }
        }
        i += 1;
    }
    if !any {
        return false;
    }
    // strtol saturation to LONG_MAX / LONG_MIN, then (int) cast.
    let long_val: i64 = if saturated || acc > (i64::MAX as u64) + if neg { 1 } else { 0 } {
        if neg {
            i64::MIN
        } else {
            i64::MAX
        }
    } else if neg {
        (acc as i64).wrapping_neg()
    } else {
        acc as i64
    };
    (long_val as i32) != 0
}

/// zend_atol_internal suffix scaling (Zend/zend_operators.c):
/// the last byte selects how many wrapping *1024 steps apply
/// (g/G three, m/M two, k/K one, anything else none). The
/// adapter owns strlen/strtoll base-0 and the zend_long cast.
pub fn atol_apply_suffix(value: u64, last: Option<u8>) -> u64 {
    let steps = match last {
        Some(b'g' | b'G') => 3,
        Some(b'm' | b'M') => 2,
        Some(b'k' | b'K') => 1,
        _ => 0,
    };
    let mut v = value;
    for _ in 0..steps {
        v = v.wrapping_mul(1024);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::{atol_apply_suffix, parse_bool, parse_quantity};

    fn isdigit(c: u8) -> bool {
        c.is_ascii_digit()
    }

    // Test-local copy of the escaped-string rules (the real one
    // lives in zend_smart_str_core and is tested there).
    fn escape(bytes: &[u8], out: &mut Vec<u8>) {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        for &c in bytes {
            match c {
                b'\n' => out.extend_from_slice(b"\\n"),
                b'\r' => out.extend_from_slice(b"\\r"),
                b'\t' => out.extend_from_slice(b"\\t"),
                0x0c => out.extend_from_slice(b"\\f"),
                0x0b => out.extend_from_slice(b"\\v"),
                b'\\' => out.extend_from_slice(b"\\\\"),
                0x1b => out.extend_from_slice(b"\\e"),
                _ if c < 32 || c > 126 => {
                    out.extend_from_slice(b"\\x");
                    out.push(HEX[(c >> 4) as usize]);
                    out.push(HEX[(c & 0xf) as usize]);
                }
                _ => out.push(c),
            }
        }
    }

    fn signed(value: &[u8]) -> (i64, Option<Vec<u8>>) {
        let (v, e) = parse_quantity(value, false, &isdigit, &escape);
        (v as i64, e)
    }

    #[test]
    fn oracle_vectors() {
        // Values measured on the C oracle via ini_parse_quantity.
        let ok: &[(&[u8], i64)] = &[
            (b"", 0),
            (b" ", 0),
            (b"0", 0),
            (b"00", 0),
            (b"010", 8),
            (b"0x10", 16),
            (b"0Xff", 255),
            (b"0o17", 15),
            (b"0b101", 5),
            (b"123", 123),
            (b" 123 ", 123),
            (b"-123", -123),
            (b"1K", 1024),
            (b"1M", 1048576),
            (b"2g", 2147483648),
            (b"1 K", 1024),
            (b"-1K", -1024),
            (b"0x10K", 16384),
            (b"010K", 8192),
            (b"0000123", 83),
            (b"-9223372036854775808", i64::MIN),
            (b"8589934591G", 9223372035781033984),
            (b"-8589934592G", i64::MIN),
            (b"  -0x10  ", -16),
        ];
        for (input, want) in ok {
            let (got, err) = signed(input);
            assert_eq!(got, *want, "input {:?}", String::from_utf8_lossy(input));
            assert!(err.is_none(), "input {:?}", String::from_utf8_lossy(input));
        }
        let bad: &[(&[u8], i64, &[u8])] = &[
            (b"08", 0, b"Invalid quantity \"08\": unknown multiplier \"8\", interpreting as \"0\" for backwards compatibility"),
            (b"1T", 1, b"Invalid quantity \"1T\": unknown multiplier \"T\", interpreting as \"1\" for backwards compatibility"),
            (b"abc", 0, b"Invalid quantity \"abc\": no valid leading digits, interpreting as \"0\" for backwards compatibility"),
            (b"0z", 0, b"Invalid prefix \"0z\", interpreting as \"0\" for backwards compatibility"),
            (b"0x", 0, b"Invalid quantity \"0x\": no digits after base prefix, interpreting as \"0\" for backwards compatibility"),
            (b"0xG", 0, b"Invalid quantity \"0xG\": no valid leading digits, interpreting as \"0\" for backwards compatibility"),
            (b"12aK", 12288, b"Invalid quantity \"12aK\", interpreting as \"12K\" for backwards compatibility"),
            (b"9223372036854775808", i64::MIN, b"Invalid quantity \"9223372036854775808\": value is out of range, using overflow result for backwards compatibility"),
            (b"-9223372036854775809", -9223372036854775807, b"Invalid quantity \"-9223372036854775809\": value is out of range, using overflow result for backwards compatibility"),
            (b"18446744073709551616", -1, b"Invalid quantity \"18446744073709551616\": value is out of range, using overflow result for backwards compatibility"),
            (b"42\x00", 42, b"Invalid quantity \"42\\x00\": unknown multiplier \"\\x00\", interpreting as \"42\" for backwards compatibility"),
            (b"0\xff", 0, b"Invalid prefix \"0\xff\", interpreting as \"0\" for backwards compatibility"),
        ];
        for (input, want, want_err) in bad {
            let (got, err) = signed(input);
            assert_eq!(got, *want, "input {:?}", String::from_utf8_lossy(input));
            assert_eq!(err.as_deref(), Some(*want_err), "input {:?}", String::from_utf8_lossy(input));
        }
        // Unsigned mode (zend_ini_parse_uquantity).
        let unsigned = |value: &[u8]| parse_quantity(value, true, &isdigit, &escape);
        assert_eq!(unsigned(b"-1"), (u64::MAX, None));
        assert_eq!(unsigned(b"18446744073709551615"), (u64::MAX, None));
        let (v, e) = unsigned(b"-2");
        assert_eq!(v, 2);
        assert!(e.is_some());
        let (v, e) = unsigned(b"18446744073709551616");
        assert_eq!(v, u64::MAX);
        assert!(e.is_some());
    }

    #[test]
    fn parse_bool_vectors() {
        let isspace = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
        for (input, want) in [
            (&b"true"[..], true),
            (b"True", true),
            (b"yes", true),
            (b"on", true),
            (b"1", true),
            (b"0", false),
            (b"", false),
            (b"false", false),
            (b"off", false),
            (b"-1", true),
            (b" 1", true),
            (b"truex", false),
            (b"4294967296", false),
            (b"4294967297", true),
            (b"99999999999999999999", true),
            (b"-4294967296", false),
            (b"0x1", false),
            (b"+1", true),
            (b"  true", false),
            (b"1abc", true),
            (b"-0", false),
        ] {
            assert_eq!(parse_bool(input, &isspace), want, "input {:?}", String::from_utf8_lossy(input));
        }
    }

    #[test]
    fn atol_suffix_vectors() {
        assert_eq!(atol_apply_suffix(1, Some(b'k')), 1024);
        assert_eq!(atol_apply_suffix(1, Some(b'M')), 1024 * 1024);
        assert_eq!(atol_apply_suffix(2, Some(b'G')), 2 * 1024 * 1024 * 1024);
        assert_eq!(atol_apply_suffix(5, Some(b'x')), 5);
        assert_eq!(atol_apply_suffix(5, None), 5);
        assert_eq!(atol_apply_suffix(u64::MAX, Some(b'k')), u64::MAX.wrapping_mul(1024));
    }
}
