#![forbid(unsafe_code)]
//! Pure UTF-7 filter byte classification for ext/mbstring,
//! extracted on the pure-Rust line. The adapter owns the
//! mbfl conversion buffers/state; this kernel is the exact
//! upstream `mbfilter_utf7.c` predicates (the UTF7-IMAP
//! variant differs and stays in its own TU).

/// Sentinel return codes of `decode_base64`, upstream values.
pub const DASH: u8 = 0xfc;
pub const DIRECT: u8 = 0xfd;
pub const ASCII: u8 = 0xfe;
pub const ILLEGAL: u8 = 0xff;

/// A decoded value at or above DASH ends a base64 run.
pub fn is_base64_end(c: u8) -> bool {
    c >= DASH
}

/// RFC 2152 optional direct characters.
pub fn is_optional_direct(c: u8) -> bool {
    matches!(
        c,
        b'!' | b'"'
            | b'#'
            | b'$'
            | b'%'
            | b'&'
            | b'*'
            | b';'
            | b'<'
            | b'='
            | b'>'
            | b'@'
            | b'['
            | b']'
            | b'^'
            | b'_'
            | b'`'
            | b'{'
            | b'|'
            | b'}'
    )
}

/// Characters that may terminate a base64 run directly.
pub fn can_end_base64(c: u32) -> bool {
    matches!(
        c,
        0x20 | 0x09 | 0x0d | 0x0a | 0x27 | 0x28 | 0x29 | 0x2c | 0x2e | 0x3a | 0x3f
    )
}

/// Classify one input byte: 0..=63 base64 value, or the
/// DASH/DIRECT/ASCII/ILLEGAL sentinels, upstream order.
pub fn decode_base64(c: u8) -> u8 {
    match c {
        b'A'..=b'Z' => c - 65,
        b'a'..=b'z' => c - 71,
        b'0'..=b'9' => c + 4,
        b'+' => 62,
        b'/' => 63,
        b'-' => DASH,
        _ if can_end_base64(c as u32) || is_optional_direct(c) || c == 0 => DIRECT,
        _ if c <= 0x7f => ASCII,
        _ => ILLEGAL,
    }
}

/// RFC 2152 direct characters plus terminators: emitted
/// without entering base64 mode.
pub fn should_direct_encode(c: u32) -> bool {
    (0x41..=0x5a).contains(&c)
        || (0x61..=0x7a).contains(&c)
        || (0x30..=0x39).contains(&c)
        || c == 0
        || c == b'/' as u32
        || c == b'-' as u32
        || can_end_base64(c)
}

pub fn can_encode_directly(c: u8) -> bool {
    should_direct_encode(c as u32) || is_optional_direct(c) || c == 0
}

/// UTF-16 code unit validity given surrogate state: a low
/// surrogate is required iff one is pending; a pending
/// surrogate makes any non-low unit invalid, and without
/// one a low surrogate alone is invalid (upstream quirk:
/// high surrogates pass here and are handled by caller).
pub fn is_utf16_cp_valid(cp: u16, is_surrogate: bool) -> bool {
    let low = (0xdc00..=0xdfff).contains(&cp);
    if is_surrogate {
        low
    } else {
        !low
    }
}

pub fn has_surrogate(cp: u16, is_surrogate: bool) -> bool {
    !is_surrogate && (0xd800..=0xdbff).contains(&cp)
}

/// Trim one comma-separated detect-order segment exactly as
/// upstream php_mb_parse_encoding_list: leading spaces/tabs
/// skipped, then the end pointer starts at the last byte and
/// moves left over spaces/tabs but never past the (trimmed)
/// start, so an all-whitespace or empty segment yields
/// length 0 and a single non-space byte is never trimmed
/// from the right. Returns (start offset, length).
pub fn trim_detect_segment(seg: &[u8]) -> (usize, usize) {
    let mut start = 0usize;
    while start < seg.len() && (seg[start] == b' ' || seg[start] == b'\t') {
        start += 1;
    }
    let mut end = seg.len() as isize - 1;
    while end > start as isize && (seg[end as usize] == b' ' || seg[end as usize] == b'\t') {
        end -= 1;
    }
    let len = (end - start as isize + 1).max(0) as usize;
    (start, len)
}

/// The special detect-order entry "auto" (ASCII
/// case-insensitive, exact length).
pub fn is_auto_name(name: &[u8]) -> bool {
    name.eq_ignore_ascii_case(b"auto")
}


/// mb_str_split length classification: 0 ok, 1 must be
/// greater than 0, 2 too large (above UINT_MAX/4).
pub fn split_len_error(split_len: i64) -> i32 {
    if split_len <= 0 {
        1
    } else if split_len > 1_073_741_823 {
        2
    } else {
        0
    }
}

/// mb_substr start/length must not be ZEND_LONG_MIN (its
/// negation would overflow upstream).
pub fn substr_arg_valid(value: i64) -> bool {
    value != i64::MIN
}

/// mb_strimwidth adjusted start out of range: still
/// negative after wrapping add, or beyond the string length.
pub fn strimwidth_from_out_of_range(from: i64, str_len: u64) -> bool {
    from < 0 || from as u64 > str_len
}

/// mb_convert_kana flag conflict classification in upstream
/// order: 0 none, 1 H+K, 2 h+C, 3 h+c, 4 k+C, 5 k+c. The
/// h branch shadows the k branch (else-if upstream).
pub fn kana_conflict(opt: u32) -> i32 {
    let has = |bit: u32| opt & bit != 0;
    if has(0x20) && has(0x10) {
        1
    } else if has(0x2000) {
        if has(0x80) {
            2
        } else if has(0x8000) {
            3
        } else {
            0
        }
    } else if has(0x1000) {
        if has(0x80) {
            4
        } else if has(0x8000) {
            5
        } else {
            0
        }
    } else {
        0
    }
}

/// mb_str_pad pad type range STR_PAD_LEFT..=STR_PAD_BOTH.
pub fn pad_type_valid(value: i64) -> bool {
    (0..=2).contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(decode_base64(b'A'), 0);
        assert_eq!(decode_base64(b'Z'), 25);
        assert_eq!(decode_base64(b'a'), 26);
        assert_eq!(decode_base64(b'z'), 51);
        assert_eq!(decode_base64(b'0'), 52);
        assert_eq!(decode_base64(b'9'), 61);
        assert_eq!(decode_base64(b'+'), 62);
        assert_eq!(decode_base64(b'/'), 63);
        assert_eq!(decode_base64(b'-'), DASH);
        assert_eq!(decode_base64(b' '), DIRECT);
        assert_eq!(decode_base64(b'!'), DIRECT);
        assert_eq!(decode_base64(0), DIRECT);
        assert_eq!(decode_base64(b'\\'), ASCII);
        assert_eq!(decode_base64(0x80), ILLEGAL);
        assert!(is_base64_end(DASH) && !is_base64_end(63));
        assert!(should_direct_encode(b'A' as u32));
        assert!(should_direct_encode(b'/' as u32));
        assert!(!should_direct_encode(b'+' as u32));
        assert!(can_encode_directly(b'!'));
        assert!(!can_encode_directly(0x80));
        assert!(is_utf16_cp_valid(0xdc00, true));
        assert!(!is_utf16_cp_valid(0x0041, true));
        assert!(is_utf16_cp_valid(0xd800, false));
        assert!(!is_utf16_cp_valid(0xdc00, false));
        assert!(has_surrogate(0xd800, false));
        assert!(!has_surrogate(0xd800, true));
        assert!(!has_surrogate(0xdc00, false));

        assert_eq!(split_len_error(0), 1);
        assert_eq!(split_len_error(-5), 1);
        assert_eq!(split_len_error(1), 0);
        assert_eq!(split_len_error(1_073_741_823), 0);
        assert_eq!(split_len_error(1_073_741_824), 2);
        assert!(!substr_arg_valid(i64::MIN));
        assert!(substr_arg_valid(i64::MIN + 1));
        assert!(strimwidth_from_out_of_range(-1, 5));
        assert!(strimwidth_from_out_of_range(6, 5));
        assert!(!strimwidth_from_out_of_range(5, 5));
        assert_eq!(kana_conflict(0x20 | 0x10), 1);
        assert_eq!(kana_conflict(0x2000 | 0x80), 2);
        assert_eq!(kana_conflict(0x2000 | 0x8000), 3);
        assert_eq!(kana_conflict(0x1000 | 0x80), 4);
        assert_eq!(kana_conflict(0x1000 | 0x8000), 5);
        assert_eq!(kana_conflict(0x2000 | 0x1000 | 0x80), 2);
        assert_eq!(kana_conflict(0x10), 0);
        assert!(pad_type_valid(0));
        assert!(pad_type_valid(2));
        assert!(!pad_type_valid(3));
        assert!(!pad_type_valid(-1));

    }
}
