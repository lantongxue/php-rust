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
    } else if backing_type != 0 {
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

#[cfg(test)]
mod tests {
    use super::{
        print_array_header, print_hash_arrow, print_hash_close, print_hash_colon,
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
}
