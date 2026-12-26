#![forbid(unsafe_code)]

//! Shared `repr(C)` layout types for the lexbor core containers.
//! Every translated TU used to carry its own copy of these
//! definitions; TUs now alias the canonical types here instead.
//! Defining pointer-bearing layout types is safe code: only
//! dereferencing them needs unsafe, which stays in the adapters.

/// lexbor_array_t (lexbor/core/array.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborArray {
    pub list: *mut *mut core::ffi::c_void,
    pub size: usize,
    pub length: usize,
}

/// lexbor_mem_t (lexbor/core/mem.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMem {
    pub chunk: *mut LexborMemChunk,
    pub chunk_first: *mut LexborMemChunk,
    pub chunk_min_size: usize,
    pub chunk_length: usize,
}

/// lexbor_mem_chunk_t (lexbor/core/mem.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMemChunk {
    pub data: *mut u8,
    pub length: usize,
    pub size: usize,
    pub next: *mut LexborMemChunk,
    pub prev: *mut LexborMemChunk,
}

/// lexbor_dobject_t (lexbor/core/dobject.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborDobject {
    pub mem: *mut LexborMem,
    pub cache: *mut LexborArray,
    pub allocated: usize,
    pub struct_size: usize,
}

/// lexbor_bst_t (lexbor/core/bst.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborBst {
    pub dobject: *mut LexborDobject,
    pub root: *mut LexborBstEntry,
    pub tree_length: usize,
}

/// lexbor_bst_entry_t (lexbor/core/bst.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborBstEntry {
    pub value: *mut core::ffi::c_void,
    pub right: *mut LexborBstEntry,
    pub left: *mut LexborBstEntry,
    pub next: *mut LexborBstEntry,
    pub parent: *mut LexborBstEntry,
    pub size: usize,
}

/// lexbor_mraw_t (lexbor/core/mraw.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborMraw {
    pub mem: *mut LexborMem,
    pub cache: *mut LexborBst,
    pub ref_count: usize,
}

/// lexbor_str_t (lexbor/core/str.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborStr {
    pub data: *mut u8,
    pub length: usize,
}

/// lexbor_hash_entry u union (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub union LexborHashEntryU {
    pub long_str: *mut u8,
    pub short_str: [u8; 17],
}

/// lexbor_hash_entry_t (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborHashEntry {
    pub u: LexborHashEntryU,
    pub length: usize,
    pub next: *mut LexborHashEntry,
}

/// lexbor_hash_t (lexbor/core/hash.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborHash {
    pub entries: *mut LexborDobject,
    pub mraw: *mut LexborMraw,
    pub table: *mut *mut LexborHashEntry,
    pub table_size: usize,
    pub struct_size: usize,
}

const _: () = {
    assert!(core::mem::size_of::<LexborArray>() == 24);
    assert!(core::mem::size_of::<LexborMem>() == 32);
    assert!(core::mem::size_of::<LexborMemChunk>() == 40);
    assert!(core::mem::size_of::<LexborDobject>() == 32);
    assert!(core::mem::size_of::<LexborBst>() == 24);
    assert!(core::mem::size_of::<LexborBstEntry>() == 48);
    assert!(core::mem::size_of::<LexborMraw>() == 24);
    assert!(core::mem::size_of::<LexborStr>() == 16);
    assert!(core::mem::size_of::<LexborHashEntryU>() == 24);
    assert!(core::mem::size_of::<LexborHashEntry>() == 40);
    assert!(core::mem::offset_of!(LexborHashEntry, next) == 32);
    assert!(core::mem::size_of::<LexborHash>() == 40);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lexbor_layout_sizes() {
        assert_eq!(core::mem::size_of::<LexborHashEntry>(), 40);
        assert_eq!(core::mem::size_of::<LexborMemChunk>(), 40);
        assert_eq!(core::mem::offset_of!(LexborHash, table), 16);
    }
}

/// lexbor_avl_node_t (lexbor/core/avl.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborAvlNode {
    pub type_0: usize,
    pub height: core::ffi::c_short,
    pub value: *mut core::ffi::c_void,
    pub left: *mut LexborAvlNode,
    pub right: *mut LexborAvlNode,
    pub parent: *mut LexborAvlNode,
}

/// lexbor_array_obj_t (lexbor/core/array_obj.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct LexborArrayObj {
    pub list: *mut u8,
    pub size: usize,
    pub length: usize,
    pub struct_size: usize,
}

const _: () = {
    assert!(core::mem::size_of::<LexborAvlNode>() == 48);
    assert!(core::mem::offset_of!(LexborAvlNode, value) == 16);
    assert!(core::mem::size_of::<LexborArrayObj>() == 32);
};
