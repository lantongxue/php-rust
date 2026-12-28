#![forbid(unsafe_code)]
//! Pure Dom quirks-mode / parse-options validation helpers.

/// lexbor cmode (0 no-quirks, 1 quirks, 2 limited) to php_libxml_quirks_mode;
/// values are identical upstream, unknown modes are unreachable there.
pub fn translate_quirks_mode(quirks_mode: u32) -> Option<u32> {
    match quirks_mode {
        0 => Some(0),
        2 => Some(2),
        1 => Some(1),
        _ => None,
    }
}

/// XML document valid parse options mask (XML_PARSE_* upstream values).
pub const XML_VALID_OPTIONS: i64 = 1        // RECOVER
    | 2        // NOENT
    | 4        // DTDLOAD
    | 8        // DTDATTR
    | 16       // DTDVALID
    | 32       // NOERROR
    | 64       // NOWARNING
    | 256      // NOBLANKS
    | 1024     // XINCLUDE
    | 8192     // NSCLEAN
    | 16384    // NOCDATA
    | 2048     // NONET
    | 128      // PEDANTIC
    | 65536    // COMPACT
    | 524288   // HUGE
    | 4194304; // BIG_LINES

/// HTML document valid parse options mask: HTML_PARSE_NOERROR(32) |
/// HTML_PARSE_COMPACT(65536) | HTML_PARSE_NOIMPLIED(8192), as u32, plus
/// DOM_HTML_NO_DEFAULT_NS (1<<31), widened to i64 upstream.
pub const HTML_VALID_OPTIONS: i64 =
    ((32u32 | 65536 | 8192) | (1u32 << 31)) as i64;

pub fn options_valid(options: i64, valid_mask: i64) -> bool {
    options & !valid_mask == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dom_core_vectors() {
        assert_eq!(translate_quirks_mode(0), Some(0));
        assert_eq!(translate_quirks_mode(1), Some(1));
        assert_eq!(translate_quirks_mode(2), Some(2));
        assert_eq!(translate_quirks_mode(3), None);
        assert!(options_valid(0, XML_VALID_OPTIONS));
        assert!(options_valid(1 | 32 | 4194304, XML_VALID_OPTIONS));
        assert!(!options_valid(512, XML_VALID_OPTIONS)); // SAX1 not allowed
        assert!(!options_valid(-1, XML_VALID_OPTIONS));
        assert!(options_valid(32 | 8192, HTML_VALID_OPTIONS));
        assert!(options_valid(1i64 << 31, HTML_VALID_OPTIONS));
        assert!(!options_valid(1, HTML_VALID_OPTIONS)); // RECOVER not allowed
        assert!(!options_valid(-1, HTML_VALID_OPTIONS));
    }
}
