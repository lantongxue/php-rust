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

/// php_var_dump reference prefix: "&" when the dumped zval came
/// through a reference with refcount > 1, else empty. Returned
/// NUL-terminated for php_printf %s.
pub fn var_dump_ref_prefix(is_ref: bool) -> &'static [u8] {
    if is_ref { b"&\0" } else { b"\0" }
}

/// php_var_dump scalar/unknown printf formats (NUL-terminated).
/// IS_DOUBLE goes through php_printf_unchecked in the adapter,
/// the rest through php_printf; argument passing stays there.
pub fn var_dump_scalar_format(zval_type: i32) -> Option<&'static [u8]> {
    Some(match zval_type {
        2 => b"%sbool(false)\n\0",   // IS_FALSE
        3 => b"%sbool(true)\n\0",    // IS_TRUE
        1 => b"%sNULL\n\0",          // IS_NULL
        4 => b"%sint(%ld)\n\0",      // IS_LONG
        5 => b"%sfloat(%.*H)\n\0",   // IS_DOUBLE
        _ => return None,
    })
}

/// php_var_dump default arm format.
pub fn var_dump_unknown_format() -> &'static [u8] {
    b"%sUNKNOWN:0\n\0"
}

/// php_debug_zval_dump scalar formats/literals (NUL-terminated):
/// bool/null written via php_output_write, long via php_printf,
/// double via php_printf_unchecked in the adapter.
pub fn debug_scalar_format(zval_type: i32) -> Option<&'static [u8]> {
    Some(match zval_type {
        2 => b"bool(false)\n\0",  // IS_FALSE
        3 => b"bool(true)\n\0",   // IS_TRUE
        1 => b"NULL\n\0",         // IS_NULL
        4 => b"int(%ld)\n\0",     // IS_LONG
        5 => b"float(%.*H)\n\0",  // IS_DOUBLE
        _ => return None,
    })
}

/// php_debug_zval_dump array packed marker.
pub fn debug_packed_prefix(packed: bool) -> &'static [u8] {
    if packed { b"packed \0" } else { b"\0" }
}

/// php_debug_zval_dump array header format by type_flags:
/// refcounted vs interned (format strings verbatim upstream).
pub fn debug_array_format(type_flags_nonzero: bool) -> &'static [u8] {
    if type_flags_nonzero {
        b"array(%d) %srefcount(%u){\n\0"
    } else {
        b"array(%d) %sinterned {\n\0"
    }
}

/// php_debug_zval_dump string tail by type_flags: refcount
/// printf format vs interned literal.
pub fn debug_string_tail(type_flags_nonzero: bool) -> &'static [u8] {
    if type_flags_nonzero {
        b"\" refcount(%u)\n\0"
    } else {
        b"\" interned\n\0"
    }
}

/// php_debug_zval_dump default arm literal.
pub fn debug_unknown_literal() -> &'static [u8] {
    b"UNKNOWN:0\n\0"
}

/// php_var_export_ex scalar literals (no NUL; adapter appends
/// with the returned length).
pub fn export_scalar_literal(zval_type: i32) -> Option<&'static [u8]> {
    Some(match zval_type {
        2 => b"false",  // IS_FALSE
        3 => b"true",   // IS_TRUE
        1 => b"NULL",   // IS_NULL
        _ => return None,
    })
}

/// php_var_export_ex IS_LONG dispatch: ZEND_LONG_MIN is emitted
/// as (ZEND_LONG_MIN + 1) followed by "-1" so the exported code
/// parses back; every other long appends directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportLongDecision {
    MinPlusOneThenMinusOne,
    Direct,
}

pub fn export_long_decision(val: i64) -> ExportLongDecision {
    if val == i64::MIN {
        ExportLongDecision::MinPlusOneThenMinusOne
    } else {
        ExportLongDecision::Direct
    }
}

/// php_var_export_ex circular array/object literal.
pub fn export_circular_literal() -> &'static [u8] {
    b"NULL"
}

/// php_var_export_ex indent decision: nested array/object
/// headers and tails are preceded by newline + (level-1)
/// spaces when level > 1; the object tail additionally
/// requires !is_enum (enum export has no closing parens).
pub fn export_indent(level: i32) -> bool {
    level > 1
}

pub fn export_object_tail_indent(level: i32, is_enum: bool) -> bool {
    level > 1 && !is_enum
}

/// php_var_export_ex IS_ARRAY header literal.
pub fn export_array_header() -> &'static [u8] {
    b"array (\n"
}

/// php_var_export_ex IS_OBJECT header dispatch: stdClass gets
/// "(object) array(\n", enums get "\\<name>::<case>", other
/// classes "\\<name>::__set_state(array(\n". The adapter
/// appends backslash + class name for the latter two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportObjectHeader {
    StdClass,
    EnumCase,
    SetState,
}

pub fn export_object_header(is_stdclass: bool, is_enum: bool) -> ExportObjectHeader {
    if is_stdclass {
        ExportObjectHeader::StdClass
    } else if is_enum {
        ExportObjectHeader::EnumCase
    } else {
        ExportObjectHeader::SetState
    }
}

pub fn export_object_header_literal(header: ExportObjectHeader) -> &'static [u8] {
    match header {
        ExportObjectHeader::StdClass => b"(object) array(\n",
        ExportObjectHeader::EnumCase => b"::",
        ExportObjectHeader::SetState => b"::__set_state(array(\n",
    }
}

/// php_var_export_ex IS_OBJECT tail dispatch: stdClass closes
/// with ")", other non-enum classes with "))", enums with
/// nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportObjectTail {
    SingleParen,
    DoubleParen,
    None,
}

pub fn export_object_tail(is_stdclass: bool, is_enum: bool) -> ExportObjectTail {
    if is_stdclass {
        ExportObjectTail::SingleParen
    } else if !is_enum {
        ExportObjectTail::DoubleParen
    } else {
        ExportObjectTail::None
    }
}

pub fn export_object_tail_literal(tail: ExportObjectTail) -> &'static [u8] {
    match tail {
        ExportObjectTail::SingleParen => b")",
        ExportObjectTail::DoubleParen => b"))",
        ExportObjectTail::None => b"",
    }
}

/// php_var_export_ex circular-reference warning text
/// (NUL-terminated for zend_error %s-style format).
pub fn export_circular_warning() -> &'static [u8] {
    b"var_export does not handle circular references\0"
}

/// php_array_element_export / php_object_element_export key
/// dispatch: a NULL key prints the numeric index, a string key
/// prints the (unmangled, for objects) escaped name in quotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKeyKind {
    Index,
    QuotedName,
}

pub fn export_key_kind(key_is_null: bool) -> ExportKeyKind {
    if key_is_null {
        ExportKeyKind::Index
    } else {
        ExportKeyKind::QuotedName
    }
}

/// Element-export arrow literals: numeric keys and object
/// elements use " => ", quoted array keys use "' => "
/// (closing quote folded in).
pub fn export_arrow_literal(kind: ExportKeyKind) -> &'static [u8] {
    match kind {
        ExportKeyKind::Index => b" => ",
        ExportKeyKind::QuotedName => b"' => ",
    }
}

/// Object elements always use the plain arrow (the closing
/// quote is appended separately before it).
pub fn export_object_arrow_literal() -> &'static [u8] {
    b" => "
}


/// php_var_dump_object_prefix: lazy objects print a
/// "lazy proxy "/"lazy ghost " prefix, others nothing. The
/// proxy check is only consulted for lazy objects.
pub fn var_dump_object_prefix(is_lazy: bool, is_proxy: &dyn Fn() -> bool) -> &'static [u8] {
    if !is_lazy {
        b"\0"
    } else if is_proxy() {
        b"lazy proxy \0"
    } else {
        b"lazy ghost \0"
    }
}

/// php_var_dump composite formats and fixed literals
/// (NUL-terminated for php_printf/php_output_write).
pub fn var_dump_array_format() -> &'static [u8] {
    b"%sarray(%d) {\n\0"
}

pub fn var_dump_enum_format() -> &'static [u8] {
    b"%senum(%s::%s)\n\0"
}

pub fn var_dump_object_format() -> &'static [u8] {
    b"%s%sobject(%s)#%d (%d) {\n\0"
}

pub fn var_dump_resource_format() -> &'static [u8] {
    b"%sresource(%ld) of type (%s)\n\0"
}

pub fn var_dump_unknown_resource_type() -> &'static [u8] {
    b"Unknown\0"
}

pub fn var_dump_recursion_literal() -> &'static [u8] {
    b"*RECURSION*\n\0"
}

pub fn var_dump_close_literal() -> &'static [u8] {
    b"}\n\0"
}

/// Closing-brace indent is printed only below the top level.
pub fn var_dump_close_indent(level: i32) -> bool {
    level > 1
}


/// php_array_element_dump / php_object_property_dump key
/// dispatch and fixed formats (NUL-terminated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpKeyKind {
    Numeric,
    String,
}

pub fn dump_key_kind(key_is_null: bool) -> DumpKeyKind {
    if key_is_null { DumpKeyKind::Numeric } else { DumpKeyKind::String }
}

/// Property visibility dispatch: only when unmangling
/// succeeded with a class name; leading '*' is protected,
/// anything else private, otherwise the raw key prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpVisibility {
    Protected,
    Private,
    Plain,
}

pub fn dump_visibility(
    class_name_is_null: bool,
    unmangle_success: bool,
    class_name_first_byte: u8,
) -> DumpVisibility {
    use DumpVisibility::*;
    if class_name_is_null || !unmangle_success {
        Plain
    } else if class_name_first_byte == b'*' {
        Protected
    } else {
        Private
    }
}

/// Uninitialized typed property prints its type instead of
/// recursing (php_zend_type_core::value_is_zero(IS_UNDEF)).
pub fn dump_is_uninitialized(zval_type: i32) -> bool {
    php_zend_type_core::value_is_zero(zval_type)
}

pub fn dump_nesting_format() -> &'static [u8] {
    b"%*cnesting level too deep\0"
}

pub fn dump_index_format() -> &'static [u8] {
    b"%*c[%ld]=>\n\0"
}

pub fn dump_string_key_open_format() -> &'static [u8] {
    b"%*c[\"\0"
}

pub fn dump_string_key_close_literal() -> &'static [u8] {
    b"\"]=>\n\0"
}

pub fn dump_bracket_open_format() -> &'static [u8] {
    b"%*c[\0"
}

pub fn dump_protected_format() -> &'static [u8] {
    b"\"%s\":protected\0"
}

pub fn dump_private_format() -> &'static [u8] {
    b"\"%s\":\"%s\":private\0"
}

pub fn dump_quote_literal() -> &'static [u8] {
    b"\"\0"
}

pub fn dump_arrow_literal() -> &'static [u8] {
    b"]=>\n\0"
}

pub fn dump_uninitialized_format() -> &'static [u8] {
    b"%*cuninitialized(%s)\n\0"
}


/// debug_zval_dump property visibility: unmangled class name
/// absent prints the plain quoted name, a leading '*' is
/// protected, anything else private. Unlike var_dump there
/// is no unmangle-success check on this path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugVisibility {
    Protected,
    Private,
    Plain,
}

pub fn debug_visibility(class_name_is_null: bool, class_name_first_byte: u8) -> DebugVisibility {
    use DebugVisibility::*;
    if class_name_is_null {
        Plain
    } else if class_name_first_byte == b'*' {
        Protected
    } else {
        Private
    }
}

/// Uninitialized typed property prints its type instead of
/// recursing: only with property info and IS_UNDEF (0).
pub fn debug_is_uninitialized(prop_info_nonnull: bool, zval_type: i32) -> bool {
    prop_info_nonnull && php_zend_type_core::value_is_zero(zval_type)
}

/// zval_array_element_dump / zval_object_property_dump
/// formats and fixed literals (NUL-terminated).
pub fn debug_nesting_format() -> &'static [u8] {
    b"%*cnesting level too deep\0"
}

pub fn debug_index_format() -> &'static [u8] {
    b"%*c[%ld]=>\n\0"
}

pub fn debug_string_key_open_format() -> &'static [u8] {
    b"%*c[\"\0"
}

pub fn debug_string_key_close_literal() -> &'static [u8] {
    b"\"]=>\n\0"
}

pub fn debug_bracket_open_format() -> &'static [u8] {
    b"%*c[\0"
}

pub fn debug_protected_format() -> &'static [u8] {
    b"\"%s\":protected\0"
}

pub fn debug_private_format() -> &'static [u8] {
    b"\"%s\":\"%s\":private\0"
}

pub fn debug_plain_format() -> &'static [u8] {
    b"\"%s\"\0"
}

pub fn debug_arrow_literal() -> &'static [u8] {
    b"]=>\n\0"
}

pub fn debug_uninitialized_format() -> &'static [u8] {
    b"%*cuninitialized(%s)\n\0"
}


/// php_debug_zval_dump indent: printed only below top level.
pub fn debug_indent(level: i32) -> bool {
    level > 1
}

/// php_debug_zval_dump composite formats and fixed literals
/// (NUL-terminated for php_printf/php_output_write).
pub fn debug_string_header_format() -> &'static [u8] {
    b"string(%zd) \"\0"
}

pub fn debug_recursion_literal() -> &'static [u8] {
    b"*RECURSION*\n\0"
}

pub fn debug_close_literal() -> &'static [u8] {
    b"}\n\0"
}

pub fn debug_object_format() -> &'static [u8] {
    b"%sobject(%s)#%d (%d) refcount(%u){\n\0"
}

pub fn debug_resource_format() -> &'static [u8] {
    b"resource(%ld) of type (%s) refcount(%u)\n\0"
}

pub fn debug_unknown_resource_type() -> &'static [u8] {
    b"Unknown\0"
}

pub fn debug_reference_format() -> &'static [u8] {
    b"reference refcount(%u) {\n\0"
}

#[cfg(test)]
mod tests {
    use super::{debug_indent, debug_string_header_format, debug_recursion_literal, debug_close_literal, debug_object_format, debug_resource_format, debug_unknown_resource_type, debug_reference_format, debug_visibility, debug_is_uninitialized, debug_nesting_format, debug_index_format, debug_string_key_open_format, debug_string_key_close_literal, debug_bracket_open_format, debug_protected_format, debug_private_format, debug_plain_format, debug_arrow_literal, debug_uninitialized_format, DebugVisibility, dump_key_kind, dump_visibility, dump_is_uninitialized, dump_nesting_format, dump_index_format, dump_string_key_open_format, dump_string_key_close_literal, dump_bracket_open_format, dump_protected_format, dump_private_format, dump_quote_literal, dump_arrow_literal, dump_uninitialized_format, DumpKeyKind, DumpVisibility, var_dump_object_prefix, var_dump_array_format, var_dump_enum_format, var_dump_object_format, var_dump_resource_format, var_dump_unknown_resource_type, var_dump_recursion_literal, var_dump_close_literal, var_dump_close_indent, export_arrow_literal, export_array_header, export_key_kind, export_object_arrow_literal, ExportKeyKind, export_circular_warning, export_indent, export_object_header, export_object_header_literal, export_object_tail, export_object_tail_indent, export_object_tail_literal, ExportObjectHeader, ExportObjectTail, serialize_array_rcn, serialize_default_literal, serialize_double_frame, serialize_len_header, serialize_long, serialize_repeat_decision, serialize_scalar_literal, var_dump_ref_prefix, var_dump_scalar_format, var_dump_unknown_format, debug_array_format, debug_packed_prefix, debug_scalar_format, debug_string_tail, debug_unknown_literal, export_circular_literal, export_long_decision, export_scalar_literal, ExportLongDecision, SerializeRepeatDecision};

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

    #[test]
    fn var_dump_vectors() {
        assert_eq!(var_dump_ref_prefix(true), b"&\0");
        assert_eq!(var_dump_ref_prefix(false), b"\0");
        assert_eq!(var_dump_scalar_format(2), Some(&b"%sbool(false)\n\0"[..]));
        assert_eq!(var_dump_scalar_format(3), Some(&b"%sbool(true)\n\0"[..]));
        assert_eq!(var_dump_scalar_format(1), Some(&b"%sNULL\n\0"[..]));
        assert_eq!(var_dump_scalar_format(4), Some(&b"%sint(%ld)\n\0"[..]));
        assert_eq!(var_dump_scalar_format(5), Some(&b"%sfloat(%.*H)\n\0"[..]));
        assert_eq!(var_dump_scalar_format(6), None);
        assert_eq!(var_dump_scalar_format(0), None);
        assert_eq!(var_dump_unknown_format(), b"%sUNKNOWN:0\n\0");
    }

    #[test]
    fn debug_dump_vectors() {
        assert_eq!(debug_scalar_format(2), Some(&b"bool(false)\n\0"[..]));
        assert_eq!(debug_scalar_format(3), Some(&b"bool(true)\n\0"[..]));
        assert_eq!(debug_scalar_format(1), Some(&b"NULL\n\0"[..]));
        assert_eq!(debug_scalar_format(4), Some(&b"int(%ld)\n\0"[..]));
        assert_eq!(debug_scalar_format(5), Some(&b"float(%.*H)\n\0"[..]));
        assert_eq!(debug_scalar_format(7), None);
        assert_eq!(debug_packed_prefix(true), b"packed \0");
        assert_eq!(debug_packed_prefix(false), b"\0");
        assert_eq!(debug_array_format(true), b"array(%d) %srefcount(%u){\n\0");
        assert_eq!(debug_array_format(false), b"array(%d) %sinterned {\n\0");
        assert_eq!(debug_string_tail(true), b"\" refcount(%u)\n\0");
        assert_eq!(debug_string_tail(false), b"\" interned\n\0");
        assert_eq!(debug_unknown_literal(), b"UNKNOWN:0\n\0");
    }

    #[test]
    fn export_vectors() {
        assert_eq!(export_scalar_literal(2), Some(&b"false"[..]));
        assert_eq!(export_scalar_literal(3), Some(&b"true"[..]));
        assert_eq!(export_scalar_literal(1), Some(&b"NULL"[..]));
        assert_eq!(export_scalar_literal(4), None);
        assert_eq!(export_long_decision(i64::MIN), ExportLongDecision::MinPlusOneThenMinusOne);
        assert_eq!(export_long_decision(i64::MIN + 1), ExportLongDecision::Direct);
        assert_eq!(export_long_decision(0), ExportLongDecision::Direct);
        assert_eq!(export_circular_literal(), b"NULL");
    }

    #[test]
    fn export_header_vectors() {
        assert!(!export_indent(0));
        assert!(!export_indent(1));
        assert!(export_indent(2));
        assert!(export_indent(9));
        assert!(export_object_tail_indent(2, false));
        assert!(!export_object_tail_indent(2, true));
        assert!(!export_object_tail_indent(1, false));
        assert_eq!(export_array_header(), b"array (\n");
        assert_eq!(export_object_header(true, false), ExportObjectHeader::StdClass);
        assert_eq!(export_object_header(true, true), ExportObjectHeader::StdClass);
        assert_eq!(export_object_header(false, true), ExportObjectHeader::EnumCase);
        assert_eq!(export_object_header(false, false), ExportObjectHeader::SetState);
        assert_eq!(export_object_header_literal(ExportObjectHeader::StdClass), b"(object) array(\n");
        assert_eq!(export_object_header_literal(ExportObjectHeader::EnumCase), b"::");
        assert_eq!(export_object_header_literal(ExportObjectHeader::SetState), b"::__set_state(array(\n");
        assert_eq!(export_object_tail(true, false), ExportObjectTail::SingleParen);
        assert_eq!(export_object_tail(true, true), ExportObjectTail::SingleParen);
        assert_eq!(export_object_tail(false, false), ExportObjectTail::DoubleParen);
        assert_eq!(export_object_tail(false, true), ExportObjectTail::None);
        assert_eq!(export_object_tail_literal(ExportObjectTail::SingleParen), b")");
        assert_eq!(export_object_tail_literal(ExportObjectTail::DoubleParen), b"))");
        assert_eq!(export_object_tail_literal(ExportObjectTail::None), b"");
        assert_eq!(export_circular_warning(), b"var_export does not handle circular references\0");
    }

    #[test]
    fn export_element_vectors() {
        assert_eq!(export_key_kind(true), ExportKeyKind::Index);
        assert_eq!(export_key_kind(false), ExportKeyKind::QuotedName);
        assert_eq!(export_arrow_literal(ExportKeyKind::Index), b" => ");
        assert_eq!(export_arrow_literal(ExportKeyKind::QuotedName), b"' => ");
        assert_eq!(export_object_arrow_literal(), b" => ");
    }

    #[test]
    fn var_dump_object_vectors() {
        assert_eq!(var_dump_object_prefix(false, &|| panic!("consulted")), b"\0");
        assert_eq!(var_dump_object_prefix(true, &|| true), b"lazy proxy \0");
        assert_eq!(var_dump_object_prefix(true, &|| false), b"lazy ghost \0");
        assert_eq!(var_dump_array_format(), b"%sarray(%d) {\n\0");
        assert_eq!(var_dump_enum_format(), b"%senum(%s::%s)\n\0");
        assert_eq!(var_dump_object_format(), b"%s%sobject(%s)#%d (%d) {\n\0");
        assert_eq!(var_dump_resource_format(), b"%sresource(%ld) of type (%s)\n\0");
        assert_eq!(var_dump_unknown_resource_type(), b"Unknown\0");
        assert_eq!(var_dump_recursion_literal(), b"*RECURSION*\n\0");
        assert_eq!(var_dump_close_literal(), b"}\n\0");
        assert!(!var_dump_close_indent(1));
        assert!(var_dump_close_indent(2));
    }

    #[test]
    fn dump_element_vectors() {
        assert_eq!(dump_key_kind(true), DumpKeyKind::Numeric);
        assert_eq!(dump_key_kind(false), DumpKeyKind::String);
        assert_eq!(dump_visibility(true, true, b'*'), DumpVisibility::Plain);
        assert_eq!(dump_visibility(false, false, b'*'), DumpVisibility::Plain);
        assert_eq!(dump_visibility(false, true, b'*'), DumpVisibility::Protected);
        assert_eq!(dump_visibility(false, true, b'P'), DumpVisibility::Private);
        assert!(dump_is_uninitialized(0));
        assert!(!dump_is_uninitialized(1));
        assert_eq!(dump_nesting_format(), b"%*cnesting level too deep\0");
        assert_eq!(dump_index_format(), b"%*c[%ld]=>\n\0");
        assert_eq!(dump_string_key_open_format(), b"%*c[\"\0");
        assert_eq!(dump_string_key_close_literal(), b"\"]=>\n\0");
        assert_eq!(dump_bracket_open_format(), b"%*c[\0");
        assert_eq!(dump_protected_format(), b"\"%s\":protected\0");
        assert_eq!(dump_private_format(), b"\"%s\":\"%s\":private\0");
        assert_eq!(dump_quote_literal(), b"\"\0");
        assert_eq!(dump_arrow_literal(), b"]=>\n\0");
        assert_eq!(dump_uninitialized_format(), b"%*cuninitialized(%s)\n\0");
    }

    #[test]
    fn debug_element_vectors() {
        assert_eq!(debug_visibility(true, b'*'), DebugVisibility::Plain);
        assert_eq!(debug_visibility(false, b'*'), DebugVisibility::Protected);
        assert_eq!(debug_visibility(false, b'P'), DebugVisibility::Private);
        assert!(debug_is_uninitialized(true, 0));
        assert!(!debug_is_uninitialized(false, 0));
        assert!(!debug_is_uninitialized(true, 1));
        assert_eq!(debug_nesting_format(), b"%*cnesting level too deep\0");
        assert_eq!(debug_index_format(), b"%*c[%ld]=>\n\0");
        assert_eq!(debug_string_key_open_format(), b"%*c[\"\0");
        assert_eq!(debug_string_key_close_literal(), b"\"]=>\n\0");
        assert_eq!(debug_bracket_open_format(), b"%*c[\0");
        assert_eq!(debug_protected_format(), b"\"%s\":protected\0");
        assert_eq!(debug_private_format(), b"\"%s\":\"%s\":private\0");
        assert_eq!(debug_plain_format(), b"\"%s\"\0");
        assert_eq!(debug_arrow_literal(), b"]=>\n\0");
        assert_eq!(debug_uninitialized_format(), b"%*cuninitialized(%s)\n\0");
    }

    #[test]
    fn debug_composite_vectors() {
        assert!(!debug_indent(1));
        assert!(debug_indent(2));
        assert_eq!(debug_string_header_format(), b"string(%zd) \"\0");
        assert_eq!(debug_recursion_literal(), b"*RECURSION*\n\0");
        assert_eq!(debug_close_literal(), b"}\n\0");
        assert_eq!(debug_object_format(), b"%sobject(%s)#%d (%d) refcount(%u){\n\0");
        assert_eq!(debug_resource_format(), b"resource(%ld) of type (%s) refcount(%u)\n\0");
        assert_eq!(debug_unknown_resource_type(), b"Unknown\0");
        assert_eq!(debug_reference_format(), b"reference refcount(%u) {\n\0");
    }
}
