#![forbid(unsafe_code)]
//! Pure encoding decision logic for ext/zlib, extracted on the
//! pure-Rust line. Adapters own header emission and zval writes;
//! this kernel only maps the encoding constant to its name/header,
//! preserving upstream semantics exactly.

/// PHP_ZLIB_ENCODING_GZIP (windowBits 31).
pub const ENCODING_GZIP: i32 = 31;
/// PHP_ZLIB_ENCODING_DEFLATE (windowBits 15).
pub const ENCODING_DEFLATE: i32 = 15;

/// zlib_get_coding_type() name for an encoding, None for others
/// (upstream returns false).
pub fn coding_name(encoding: i32) -> Option<&'static [u8]> {
    match encoding {
        ENCODING_GZIP => Some(b"gzip"),
        ENCODING_DEFLATE => Some(b"deflate"),
        _ => None,
    }
}

/// Content-Encoding header line for ob_gzhandler, None when
/// upstream emits no such header.
pub fn content_encoding_header(encoding: i32) -> Option<&'static [u8]> {
    match encoding {
        ENCODING_GZIP => Some(b"Content-Encoding: gzip"),
        ENCODING_DEFLATE => Some(b"Content-Encoding: deflate"),
        _ => None,
    }
}

/// deflate_init/inflate_init option validation, upstream
/// ranges verbatim: level -1..=9, memory 1..=9, window
/// 8..=15, strategy ZLIB_* 0..=4, encoding raw/gzip/
/// deflate -15/31/15, flush ZLIB_*_FLUSH/BLOCK/FINISH 0..=5.
pub fn deflate_level_valid(level: i64) -> bool {
    (-1..=9).contains(&level)
}

pub fn deflate_memory_valid(memory: i64) -> bool {
    (1..=9).contains(&memory)
}

pub fn deflate_window_valid(window: i64) -> bool {
    (8..=15).contains(&window)
}

pub fn deflate_strategy_valid(strategy: i64) -> bool {
    (0..=4).contains(&strategy)
}

pub fn encoding_valid(encoding: i64) -> bool {
    matches!(encoding, -15 | 31 | 15)
}

pub fn flush_type_valid(flush_type: i64) -> bool {
    (0..=5).contains(&flush_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(coding_name(31), Some(&b"gzip"[..]));
        assert_eq!(coding_name(15), Some(&b"deflate"[..]));
        assert_eq!(coding_name(0), None);
        assert_eq!(coding_name(-15), None);
        assert_eq!(coding_name(47), None);
        assert_eq!(
            content_encoding_header(31),
            Some(&b"Content-Encoding: gzip"[..])
        );
        assert_eq!(
            content_encoding_header(15),
            Some(&b"Content-Encoding: deflate"[..])
        );
        assert_eq!(content_encoding_header(0), None);
        assert!(deflate_level_valid(-1) && deflate_level_valid(9));
        assert!(!deflate_level_valid(-2) && !deflate_level_valid(10));
        assert!(deflate_memory_valid(1) && deflate_memory_valid(9));
        assert!(!deflate_memory_valid(0) && !deflate_memory_valid(10));
        assert!(deflate_window_valid(8) && deflate_window_valid(15));
        assert!(!deflate_window_valid(7) && !deflate_window_valid(16));
        assert!(deflate_strategy_valid(0) && deflate_strategy_valid(4));
        assert!(!deflate_strategy_valid(-1) && !deflate_strategy_valid(5));
        assert!(encoding_valid(-15) && encoding_valid(31) && encoding_valid(15));
        assert!(!encoding_valid(0) && !encoding_valid(47));
        assert!(flush_type_valid(0) && flush_type_valid(5));
        assert!(!flush_type_valid(-1) && !flush_type_valid(6));
    }
}
