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

#[cfg(test)]
mod tests {
    use super::{
        print_array_header, print_object_suffix, print_object_suffix_literal,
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
}
