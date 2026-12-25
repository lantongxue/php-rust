#![forbid(unsafe_code)]

//! Safe kernels for zend_print_zval_r_to_buf (print_r) fixed
//! literals and the enum suffix dispatch. The unsafe adapter in
//! zend.rs owns smart_str appends, recursion guards and property
//! hash printing; literals are NUL-terminated for smart_str_appends.

/// IS_ARRAY header literal.
pub fn print_array_header() -> &'static [u8] {
    b"Array\n\0"
}

/// Recursion marker appended for protected array/object.
pub fn print_recursion_marker() -> &'static [u8] {
    b" *RECURSION*\0"
}

/// IS_OBJECT suffix dispatch: plain objects get " Object\n",
/// enums get " Enum" plus an optional ":<backing-type>" (only
/// when enum_backing_type != IS_UNDEF) and a trailing newline
/// appended by the adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintObjectSuffix {
    Object,
    EnumPlain,
    EnumBacked,
}

pub fn print_object_suffix(is_enum: bool, backing_type: u32) -> PrintObjectSuffix {
    if !is_enum {
        PrintObjectSuffix::Object
    } else if crate::zend_type_core::value_is_nonzero(backing_type) {
        // IS_UNDEF == 0
        PrintObjectSuffix::EnumBacked
    } else {
        PrintObjectSuffix::EnumPlain
    }
}

pub fn print_object_suffix_literal(suffix: PrintObjectSuffix) -> &'static [u8] {
    match suffix {
        PrintObjectSuffix::Object => b" Object\n\0",
        PrintObjectSuffix::EnumPlain | PrintObjectSuffix::EnumBacked => b" Enum\0",
    }
}

/// print_hash key dispatch: string keys of objects print the
/// unmangled property name plus a visibility suffix, other
/// string keys print verbatim, numeric keys print as long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintHashKey {
    ObjectProperty,
    StringKey,
    NumericKey,
}

pub fn print_hash_key(string_key_is_null: bool, is_object: bool) -> PrintHashKey {
    if string_key_is_null {
        PrintHashKey::NumericKey
    } else if is_object {
        PrintHashKey::ObjectProperty
    } else {
        PrintHashKey::StringKey
    }
}

/// print_hash visibility suffix dispatch: only when unmangling
/// succeeded with a class name; a leading '*' means protected,
/// anything else private (adapter appends ":<class>" between
/// the colon literal and ":private").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintVisibility {
    None,
    Protected,
    Private,
}

pub fn print_visibility(
    class_name_is_null: bool,
    unmangle_success: bool,
    class_name_first_byte: u8,
) -> PrintVisibility {
    if class_name_is_null || !unmangle_success {
        PrintVisibility::None
    } else if class_name_first_byte == b'*' {
        PrintVisibility::Protected
    } else {
        PrintVisibility::Private
    }
}

pub fn print_visibility_literal(vis: PrintVisibility) -> &'static [u8] {
    match vis {
        PrintVisibility::None => b"\0",
        PrintVisibility::Protected => b":protected\0",
        PrintVisibility::Private => b":private\0",
    }
}

/// print_hash fixed literals (NUL-terminated).
pub fn print_hash_open() -> &'static [u8] {
    b"(\n\0"
}

pub fn print_hash_close() -> &'static [u8] {
    b")\n\0"
}

pub fn print_hash_arrow() -> &'static [u8] {
    b"] => \0"
}

pub fn print_hash_newline() -> &'static [u8] {
    b"\n\0"
}

pub fn print_hash_colon() -> &'static [u8] {
    b":\0"
}

/// print_flat_hash separator decision: entries after the first
/// (counter before crate::zend_type_core::value_is_positive(increment)) are preceded by ','.
pub fn print_flat_separator(index_before: i32) -> bool {
    crate::zend_type_core::value_is_positive(index_before)
}

/// zend_print_flat_zval_r_to_buf fixed literals
/// (NUL-terminated). Recursion marker reuses
/// print_recursion_marker.
pub fn print_flat_array_header() -> &'static [u8] {
    b"Array (\0"
}

pub fn print_flat_object_suffix() -> &'static [u8] {
    b" Object (\0"
}

/// zend_print_flat_zval_r_to_buf type dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintFlatKind {
    Array,
    Object,
    Reference,
    String,
    Other,
}

pub fn print_flat_kind(zval_type: i32) -> PrintFlatKind {
    match zval_type {
        7 => PrintFlatKind::Array,     // IS_ARRAY
        8 => PrintFlatKind::Object,    // IS_OBJECT
        10 => PrintFlatKind::Reference, // IS_REFERENCE
        6 => PrintFlatKind::String,    // IS_STRING
        _ => PrintFlatKind::Other,
    }
}

/// zend_print_zval_r_to_buf type dispatch (print_r).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintKind {
    Array,
    Object,
    Long,
    Double,
    Reference,
    String,
    Other,
}

pub fn print_kind(zval_type: i32) -> PrintKind {
    match zval_type {
        7 => PrintKind::Array,      // IS_ARRAY
        8 => PrintKind::Object,     // IS_OBJECT
        4 => PrintKind::Long,       // IS_LONG
        5 => PrintKind::Double,     // IS_DOUBLE
        10 => PrintKind::Reference, // IS_REFERENCE
        6 => PrintKind::String,     // IS_STRING
        _ => PrintKind::Other,
    }
}

/// zend_make_printable_zval decision: strings need no copy,
/// everything else converts into the copy zval; the copy type
/// is interned-string when the produced string is interned.
pub fn printable_needs_copy(zval_type: i32) -> bool {
    zval_type != 6 // IS_STRING
}

pub fn printable_copy_interned(string_is_interned: bool) -> bool {
    string_is_interned
}

#[cfg(test)]
mod tests {
    use super::{
        print_array_header, print_flat_array_header, print_kind, printable_copy_interned,
        printable_needs_copy, PrintKind, print_flat_kind,
        print_flat_object_suffix, print_flat_separator, PrintFlatKind, print_hash_arrow, print_hash_close, print_hash_colon,
        print_hash_key, print_hash_newline, print_hash_open, print_visibility,
        print_visibility_literal, PrintHashKey, PrintVisibility, print_object_suffix, print_object_suffix_literal,
        print_recursion_marker, PrintObjectSuffix,
    };

    #[test]
    fn print_r_vectors() {
        assert_eq!(print_array_header(), b"Array\n\0");
        assert_eq!(print_recursion_marker(), b" *RECURSION*\0");
        assert_eq!(print_object_suffix(false, 0), PrintObjectSuffix::Object);
        assert_eq!(print_object_suffix(false, 6), PrintObjectSuffix::Object);
        assert_eq!(print_object_suffix(true, 0), PrintObjectSuffix::EnumPlain);
        assert_eq!(print_object_suffix(true, 6), PrintObjectSuffix::EnumBacked);
        assert_eq!(print_object_suffix(true, 4), PrintObjectSuffix::EnumBacked);
        assert_eq!(
            print_object_suffix_literal(PrintObjectSuffix::Object),
            b" Object\n\0"
        );
        assert_eq!(
            print_object_suffix_literal(PrintObjectSuffix::EnumPlain),
            b" Enum\0"
        );
        assert_eq!(
            print_object_suffix_literal(PrintObjectSuffix::EnumBacked),
            b" Enum\0"
        );
    }

    #[test]
    fn print_hash_vectors() {
        assert_eq!(print_hash_key(true, false), PrintHashKey::NumericKey);
        assert_eq!(print_hash_key(true, true), PrintHashKey::NumericKey);
        assert_eq!(print_hash_key(false, true), PrintHashKey::ObjectProperty);
        assert_eq!(print_hash_key(false, false), PrintHashKey::StringKey);
        assert_eq!(print_visibility(true, true, b'*'), PrintVisibility::None);
        assert_eq!(print_visibility(false, false, b'*'), PrintVisibility::None);
        assert_eq!(print_visibility(false, true, b'*'), PrintVisibility::Protected);
        assert_eq!(print_visibility(false, true, b'P'), PrintVisibility::Private);
        assert_eq!(print_visibility_literal(PrintVisibility::Protected), b":protected\0");
        assert_eq!(print_visibility_literal(PrintVisibility::Private), b":private\0");
        assert_eq!(print_visibility_literal(PrintVisibility::None), b"\0");
        assert_eq!(print_hash_open(), b"(\n\0");
        assert_eq!(print_hash_close(), b")\n\0");
        assert_eq!(print_hash_arrow(), b"] => \0");
        assert_eq!(print_hash_newline(), b"\n\0");
        assert_eq!(print_hash_colon(), b":\0");
    }

    #[test]
    fn print_flat_vectors() {
        assert!(!print_flat_separator(0));
        assert!(print_flat_separator(1));
        assert!(print_flat_separator(9));
        assert_eq!(print_flat_array_header(), b"Array (\0");
        assert_eq!(print_flat_object_suffix(), b" Object (\0");
        assert_eq!(print_flat_kind(7), PrintFlatKind::Array);
        assert_eq!(print_flat_kind(8), PrintFlatKind::Object);
        assert_eq!(print_flat_kind(10), PrintFlatKind::Reference);
        assert_eq!(print_flat_kind(6), PrintFlatKind::String);
        assert_eq!(print_flat_kind(4), PrintFlatKind::Other);
        assert_eq!(print_flat_kind(0), PrintFlatKind::Other);
    }

    #[test]
    fn print_kind_vectors() {
        assert_eq!(print_kind(7), PrintKind::Array);
        assert_eq!(print_kind(8), PrintKind::Object);
        assert_eq!(print_kind(4), PrintKind::Long);
        assert_eq!(print_kind(5), PrintKind::Double);
        assert_eq!(print_kind(10), PrintKind::Reference);
        assert_eq!(print_kind(6), PrintKind::String);
        assert_eq!(print_kind(1), PrintKind::Other);
        assert_eq!(print_kind(0), PrintKind::Other);
        assert!(!printable_needs_copy(6));
        assert!(printable_needs_copy(4));
        assert!(printable_needs_copy(7));
        assert!(printable_copy_interned(true));
        assert!(!printable_copy_interned(false));
    }
}
