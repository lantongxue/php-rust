#![forbid(unsafe_code)]
//! Pure FFI type-kind predicates (zend_ffi_type kind values:
//! void=0, float=1, double=2, long double=3, uint8=4, int8=5,
//! uint16=6, int16=7, uint32=8, int32=9, uint64=10, int64=11,
//! enum=12, bool=13, char=14, pointer=15, func=16, array=17).

/// Scalar kind display name, or None for compound kinds.
pub fn scalar_kind_name(kind: u32) -> Option<&'static [u8]> {
    Some(match kind {
        0 => b"void\0",
        1 => b"float\0",
        2 => b"double\0",
        3 => b"long double\0",
        4 => b"uint8_t\0",
        5 => b"int8_t\0",
        6 => b"uint16_t\0",
        7 => b"int16_t\0",
        8 => b"uint32_t\0",
        9 => b"int32_t\0",
        10 => b"uint64_t\0",
        11 => b"int64_t\0",
        13 => b"bool\0",
        14 => b"char\0",
        _ => return None,
    })
}

/// Function-pointer header compatibility: same ABI, same variadic
/// attribute bits, same argument count.
pub fn func_ptr_header_compatible(
    dst_abi: u32,
    src_abi: u32,
    dst_attr: u32,
    src_attr: u32,
    variadic_mask: u32,
    dst_argc: u32,
    src_argc: u32,
) -> bool {
    dst_abi == src_abi
        && dst_attr & variadic_mask == src_attr & variadic_mask
        && dst_argc == src_argc
}

/// Array length compatibility: equal lengths, or the destination
/// is an unsized (zero-length) array.
pub fn array_length_compatible(dst_len: i64, src_len: i64) -> bool {
    dst_len == src_len || dst_len == 0
}

/// Same-kind scalar shortcut: kinds below pointer (15) are
/// compatible when equal (checked by the caller).
pub fn is_scalar_kind(kind: u32) -> bool {
    kind < 15
}


/// FFI memcpy/memset/memcmp/string size argument must be
/// greater than or equal to 0.
pub fn size_nonnegative(size: i64) -> bool {
    size >= 0
}

/// C array index out of bounds: unsigned comparison against
/// the length, but a zero length (flexible array) only rejects
/// negative indices upstream.
pub fn array_index_out_of_bounds(dim: i64, length: u64) -> bool {
    (dim as u64 >= length) && (dim < 0 || length != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ffi_core_vectors() {
        assert_eq!(scalar_kind_name(0), Some(&b"void\0"[..]));
        assert_eq!(scalar_kind_name(3), Some(&b"long double\0"[..]));
        assert_eq!(scalar_kind_name(11), Some(&b"int64_t\0"[..]));
        assert_eq!(scalar_kind_name(13), Some(&b"bool\0"[..]));
        assert_eq!(scalar_kind_name(14), Some(&b"char\0"[..]));
        assert_eq!(scalar_kind_name(12), None);
        assert_eq!(scalar_kind_name(15), None);
        assert_eq!(scalar_kind_name(99), None);
        assert!(func_ptr_header_compatible(1, 1, 0x10, 0x11, 0x10, 2, 2));
        assert!(!func_ptr_header_compatible(1, 2, 0, 0, 0x10, 2, 2));
        assert!(!func_ptr_header_compatible(1, 1, 0x10, 0, 0x10, 2, 2));
        assert!(!func_ptr_header_compatible(1, 1, 0, 0, 0x10, 2, 3));
        assert!(array_length_compatible(4, 4));
        assert!(array_length_compatible(0, 4));
        assert!(!array_length_compatible(4, 0));
        assert!(!array_length_compatible(4, 5));
        assert!(is_scalar_kind(14));
        assert!(!is_scalar_kind(15));

        assert!(size_nonnegative(0));
        assert!(!size_nonnegative(-1));
        assert!(!array_index_out_of_bounds(0, 3));
        assert!(!array_index_out_of_bounds(2, 3));
        assert!(array_index_out_of_bounds(3, 3));
        assert!(array_index_out_of_bounds(-1, 3));
        assert!(!array_index_out_of_bounds(100, 0));
        assert!(array_index_out_of_bounds(-1, 0));

    }
}
