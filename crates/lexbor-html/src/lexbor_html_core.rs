#![forbid(unsafe_code)]
//! Pure lexbor-html encoding prescan predicates.

/// UTF-16 XML declaration sniff: 1 for UTF-16LE
/// ("<\0?\0x\0"), 2 for UTF-16BE ("\0<\0?\0x"), 0 otherwise.
/// Requires at least 6 bytes, as upstream.
pub fn utf16_xml_sniff(data: &[u8]) -> u8 {
    if data.len() < 6 {
        return 0;
    }
    if data[0] == 0x3c && data[1] == 0 && data[2] == 0x3f
        && data[3] == 0 && data[4] == 0x78 && data[5] == 0
    {
        return 1;
    }
    if data[0] == 0 && data[1] == 0x3c && data[2] == 0
        && data[3] == 0x3f && data[4] == 0 && data[5] == 0x78
    {
        return 2;
    }
    0
}

/// ASCII alphabetic predicate used by the encoding prescan
/// tag-name checks (upstream range arithmetic).
pub fn is_ascii_alpha(byte: u8) -> bool {
    byte.is_ascii_alphabetic()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lexbor_html_core_vectors() {
        assert_eq!(utf16_xml_sniff(b"<\0?\0x\0rest"), 1);
        assert_eq!(utf16_xml_sniff(b"\0<\0?\0xrest"), 2);
        assert_eq!(utf16_xml_sniff(b"<?xml "), 0);
        assert_eq!(utf16_xml_sniff(b"<\0?\0x"), 0);
        assert_eq!(utf16_xml_sniff(b""), 0);
        assert_eq!(utf16_xml_sniff(b"<\0?\0y\0"), 0);
        assert!(is_ascii_alpha(b'a'));
        assert!(is_ascii_alpha(b'Z'));
        assert!(!is_ascii_alpha(b'0'));
        assert!(!is_ascii_alpha(0x80));
        assert!(!is_ascii_alpha(b'-'));
    }
}
