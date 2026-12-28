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
    }
}
