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


/// zend_string header (zend_types.h): GC header, cached hash,
/// length, then the inline byte payload starting at `val`.
/// Closed leaf type: every field is a scalar or the shared GC
/// header, so all 545 identical TU copies can alias this.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendString {
    pub gc: ZendRefcountedH,
    pub h: u64,
    pub len: usize,
    pub val: [core::ffi::c_char; 1],
}

/// zend_resource (zend_types.h): GC header, handle, resource
/// type id and the opaque payload pointer. Closed leaf type;
/// all 513 identical TU copies alias this.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendResource {
    pub gc: ZendRefcountedH,
    pub handle: i64,
    pub type_0: core::ffi::c_int,
    pub ptr: *mut core::ffi::c_void,
}

/// zend_refcounted (zend_types.h): bare GC header wrapper used
/// for counted values. Closed leaf type; all 519 identical TU
/// copies alias this.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendRefcounted {
    pub gc: ZendRefcountedH,
}

/// zend_ast_ref (zend_ast.h): GC header only. Closed leaf type;
/// all 519 identical TU copies alias this.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendAstRef {
    pub gc: ZendRefcountedH,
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
    assert!(core::mem::size_of::<ZendString>() == 32);
    assert!(core::mem::align_of::<ZendString>() == 8);
    assert!(core::mem::offset_of!(ZendString, h) == 8);
    assert!(core::mem::offset_of!(ZendString, len) == 16);
    assert!(core::mem::offset_of!(ZendString, val) == 24);
    assert!(core::mem::size_of::<ZendResource>() == 32);
    assert!(core::mem::align_of::<ZendResource>() == 8);
    assert!(core::mem::offset_of!(ZendResource, handle) == 8);
    assert!(core::mem::offset_of!(ZendResource, type_0) == 16);
    assert!(core::mem::offset_of!(ZendResource, ptr) == 24);
    assert!(core::mem::size_of::<ZendRefcounted>() == 8);
    assert!(core::mem::size_of::<ZendAstRef>() == 8);
    assert!(core::mem::align_of::<ZendRefcounted>() == 4);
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
    fn string_and_resource_layout() {
        assert_eq!(core::mem::size_of::<ZendString>(), 32);
        assert_eq!(core::mem::offset_of!(ZendString, val), 24);
        assert_eq!(core::mem::size_of::<ZendResource>(), 32);
        assert_eq!(core::mem::offset_of!(ZendResource, ptr), 24);
    }
    #[test]
    fn refcounted_and_ast_ref_layout() {
        assert_eq!(core::mem::size_of::<ZendRefcounted>(), 8);
        assert_eq!(core::mem::size_of::<ZendAstRef>(), 8);
        assert_eq!(core::mem::offset_of!(ZendRefcounted, gc), 0);
    }
    #[test]
    fn u1_byte_view_offsets() {
        assert_eq!(core::mem::offset_of!(ZvalU1V, type_0), 0);
        assert_eq!(core::mem::offset_of!(ZvalU1V, type_flags), 1);
    }
}

/// zend_value union (zend_types.h), generic over the TU-local
/// pointer target types (class entry, function, array, object,
/// reference) that each translated TU still defines itself.
/// Layout is identical for every instantiation: one 8-byte word.
#[repr(C)]
pub union ZendValue<Counted, Str, Arr, Obj, Res, Ref, Ast, Zv, Ce, Func> {
    pub lval: i64,
    pub dval: core::ffi::c_double,
    pub counted: *mut Counted,
    pub str_0: *mut Str,
    pub arr: *mut Arr,
    pub obj: *mut Obj,
    pub res: *mut Res,
    pub ref_0: *mut Ref,
    pub ast: *mut Ast,
    pub zv: *mut Zv,
    pub ptr: *mut core::ffi::c_void,
    pub ce: *mut Ce,
    pub func: *mut Func,
    pub ww: ZendValueWw,
}
impl<C, S, A, O, R, F, T, Z, E, U> Copy for ZendValue<C, S, A, O, R, F, T, Z, E, U> {}
impl<C, S, A, O, R, F, T, Z, E, U> Clone for ZendValue<C, S, A, O, R, F, T, Z, E, U> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zval (zend_types.h): value word plus u1/u2, generic over the
/// TU-local zend_value instantiation.
#[repr(C)]
pub struct Zval<Value> {
    pub value: Value,
    pub u1: ZvalU1,
    pub u2: ZvalU2,
}
impl<V: Copy> Copy for Zval<V> {}
impl<V: Copy> Clone for Zval<V> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_array data union: hash table, bucket array or packed zvals.
#[repr(C)]
pub union ZendArrayData<Bucket, Zv> {
    pub arHash: *mut u32,
    pub arData: *mut Bucket,
    pub arPacked: *mut Zv,
}
impl<B, Z> Copy for ZendArrayData<B, Z> {}
impl<B, Z> Clone for ZendArrayData<B, Z> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_array flags byte view.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendArrayUV {
    pub flags: u8,
    pub _unused: u8,
    pub nIteratorsCount: u8,
    pub _unused2: u8,
}

/// zend_array flags union (byte view or word).
#[derive(Copy, Clone)]
#[repr(C)]
pub union ZendArrayU {
    pub v: ZendArrayUV,
    pub flags: u32,
}

/// Bucket (zend_hash.h): value, hash, key.
#[repr(C)]
pub struct ZendBucket<Zv, Str> {
    pub val: Zv,
    pub h: u64,
    pub key: *mut Str,
}
impl<Z: Copy, S> Copy for ZendBucket<Z, S> {}
impl<Z: Copy, S> Clone for ZendBucket<Z, S> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_array / HashTable (zend_types.h), generic over the
/// TU-local Bucket and zval instantiations.
#[repr(C)]
pub struct ZendArray<Bucket, Zv> {
    pub gc: ZendRefcountedH,
    pub u: ZendArrayU,
    pub nTableMask: u32,
    pub c2rust_unnamed: ZendArrayData<Bucket, Zv>,
    pub nNumUsed: u32,
    pub nNumOfElements: u32,
    pub nTableSize: u32,
    pub nInternalPointer: u32,
    pub nNextFreeElement: i64,
    pub pDestructor: Option<unsafe extern "C" fn(*mut Zv)>,
}
impl<B, Z> Copy for ZendArray<B, Z> {}
impl<B, Z> Clone for ZendArray<B, Z> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_object (zend_types.h), generic over TU-local class entry,
/// handlers, properties table and zval types.
#[repr(C)]
pub struct ZendObject<Ce, Handlers, Props, Zv> {
    pub gc: ZendRefcountedH,
    pub handle: u32,
    pub extra_flags: u32,
    pub ce: *mut Ce,
    pub handlers: *const Handlers,
    pub properties: *mut Props,
    pub properties_table: [Zv; 1],
}
impl<C, H, P, Z: Copy> Copy for ZendObject<C, H, P, Z> {}
impl<C, H, P, Z: Copy> Clone for ZendObject<C, H, P, Z> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_property_info_source_list: single pointer or tagged list.
#[repr(C)]
pub union ZendPropertyInfoSourceList<PropInfo> {
    pub ptr: *mut PropInfo,
    pub list: usize,
}
impl<P> Copy for ZendPropertyInfoSourceList<P> {}
impl<P> Clone for ZendPropertyInfoSourceList<P> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_reference (zend_types.h), generic over TU-local zval and
/// property-info source list types.
#[repr(C)]
pub struct ZendReference<Zv, Sources> {
    pub gc: ZendRefcountedH,
    pub val: Zv,
    pub sources: Sources,
}
impl<Z: Copy, S: Copy> Copy for ZendReference<Z, S> {}
impl<Z: Copy, S: Copy> Clone for ZendReference<Z, S> {
    fn clone(&self) -> Self {
        *self
    }
}

const _: () = {
    assert!(core::mem::size_of::<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>() == 8);
    assert!(core::mem::align_of::<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>() == 8);
    assert!(core::mem::size_of::<ZendArrayU>() == 4);
    assert!(core::mem::size_of::<ZendArrayUV>() == 4);
    assert!(core::mem::offset_of!(ZendArrayUV, nIteratorsCount) == 2);
};

#[cfg(test)]
mod generic_layout_tests {
    use super::*;
    // Anchor pattern used by TUs: one real definition (zval)
    // breaks the alias cycle; the rest alias generic layouts.
    type V = ZendValue<ZendRefcounted, ZendString, A, O, ZendResource, R, ZendAstRef, Z, u8, u8>;
    #[repr(C)]
    struct Z {
        value: V,
        u1: ZvalU1,
        u2: ZvalU2,
    }
    impl Copy for Z {}
    impl Clone for Z {
        fn clone(&self) -> Self {
            *self
        }
    }
    type A = ZendArray<ZendBucket<Z, ZendString>, Z>;
    type O = ZendObject<u8, u8, A, Z>;
    type R = ZendReference<Z, ZendPropertyInfoSourceList<u8>>;
    #[test]
    fn generic_value_layout() {
        assert_eq!(core::mem::size_of::<V>(), 8);
        assert_eq!(core::mem::size_of::<Z>(), 16);
        assert_eq!(core::mem::offset_of!(Z, u1), 8);
        assert_eq!(core::mem::offset_of!(Z, u2), 12);
        assert_eq!(core::mem::size_of::<ZendBucket<Z, ZendString>>(), 32);
        assert_eq!(core::mem::size_of::<A>(), 56);
        assert_eq!(core::mem::offset_of!(A, pDestructor), 48);
        assert_eq!(core::mem::size_of::<O>(), 56);
        assert_eq!(core::mem::size_of::<R>(), 32);
        assert_eq!(core::mem::size_of::<Zval<V>>(), 16);
    }
}

/// zend_type (zend_types.h): type pointer plus mask. Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendType {
    pub ptr: *mut core::ffi::c_void,
    pub type_mask: u32,
}

/// znode_op (zend_compile.h): operand slot union. Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub union ZnodeOp {
    pub constant: u32,
    pub var: u32,
    pub num: u32,
    pub opline_num: u32,
    pub jmp_offset: u32,
}

/// zend_frameless_function_info (zend_API.h). Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendFramelessFunctionInfo {
    pub handler: *mut core::ffi::c_void,
    pub num_args: u32,
}

/// zend_module_dep (zend_modules.h). Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendModuleDep {
    pub name: *const core::ffi::c_char,
    pub rel: *const core::ffi::c_char,
    pub version: *const core::ffi::c_char,
    pub type_0: core::ffi::c_uchar,
}

/// zend_try_catch_element (zend_compile.h). Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendTryCatchElement {
    pub try_op: u32,
    pub catch_op: u32,
    pub finally_op: u32,
    pub finally_end: u32,
}

/// zend_live_range (zend_compile.h). Leaf type.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendLiveRange {
    pub var: u32,
    pub start: u32,
    pub end: u32,
}

const _: () = {
    assert!(core::mem::size_of::<ZendType>() == 16);
    assert!(core::mem::offset_of!(ZendType, type_mask) == 8);
    assert!(core::mem::size_of::<ZnodeOp>() == 4);
    assert!(core::mem::size_of::<ZendFramelessFunctionInfo>() == 16);
    assert!(core::mem::size_of::<ZendModuleDep>() == 32);
    assert!(core::mem::offset_of!(ZendModuleDep, type_0) == 24);
    assert!(core::mem::size_of::<ZendTryCatchElement>() == 16);
    assert!(core::mem::size_of::<ZendLiveRange>() == 12);
};
