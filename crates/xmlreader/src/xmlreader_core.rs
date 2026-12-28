#![forbid(unsafe_code)]
//! Pure file-URI prefix logic for ext/xmlreader, extracted on
//! the pure-Rust line. Adapters own the C-string dereference and
//! libxml URI parsing; this kernel only decides the strip
//! offset, preserving upstream strncasecmp semantics exactly
//! (unlike xmlwriter, an empty remainder is not rejected here).

/// Bytes to strip for a file URI: 7 for `file:///`, 16 for
/// `file://localhost/`, 0 otherwise.
pub fn file_uri_strip_offset(source: &[u8]) -> usize {
    if source.len() >= 8 && source[..8].eq_ignore_ascii_case(b"file:///") {
        7
    } else if source.len() >= 17 && source[..17].eq_ignore_ascii_case(b"file://localhost/") {
        16
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(file_uri_strip_offset(b"file:///tmp/x.xml"), 7);
        assert_eq!(file_uri_strip_offset(b"FILE:///"), 7);
        assert_eq!(file_uri_strip_offset(b"file://localhost/tmp/x.xml"), 16);
        assert_eq!(file_uri_strip_offset(b"file://LOCALHOST/"), 16);
        assert_eq!(file_uri_strip_offset(b"file://example.com/x"), 0);
        assert_eq!(file_uri_strip_offset(b"/tmp/x.xml"), 0);
        assert_eq!(file_uri_strip_offset(b""), 0);
    }
}
