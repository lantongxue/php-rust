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
    }
}
