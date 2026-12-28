#![forbid(unsafe_code)]
//! Pure file-URI prefix logic for ext/xmlwriter, extracted on
//! the pure-Rust line. Adapters own the C-string dereference and
//! libxml URI parsing; this kernel only classifies the prefix,
//! preserving upstream strncasecmp semantics exactly.

/// Classify a source path: 0 = not a file URI, 1 = `file:///`
/// (strip 7 bytes), 2 = `file://localhost/` (strip 16 bytes),
/// -1 = file URI with nothing after the prefix (invalid).
pub fn file_uri_kind(source: &[u8]) -> i32 {
    if source.len() >= 8 && source[..8].eq_ignore_ascii_case(b"file:///") {
        if source.len() == 8 {
            -1
        } else {
            1
        }
    } else if source.len() >= 17 && source[..17].eq_ignore_ascii_case(b"file://localhost/") {
        if source.len() == 17 {
            -1
        } else {
            2
        }
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(file_uri_kind(b"file:///tmp/x.xml"), 1);
        assert_eq!(file_uri_kind(b"FILE:///tmp/x.xml"), 1);
        assert_eq!(file_uri_kind(b"file:///"), -1);
        assert_eq!(file_uri_kind(b"file://localhost/tmp/x.xml"), 2);
        assert_eq!(file_uri_kind(b"file://LOCALHOST/"), -1);
        assert_eq!(file_uri_kind(b"file://example.com/x"), 0);
        assert_eq!(file_uri_kind(b"/tmp/x.xml"), 0);
        assert_eq!(file_uri_kind(b"file:/"), 0);
        assert_eq!(file_uri_kind(b""), 0);
    }
}
