#![forbid(unsafe_code)]
//! Pure charset/encoding-name decision logic for ext/iconv,
//! extracted on the pure-Rust line. Adapters own zend_string /
//! C-string dereference; this kernel only decides, preserving
//! upstream case-insensitive comparisons exactly.

/// iconv encoding selector name, case-insensitive:
/// 0 = all, 1 = input_encoding, 2 = output_encoding,
/// 3 = internal_encoding, 4 = unknown.
pub fn encoding_kind(name: &[u8]) -> u8 {
    if name.eq_ignore_ascii_case(b"all") {
        0
    } else if name.eq_ignore_ascii_case(b"input_encoding") {
        1
    } else if name.eq_ignore_ascii_case(b"output_encoding") {
        2
    } else if name.eq_ignore_ascii_case(b"internal_encoding") {
        3
    } else {
        4
    }
}

/// Upstream _php_check_ignore: charset ends with //IGNORE
/// (needs at least one char before it) or //IGNORE//TRANSLIT.
pub fn check_ignore(charset: &[u8]) -> bool {
    (charset.len() >= 9 && &charset[charset.len() - 8..] == b"//IGNORE")
        || (charset.len() >= 19 && &charset[charset.len() - 18..] == b"//IGNORE//TRANSLIT")
}

/// Encoding-name length limit ICONV_CSNMAXLEN (64): names
/// of 64 bytes or more are rejected upstream, so the
/// longest accepted name is 63 bytes.
pub fn charset_name_len_valid(len: usize) -> bool {
    len < 64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(encoding_kind(b"all"), 0);
        assert_eq!(encoding_kind(b"ALL"), 0);
        assert_eq!(encoding_kind(b"Input_Encoding"), 1);
        assert_eq!(encoding_kind(b"output_encoding"), 2);
        assert_eq!(encoding_kind(b"INTERNAL_ENCODING"), 3);
        assert_eq!(encoding_kind(b"internal"), 4);
        assert_eq!(encoding_kind(b""), 4);
        assert!(check_ignore(b"UTF-8//IGNORE"));
        assert!(check_ignore(b"UTF-8//IGNORE//TRANSLIT"));
        assert!(!check_ignore(b"//IGNORE"));
        assert!(!check_ignore(b"UTF-8//TRANSLIT"));
        assert!(!check_ignore(b"UTF-8"));
        assert!(charset_name_len_valid(0));
        assert!(charset_name_len_valid(63));
        assert!(!charset_name_len_valid(64));
        assert!(!charset_name_len_valid(65));
    }
}
