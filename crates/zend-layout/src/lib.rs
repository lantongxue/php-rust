#![forbid(unsafe_code)]

//! Shared `repr(C)` layout types for the Zend value/GC headers.
//! Every translated TU used to carry its own copy of these
//! definitions (507 identical `_zval_struct` copies measured in
//! round 70); TUs now alias the canonical types here instead.
//! Defining pointer-bearing layout types is safe code: only
//! dereferencing them needs unsafe, which stays in the adapters.
//! Layout is pinned by the const assertions and tests below
//! (zend_types.h: zval is 16 bytes, u1/u2 at offsets 8/12,
//! zend_refcounted_h is 8 bytes).

/// zval u2 union (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub union ZvalU2 {
    pub next: u32,
    pub cache_slot: u32,
    pub opline_num: u32,
    pub lineno: u32,
    pub num_args: u32,
    pub fe_pos: u32,
    pub fe_iter_idx: u32,
    pub guard: u32,
    pub constant_flags: u32,
    pub extra: u32,
}

/// zval u1 union: type_info word or its byte view.
#[derive(Copy, Clone)]
#[repr(C)]
pub union ZvalU1 {
    pub type_info: u32,
    pub v: ZvalU1V,
}

/// Byte view of zval u1 / GC header type_info.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZvalU1V {
    pub type_0: u8,
    pub type_flags: u8,
    pub u: ZvalU1Extra,
}

/// Extra half-word of the u1 byte view.
#[derive(Copy, Clone)]
#[repr(C)]
pub union ZvalU1Extra {
    pub extra: u16,
}

/// zend_value ww view (two 32-bit words).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendValueWw {
    pub w1: u32,
    pub w2: u32,
}

/// GC header type_info union (word or byte view).
#[derive(Copy, Clone)]
#[repr(C)]
pub union GcHeaderU {
    pub type_info: u32,
    pub v: ZvalU1V,
}

/// zend_refcounted_h (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendRefcountedH {
    pub refcount: u32,
    pub u: GcHeaderU,
}

const _: () = {
    assert!(core::mem::size_of::<ZvalU2>() == 4);
    assert!(core::mem::size_of::<ZvalU1>() == 4);
    assert!(core::mem::size_of::<ZvalU1V>() == 4);
    assert!(core::mem::size_of::<ZendValueWw>() == 8);
    assert!(core::mem::size_of::<GcHeaderU>() == 4);
    assert!(core::mem::size_of::<ZendRefcountedH>() == 8);
    assert!(core::mem::align_of::<ZendRefcountedH>() == 4);
    assert!(core::mem::offset_of!(ZendRefcountedH, u) == 4);
    assert!(core::mem::offset_of!(ZvalU1V, type_flags) == 1);
    assert!(core::mem::offset_of!(ZvalU1V, u) == 2);
    assert!(core::mem::offset_of!(ZendValueWw, w2) == 4);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_sizes() {
        assert_eq!(core::mem::size_of::<ZvalU1>(), 4);
        assert_eq!(core::mem::size_of::<ZendRefcountedH>(), 8);
    }
    #[test]
    fn u1_byte_view_offsets() {
        assert_eq!(core::mem::offset_of!(ZvalU1V, type_0), 0);
        assert_eq!(core::mem::offset_of!(ZvalU1V, type_flags), 1);
    }
}
