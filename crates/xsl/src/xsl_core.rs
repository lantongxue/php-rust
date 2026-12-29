#![forbid(unsafe_code)]
//! Pure property-name decision logic for ext/xsl, extracted
//! on the pure-Rust line. The adapter in ext_xsl_php_xsl.rs
//! owns the zend_string dereference; this kernel only decides
//! whether a property name is one of the validated
//! XSLTProcessor properties, preserving the upstream list
//! exactly.

pub fn is_validated_property(name: &[u8]) -> bool {
    name == b"maxTemplateDepth" || name == b"maxTemplateVars"
}

/// XSLTProcessor parameter-key classification. Returns
/// 0 to copy the name as-is (empty namespace), 1 for
/// Clark-notation rejection, 2 for QName rejection, and
/// 3 to build the "{namespace}name" key. The QName scan
/// stops at the first NUL byte, matching upstream strchr
/// on the NUL-terminated name; a leading ':' is allowed.
pub fn parameter_key_kind(namespace_empty: bool, name: &[u8]) -> i32 {
    if namespace_empty {
        return 0;
    }
    if name.first() == Some(&b'{') {
        return 1;
    }
    if name.first() != Some(&b':')
        && name.iter().take_while(|&&c| c != 0).any(|&c| c == b':')
    {
        return 2;
    }
    3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(is_validated_property(b"maxTemplateDepth"));
        assert!(is_validated_property(b"maxTemplateVars"));
        assert!(!is_validated_property(b"maxTemplateDepth\0"));
        assert!(!is_validated_property(b""));
        assert!(!is_validated_property(b"other"));
        assert_eq!(parameter_key_kind(true, b"{ns}name"), 0);
        assert_eq!(parameter_key_kind(true, b"p:name"), 0);
        assert_eq!(parameter_key_kind(false, b"{ns}name"), 1);
        assert_eq!(parameter_key_kind(false, b"p:name"), 2);
        assert_eq!(parameter_key_kind(false, b":name"), 3);
        assert_eq!(parameter_key_kind(false, b"name"), 3);
        assert_eq!(parameter_key_kind(false, b""), 3);
        assert_eq!(parameter_key_kind(false, b"a\0b:c"), 3);
    }
}
