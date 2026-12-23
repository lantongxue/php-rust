#![forbid(unsafe_code)]

//! Safe kernels for ext/standard var.c serialize formatting.
//! The unsafe adapter in ext_standard_var.rs owns smart_str
//! extension (with the original wrapping size arithmetic),
//! class-name lookup/release and the payload copies; the
//! fixed-shape headers are formatted here.

/// php_var_serialize_long: `i:<digits>;` into a stack buffer,
/// returns (buffer, length).
pub fn serialize_long(val: i64) -> ([u8; 24], usize) {
    let (digits, start) = php_zend_numeric_core::print_long_to_buf(val);
    let mut out = [0u8; 24];
    out[0] = b'i';
    out[1] = b':';
    let dlen = 20 - start;
    out[2..2 + dlen].copy_from_slice(&digits[start..20]);
    out[2 + dlen] = b';';
    (out, 3 + dlen)
}

/// php_var_serialize_string / php_var_serialize_class_name
/// header: `<tag>:<len>:"` where tag is b's' or b'O'. The
/// length is rendered as a signed long exactly like upstream
/// (len cast to zend_long). Returns (buffer, length); the
/// adapter appends payload plus the two-byte trailer
/// (`";` for strings, `":` for class names).
pub fn serialize_len_header(tag: u8, len: i64) -> ([u8; 24], usize) {
    let (digits, start) = php_zend_numeric_core::print_long_to_buf(len);
    let mut out = [0u8; 24];
    out[0] = tag;
    out[1] = b':';
    let dlen = 20 - start;
    out[2..2 + dlen].copy_from_slice(&digits[start..20]);
    out[2 + dlen] = b':';
    out[3 + dlen] = b'"';
    (out, 4 + dlen)
}

/// php_var_serialize_intern already-seen dispatch: var_already
/// -1 serializes as N; (recursion guard), a repeated reference
/// as R:<n>;, a repeated object as r:<n>;; anything else falls
/// through to the normal type dispatch. Only called when
/// var_already != 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializeRepeatDecision {
    Null,       // var_already == -1: "N;"
    Reference,  // IS_REFERENCE: "R:"
    ObjectRef,  // IS_OBJECT: "r:"
    Fallthrough,
}

pub fn serialize_repeat_decision(
    var_already: i64,
    zval_type: &dyn Fn() -> i32,
) -> SerializeRepeatDecision {
    use SerializeRepeatDecision::*;
    if var_already == -1 {
        Null
    } else if zval_type() == 10 {
        Reference // IS_REFERENCE
    } else if zval_type() == 8 {
        ObjectRef // IS_OBJECT
    } else {
        Fallthrough
    }
}

/// php_var_serialize_intern fixed scalar literals:
/// IS_FALSE -> "b:0;", IS_TRUE -> "b:1;", IS_NULL -> "N;".
pub fn serialize_scalar_literal(zval_type: i32) -> Option<&'static [u8]> {
    Some(match zval_type {
        2 => b"b:0;", // IS_FALSE
        3 => b"b:1;", // IS_TRUE
        1 => b"N;",   // IS_NULL
        _ => return None,
    })
}

/// php_var_serialize_intern IS_DOUBLE framing: the adapter runs
/// zend_gcvt into its stack buffer and extends smart_str by
/// payload_len + 3 (wrapping arithmetic kept there); this writes
/// "d:<payload>;" into the extended region.
pub fn serialize_double_frame(out: &mut [u8], payload: &[u8]) {
    out[0] = b'd';
    out[1] = b':';
    out[2..2 + payload.len()].copy_from_slice(payload);
    out[2 + payload.len()] = b';';
}

/// php_var_serialize_intern IS_ARRAY nested-data rcn flag:
/// !is_root && (in_rcn_array || refcount > 1). The refcount read
/// stays behind the closure so short-circuit order is upstream's.
pub fn serialize_array_rcn(
    is_root: bool,
    in_rcn_array: bool,
    refcount_gt_one: &dyn Fn() -> bool,
) -> bool {
    !is_root && (in_rcn_array || refcount_gt_one())
}

/// php_var_serialize_intern default arm literal.
pub fn serialize_default_literal() -> &'static [u8] {
    b"i:0;"
}

#[cfg(test)]
mod tests {
    use super::{serialize_array_rcn, serialize_default_literal, serialize_double_frame, serialize_len_header, serialize_long, serialize_repeat_decision, serialize_scalar_literal, SerializeRepeatDecision};

    #[test]
    fn serialize_vectors() {
        let (b, l) = serialize_long(0);
        assert_eq!(&b[..l], b"i:0;");
        let (b, l) = serialize_long(-42);
        assert_eq!(&b[..l], b"i:-42;");
        let (b, l) = serialize_long(i64::MAX);
        assert_eq!(&b[..l], b"i:9223372036854775807;");
        let (b, l) = serialize_long(i64::MIN);
        assert_eq!(&b[..l], b"i:-9223372036854775808;");
        let (b, l) = serialize_len_header(b's', 5);
        assert_eq!(&b[..l], b"s:5:\"");
        let (b, l) = serialize_len_header(b'O', 8);
        assert_eq!(&b[..l], b"O:8:\"");
        let (b, l) = serialize_len_header(b's', 0);
        assert_eq!(&b[..l], b"s:0:\"");
        let (b, l) = serialize_len_header(b's', 123456);
        assert_eq!(&b[..l], b"s:123456:\"");
    }

    #[test]
    fn serialize_dispatch_vectors() {
        use SerializeRepeatDecision::*;
        assert_eq!(serialize_repeat_decision(-1, &|| panic!("consulted")), Null);
        assert_eq!(serialize_repeat_decision(-1, &|| 8), Null);
        assert_eq!(serialize_repeat_decision(3, &|| 10), Reference);
        assert_eq!(serialize_repeat_decision(3, &|| 8), ObjectRef);
        assert_eq!(serialize_repeat_decision(3, &|| 7), Fallthrough);
        assert_eq!(serialize_scalar_literal(2), Some(&b"b:0;"[..]));
        assert_eq!(serialize_scalar_literal(3), Some(&b"b:1;"[..]));
        assert_eq!(serialize_scalar_literal(1), Some(&b"N;"[..]));
        assert_eq!(serialize_scalar_literal(4), None);
        assert_eq!(serialize_scalar_literal(0), None);
    }

    #[test]
    fn serialize_double_array_vectors() {
        let mut out = [0u8; 16];
        serialize_double_frame(&mut out, b"1.5");
        assert_eq!(&out[..6], b"d:1.5;");
        serialize_double_frame(&mut out, b"INF");
        assert_eq!(&out[..6], b"d:INF;");
        serialize_double_frame(&mut out, b"-0");
        assert_eq!(&out[..5], b"d:-0;");
        assert!(!serialize_array_rcn(true, true, &|| panic!("consulted")));
        assert!(serialize_array_rcn(false, true, &|| panic!("consulted")));
        assert!(serialize_array_rcn(false, false, &|| true));
        assert!(!serialize_array_rcn(false, false, &|| false));
        assert_eq!(serialize_default_literal(), b"i:0;");
    }
}
