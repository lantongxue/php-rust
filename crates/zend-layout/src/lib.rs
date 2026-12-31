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


/// Generic optional C callback types (round 113): the translated
/// TUs spelled the optional unsafe-extern fn type inline
/// 5,978 times (field types, transmute targets, typedef bodies);
/// they now name these aliases instead. The alias is the identical
/// type, so layout and calling convention are unchanged. Variadic
/// signatures cannot be expressed generically and stay inline.
/// Bare (non-optional) counterpart, e.g. INIT_ARRAY element type.
pub type ExternFn0<R> = unsafe fn() -> R;
pub type RustFn1<A, R> = unsafe fn(A) -> R;
pub type RustFn2<A, B, R> = unsafe fn(A, B) -> R;
pub type RustFn3<A, B, C, R> = unsafe fn(A, B, C) -> R;
pub type RustFn4<A, B, C, D, R> = unsafe fn(A, B, C, D) -> R;
/// Rust-ABI optional fn pointer (round 152: internal tables only).
pub type OptRustFn0<R> = Option<unsafe fn() -> R>;
pub type OptRustFn1<A, R> = Option<unsafe fn(A) -> R>;
pub type OptRustFn2<A, B, R> = Option<unsafe fn(A, B) -> R>;
pub type OptRustFn3<A, B, C, R> = Option<unsafe fn(A, B, C) -> R>;
pub type OptRustFn4<A, B, C, D, R> = Option<unsafe fn(A, B, C, D) -> R>;
pub type OptRustFn5<A, B, C, D, E, R> = Option<unsafe fn(A, B, C, D, E) -> R>;
pub type OptRustFn6<A, B, C, D, E, F, R> = Option<unsafe fn(A, B, C, D, E, F) -> R>;
pub type OptRustFn7<A, B, C, D, E, F, G, R> = Option<unsafe fn(A, B, C, D, E, F, G) -> R>;
pub type OptRustFn8<A, B, C, D, E, F, G, H, R> = Option<unsafe fn(A, B, C, D, E, F, G, H) -> R>;
pub type OptRustFn9<A, B, C, D, E, F, G, H, I, R> = Option<unsafe fn(A, B, C, D, E, F, G, H, I) -> R>;
pub type OptRustFn10<A, B, C, D, E, F, G, H, I, J, R> = Option<unsafe fn(A, B, C, D, E, F, G, H, I, J) -> R>;
pub type OptRustFn11<A, B, C, D, E, F, G, H, I, J, K, R> = Option<unsafe fn(A, B, C, D, E, F, G, H, I, J, K) -> R>;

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
    pub pDestructor: OptRustFn1<*mut Zv, ()>,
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

/// zend_function common head (zend_compile.h). Generic over the
/// TU-local pointer target types; the TU keeps the real
/// `_zend_function` union as anchor and aliases the rest.
#[repr(C)]
pub struct ZendFunctionCommon<Str, Ce, Func, ArgInfo, Hash, PropInfo> {
    pub type_0: u8,
    pub arg_flags: [u8; 3],
    pub fn_flags: u32,
    pub function_name: *mut Str,
    pub scope: *mut Ce,
    pub prototype: *mut Func,
    pub num_args: u32,
    pub required_num_args: u32,
    pub arg_info: *mut ArgInfo,
    pub attributes: *mut Hash,
    pub run_time_cache__ptr: *mut *mut core::ffi::c_void,
    pub doc_comment: *mut Str,
    pub T: u32,
    pub prop_info: *const PropInfo,
}

/// zend_op_array (zend_compile.h).
#[repr(C)]
pub struct ZendOpArray<Str, Ce, Func, ArgInfo, Hash, PropInfo, Op, LiveRange, TryCatch, Zv> {
    pub type_0: u8,
    pub arg_flags: [u8; 3],
    pub fn_flags: u32,
    pub function_name: *mut Str,
    pub scope: *mut Ce,
    pub prototype: *mut Func,
    pub num_args: u32,
    pub required_num_args: u32,
    pub arg_info: *mut ArgInfo,
    pub attributes: *mut Hash,
    pub run_time_cache__ptr: *mut *mut core::ffi::c_void,
    pub doc_comment: *mut Str,
    pub T: u32,
    pub prop_info: *const PropInfo,
    pub cache_size: core::ffi::c_int,
    pub last_var: core::ffi::c_int,
    pub last: u32,
    pub opcodes: *mut Op,
    pub static_variables_ptr__ptr: *mut Hash,
    pub static_variables: *mut Hash,
    pub vars: *mut *mut Str,
    pub refcount: *mut u32,
    pub last_live_range: core::ffi::c_int,
    pub last_try_catch: core::ffi::c_int,
    pub live_range: *mut LiveRange,
    pub try_catch_array: *mut TryCatch,
    pub filename: *mut Str,
    pub line_start: u32,
    pub line_end: u32,
    pub last_literal: core::ffi::c_int,
    pub num_dynamic_func_defs: u32,
    pub literals: *mut Zv,
    pub dynamic_func_defs: *mut *mut Self,
    pub reserved: [*mut core::ffi::c_void; 6],
}

/// zend_internal_function (zend_compile.h).
#[repr(C)]
pub struct ZendInternalFunction<Str, Ce, Func, InternalArgInfo, Hash, PropInfo, Handler, Module, Frameless> {
    pub type_0: u8,
    pub arg_flags: [u8; 3],
    pub fn_flags: u32,
    pub function_name: *mut Str,
    pub scope: *mut Ce,
    pub prototype: *mut Func,
    pub num_args: u32,
    pub required_num_args: u32,
    pub arg_info: *mut InternalArgInfo,
    pub attributes: *mut Hash,
    pub run_time_cache__ptr: *mut *mut core::ffi::c_void,
    pub doc_comment: *mut Str,
    pub T: u32,
    pub prop_info: *const PropInfo,
    pub handler: Handler,
    pub module: *mut Module,
    pub frameless_function_infos: *const Frameless,
    pub reserved: [*mut core::ffi::c_void; 6],
}

/// zend_property_info (zend_compile.h).
#[repr(C)]
pub struct ZendPropertyInfo<Str, Hash, Ce, Type, Func> {
    pub offset: u32,
    pub flags: u32,
    pub name: *mut Str,
    pub doc_comment: *mut Str,
    pub attributes: *mut Hash,
    pub ce: *mut Ce,
    pub type_0: Type,
    pub prototype: *const Self,
    pub hooks: *mut *mut Func,
}

/// zend_arg_info (zend_compile.h).
#[repr(C)]
pub struct ZendArgInfo<Str, Type> {
    pub name: *mut Str,
    pub type_0: Type,
    pub default_value: *mut Str,
}

/// zend_execute_data (zend_compile.h).
#[repr(C)]
pub struct ZendExecuteData<Op, Zv, Func, Arr> {
    pub opline: *const Op,
    pub call: *mut Self,
    pub return_value: *mut Zv,
    pub func: *mut Func,
    pub This: Zv,
    pub prev_execute_data: *mut Self,
    pub symbol_table: *mut Arr,
    pub run_time_cache: *mut *mut core::ffi::c_void,
    pub extra_named_params: *mut Arr,
}

/// zend_op (zend_compile.h).
#[repr(C)]
pub struct ZendOp<Handler, Znode> {
    pub handler: Handler,
    pub op1: Znode,
    pub op2: Znode,
    pub result: Znode,
    pub extended_value: u32,
    pub lineno: u32,
    pub opcode: u8,
    pub op1_type: u8,
    pub op2_type: u8,
    pub result_type: u8,
}

/// zend_object_handlers (zend_object_handlers.h): offset plus
/// the handler function-pointer table, each handler type a
/// TU-local alias passed as a parameter.
#[repr(C)]
pub struct ZendObjectHandlers<
    FreeObj, DtorObj, CloneObj, CloneObjWith, ReadProperty, WriteProperty,
    ReadDimension, WriteDimension, GetPropertyPtrPtr, HasProperty,
    UnsetProperty, HasDimension, UnsetDimension, GetProperties,
    GetMethod, GetConstructor, GetClassName, CastObject, CountElements,
    GetDebugInfo, GetClosure, GetGc, DoOperation, Compare, GetPropertiesFor,
> {
    pub offset: core::ffi::c_int,
    pub free_obj: FreeObj,
    pub dtor_obj: DtorObj,
    pub clone_obj: CloneObj,
    pub clone_obj_with: CloneObjWith,
    pub read_property: ReadProperty,
    pub write_property: WriteProperty,
    pub read_dimension: ReadDimension,
    pub write_dimension: WriteDimension,
    pub get_property_ptr_ptr: GetPropertyPtrPtr,
    pub has_property: HasProperty,
    pub unset_property: UnsetProperty,
    pub has_dimension: HasDimension,
    pub unset_dimension: UnsetDimension,
    pub get_properties: GetProperties,
    pub get_method: GetMethod,
    pub get_constructor: GetConstructor,
    pub get_class_name: GetClassName,
    pub cast_object: CastObject,
    pub count_elements: CountElements,
    pub get_debug_info: GetDebugInfo,
    pub get_closure: GetClosure,
    pub get_gc: GetGc,
    pub do_operation: DoOperation,
    pub compare: Compare,
    pub get_properties_for: GetPropertiesFor,
}

/// zend_module_entry (zend_modules.h); lifecycle function
/// pointer types are TU-local aliases passed as parameters.
#[repr(C)]
pub struct ZendModuleEntry<IniEntry, ModuleDep, FunctionEntry, Result> {
    pub size: core::ffi::c_ushort,
    pub zend_api: core::ffi::c_uint,
    pub zend_debug: core::ffi::c_uchar,
    pub zts: core::ffi::c_uchar,
    pub ini_entry: *const IniEntry,
    pub deps: *const ModuleDep,
    pub name: *const core::ffi::c_char,
    pub functions: *const FunctionEntry,
    pub module_startup_func: OptRustFn2<core::ffi::c_int, core::ffi::c_int, Result>,
    pub module_shutdown_func: OptRustFn2<core::ffi::c_int, core::ffi::c_int, Result>,
    pub request_startup_func: OptRustFn2<core::ffi::c_int, core::ffi::c_int, Result>,
    pub request_shutdown_func: OptRustFn2<core::ffi::c_int, core::ffi::c_int, Result>,
    pub info_func: OptRustFn1<*mut Self, ()>,
    pub version: *const core::ffi::c_char,
    pub globals_size: usize,
    pub globals_ptr: *mut core::ffi::c_void,
    pub globals_ctor: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub globals_dtor: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub post_deactivate_func: OptRustFn0<Result>,
    pub module_started: core::ffi::c_int,
    pub type_0: core::ffi::c_uchar,
    pub handle: *mut core::ffi::c_void,
    pub module_number: core::ffi::c_int,
    pub build_id: *const core::ffi::c_char,
}

/// zend_class_entry parent union (zend_compile.h).
#[repr(C)]
pub union ZendClassParent<Ce, Str> {
    pub parent: *mut Ce,
    pub parent_name: *mut Str,
}

/// zend_class_entry create_object union.
#[repr(C)]
pub union ZendClassCreateObject<Ce, Obj> {
    pub create_object: OptRustFn1<*mut Ce, *mut Obj>,
    pub interface_gets_implemented:
        OptRustFn2<*mut Ce, *mut Ce, core::ffi::c_int>,
}

/// zend_class_entry interfaces union.
#[repr(C)]
pub union ZendClassInterfaces<Ce, ClassName> {
    pub interfaces: *mut *mut Ce,
    pub interface_names: *mut ClassName,
}

/// zend_class_entry info.user view.
#[repr(C)]
pub struct ZendClassInfoUser<Str> {
    pub filename: *mut Str,
    pub line_start: u32,
    pub line_end: u32,
}

/// zend_class_entry info.internal view.
#[repr(C)]
pub struct ZendClassInfoInternal<FunctionEntry, Module> {
    pub builtin_functions: *const FunctionEntry,
    pub module: *mut Module,
}

/// zend_class_entry info union.
#[repr(C)]
pub union ZendClassInfo<User: Copy, Internal: Copy> {
    pub user: User,
    pub internal: Internal,
}

/// zend_class_entry (zend_compile.h).
#[repr(C)]
pub struct ZendClassEntry<
    Str, Zv, Hash, MutableData, Err, Type, Func, Handlers,
    IteratorFuncs, ArrayAccessFuncs, Res, SerializeData,
    UnserializeData, ClassName, TraitAlias, TraitPrecedence,
    FunctionEntry, Module,
> {
    pub type_0: core::ffi::c_char,
    pub name: *mut Str,
    pub c2rust_unnamed: ZendClassParent<Self, Str>,
    pub refcount: core::ffi::c_int,
    pub ce_flags: u32,
    pub default_properties_count: core::ffi::c_int,
    pub default_static_members_count: core::ffi::c_int,
    pub default_properties_table: *mut Zv,
    pub default_static_members_table: *mut Zv,
    pub static_members_table__ptr: *mut Zv,
    pub function_table: Hash,
    pub properties_info: Hash,
    pub constants_table: Hash,
    pub mutable_data__ptr: *mut MutableData,
    pub inheritance_cache: *mut ZendInheritanceCacheEntry<Self, Str, Err>,
    pub properties_info_table: *mut *mut ZendPropertyInfo<Str, Hash, Self, Type, Func>,
    pub constructor: *mut Func,
    pub destructor: *mut Func,
    pub clone: *mut Func,
    pub __get: *mut Func,
    pub __set: *mut Func,
    pub __unset: *mut Func,
    pub __isset: *mut Func,
    pub __call: *mut Func,
    pub __callstatic: *mut Func,
    pub __tostring: *mut Func,
    pub __debugInfo: *mut Func,
    pub __serialize: *mut Func,
    pub __unserialize: *mut Func,
    pub default_object_handlers: *const Handlers,
    pub iterator_funcs_ptr: *mut IteratorFuncs,
    pub arrayaccess_funcs_ptr: *mut ArrayAccessFuncs,
    pub c2rust_unnamed_0: ZendClassCreateObject<Self, ZendObject<Self, Handlers, Hash, Zv>>,
    pub get_iterator: OptRustFn3<*mut Self, *mut Zv, core::ffi::c_int, *mut ZendObjectIterator< ZendObject<Self, Handlers, Hash, Zv>, Zv, ZendObjectIteratorFuncs<ZendObject<Self, Handlers, Hash, Zv>, Zv, Hash, Res>, >>,
    pub get_static_method:
        OptRustFn2<*mut Self, *mut Str, *mut Func>,
    pub serialize: OptRustFn4<*mut Zv, *mut *mut core::ffi::c_uchar, *mut usize, *mut SerializeData, core::ffi::c_int>,
    pub unserialize: OptRustFn5<*mut Zv, *mut Self, *const core::ffi::c_uchar, usize, *mut UnserializeData, core::ffi::c_int>,
    pub num_interfaces: u32,
    pub num_traits: u32,
    pub num_hooked_props: u32,
    pub num_hooked_prop_variance_checks: u32,
    pub c2rust_unnamed_1: ZendClassInterfaces<Self, ClassName>,
    pub trait_names: *mut ClassName,
    pub trait_aliases: *mut *mut TraitAlias,
    pub trait_precedences: *mut *mut TraitPrecedence,
    pub attributes: *mut Hash,
    pub enum_backing_type: u32,
    pub backed_enum_table: *mut Hash,
    pub doc_comment: *mut Str,
    pub info: ZendClassInfo<ZendClassInfoUser<Str>, ZendClassInfoInternal<FunctionEntry, Module>>,
}

impl<Str, Ce, Func, ArgInfo, Hash, PropInfo> Copy for ZendFunctionCommon<Str, Ce, Func, ArgInfo, Hash, PropInfo> {}
impl<Str, Ce, Func, ArgInfo, Hash, PropInfo> Clone for ZendFunctionCommon<Str, Ce, Func, ArgInfo, Hash, PropInfo> { fn clone(&self) -> Self { *self } }
impl<Str, Ce, Func, ArgInfo, Hash, PropInfo, Op, LiveRange, TryCatch, Zv> Copy for ZendOpArray<Str, Ce, Func, ArgInfo, Hash, PropInfo, Op, LiveRange, TryCatch, Zv> {}
impl<Str, Ce, Func, ArgInfo, Hash, PropInfo, Op, LiveRange, TryCatch, Zv> Clone for ZendOpArray<Str, Ce, Func, ArgInfo, Hash, PropInfo, Op, LiveRange, TryCatch, Zv> { fn clone(&self) -> Self { *self } }
impl<Str, Ce, Func, InternalArgInfo, Hash, PropInfo, Handler: Copy, Module, Frameless> Copy for ZendInternalFunction<Str, Ce, Func, InternalArgInfo, Hash, PropInfo, Handler, Module, Frameless> {}
impl<Str, Ce, Func, InternalArgInfo, Hash, PropInfo, Handler: Copy, Module, Frameless> Clone for ZendInternalFunction<Str, Ce, Func, InternalArgInfo, Hash, PropInfo, Handler, Module, Frameless> { fn clone(&self) -> Self { *self } }
impl<Str, Hash, Ce, Type: Copy, Func> Copy for ZendPropertyInfo<Str, Hash, Ce, Type, Func> {}
impl<Str, Hash, Ce, Type: Copy, Func> Clone for ZendPropertyInfo<Str, Hash, Ce, Type, Func> { fn clone(&self) -> Self { *self } }
impl<Str, Type: Copy> Copy for ZendArgInfo<Str, Type> {}
impl<Str, Type: Copy> Clone for ZendArgInfo<Str, Type> { fn clone(&self) -> Self { *self } }
impl<Op, Zv: Copy, Func, Arr> Copy for ZendExecuteData<Op, Zv, Func, Arr> {}
impl<Op, Zv: Copy, Func, Arr> Clone for ZendExecuteData<Op, Zv, Func, Arr> { fn clone(&self) -> Self { *self } }
impl<Handler: Copy, Znode: Copy> Copy for ZendOp<Handler, Znode> {}
impl<Handler: Copy, Znode: Copy> Clone for ZendOp<Handler, Znode> { fn clone(&self) -> Self { *self } }
impl<FreeObj: Copy, DtorObj: Copy, CloneObj: Copy, CloneObjWith: Copy, ReadProperty: Copy, WriteProperty: Copy, ReadDimension: Copy, WriteDimension: Copy, GetPropertyPtrPtr: Copy, HasProperty: Copy, UnsetProperty: Copy, HasDimension: Copy, UnsetDimension: Copy, GetProperties: Copy, GetMethod: Copy, GetConstructor: Copy, GetClassName: Copy, CastObject: Copy, CountElements: Copy, GetDebugInfo: Copy, GetClosure: Copy, GetGc: Copy, DoOperation: Copy, Compare: Copy, GetPropertiesFor: Copy> Copy for ZendObjectHandlers<FreeObj, DtorObj, CloneObj, CloneObjWith, ReadProperty, WriteProperty, ReadDimension, WriteDimension, GetPropertyPtrPtr, HasProperty, UnsetProperty, HasDimension, UnsetDimension, GetProperties, GetMethod, GetConstructor, GetClassName, CastObject, CountElements, GetDebugInfo, GetClosure, GetGc, DoOperation, Compare, GetPropertiesFor> {}
impl<FreeObj: Copy, DtorObj: Copy, CloneObj: Copy, CloneObjWith: Copy, ReadProperty: Copy, WriteProperty: Copy, ReadDimension: Copy, WriteDimension: Copy, GetPropertyPtrPtr: Copy, HasProperty: Copy, UnsetProperty: Copy, HasDimension: Copy, UnsetDimension: Copy, GetProperties: Copy, GetMethod: Copy, GetConstructor: Copy, GetClassName: Copy, CastObject: Copy, CountElements: Copy, GetDebugInfo: Copy, GetClosure: Copy, GetGc: Copy, DoOperation: Copy, Compare: Copy, GetPropertiesFor: Copy> Clone for ZendObjectHandlers<FreeObj, DtorObj, CloneObj, CloneObjWith, ReadProperty, WriteProperty, ReadDimension, WriteDimension, GetPropertyPtrPtr, HasProperty, UnsetProperty, HasDimension, UnsetDimension, GetProperties, GetMethod, GetConstructor, GetClassName, CastObject, CountElements, GetDebugInfo, GetClosure, GetGc, DoOperation, Compare, GetPropertiesFor> { fn clone(&self) -> Self { *self } }
impl<IniEntry, ModuleDep, FunctionEntry, Result> Copy for ZendModuleEntry<IniEntry, ModuleDep, FunctionEntry, Result> {}
impl<IniEntry, ModuleDep, FunctionEntry, Result> Clone for ZendModuleEntry<IniEntry, ModuleDep, FunctionEntry, Result> { fn clone(&self) -> Self { *self } }
impl<Ce, Str> Copy for ZendClassParent<Ce, Str> {}
impl<Ce, Str> Clone for ZendClassParent<Ce, Str> { fn clone(&self) -> Self { *self } }
impl<Ce, Obj> Copy for ZendClassCreateObject<Ce, Obj> {}
impl<Ce, Obj> Clone for ZendClassCreateObject<Ce, Obj> { fn clone(&self) -> Self { *self } }
impl<Ce, ClassName> Copy for ZendClassInterfaces<Ce, ClassName> {}
impl<Ce, ClassName> Clone for ZendClassInterfaces<Ce, ClassName> { fn clone(&self) -> Self { *self } }
impl<Str> Copy for ZendClassInfoUser<Str> {}
impl<Str> Clone for ZendClassInfoUser<Str> { fn clone(&self) -> Self { *self } }
impl<FunctionEntry, Module> Copy for ZendClassInfoInternal<FunctionEntry, Module> {}
impl<FunctionEntry, Module> Clone for ZendClassInfoInternal<FunctionEntry, Module> { fn clone(&self) -> Self { *self } }
impl<User: Copy, Internal: Copy> Copy for ZendClassInfo<User, Internal> {}
impl<User: Copy, Internal: Copy> Clone for ZendClassInfo<User, Internal> { fn clone(&self) -> Self { *self } }
impl<Str, Zv: Copy, Hash: Copy, MutableData, Err, Type, Func, Handlers, IteratorFuncs, ArrayAccessFuncs, Res, SerializeData, UnserializeData, ClassName, TraitAlias, TraitPrecedence, FunctionEntry, Module> Copy for ZendClassEntry<Str, Zv, Hash, MutableData, Err, Type, Func, Handlers, IteratorFuncs, ArrayAccessFuncs, Res, SerializeData, UnserializeData, ClassName, TraitAlias, TraitPrecedence, FunctionEntry, Module> {}
impl<Str, Zv: Copy, Hash: Copy, MutableData, Err, Type, Func, Handlers, IteratorFuncs, ArrayAccessFuncs, Res, SerializeData, UnserializeData, ClassName, TraitAlias, TraitPrecedence, FunctionEntry, Module> Clone for ZendClassEntry<Str, Zv, Hash, MutableData, Err, Type, Func, Handlers, IteratorFuncs, ArrayAccessFuncs, Res, SerializeData, UnserializeData, ClassName, TraitAlias, TraitPrecedence, FunctionEntry, Module> { fn clone(&self) -> Self { *self } }

const _: () = {
    assert!(core::mem::size_of::<ZendFunctionCommon<u8, u8, u8, u8, u8, u8>>() == 88);
    assert!(core::mem::offset_of!(ZendFunctionCommon<u8, u8, u8, u8, u8, u8>, prop_info) == 80);
    assert!(core::mem::size_of::<ZendOpArray<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>() == 256);
    assert!(core::mem::offset_of!(ZendOpArray<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>, opcodes) == 104);
    assert!(core::mem::offset_of!(ZendOpArray<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>, reserved) == 208);
    assert!(core::mem::size_of::<ZendInternalFunction<u8, u8, u8, u8, u8, u8, usize, u8, u8>>() == 160);
    assert!(core::mem::offset_of!(ZendInternalFunction<u8, u8, u8, u8, u8, u8, usize, u8, u8>, handler) == 88);
    assert!(core::mem::size_of::<ZendPropertyInfo<u8, u8, u8, ZendType, u8>>() == 72);
    assert!(core::mem::offset_of!(ZendPropertyInfo<u8, u8, u8, ZendType, u8>, type_0) == 40);
    assert!(core::mem::size_of::<ZendArgInfo<u8, ZendType>>() == 32);
    assert!(core::mem::size_of::<ZendExecuteData<u8, Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>, u8, u8>>() == 80);
    assert!(core::mem::offset_of!(ZendExecuteData<u8, Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>, u8, u8>, This) == 32);
    assert!(core::mem::size_of::<ZendOp<usize, ZnodeOp>>() == 32);
    assert!(core::mem::offset_of!(ZendOp<usize, ZnodeOp>, opcode) == 28);
    assert!(core::mem::size_of::<ZendObjectHandlers<usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize>>() == 208);
    assert!(core::mem::offset_of!(ZendObjectHandlers<usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize>, free_obj) == 8);
    assert!(core::mem::size_of::<ZendModuleEntry<u8, u8, u8, i32>>() == 168);
    assert!(core::mem::offset_of!(ZendModuleEntry<u8, u8, u8, i32>, build_id) == 160);
    assert!(core::mem::size_of::<ZendClassParent<u8, u8>>() == 8);
    assert!(core::mem::size_of::<ZendClassInfo<ZendClassInfoUser<u8>, ZendClassInfoInternal<u8, u8>>>() == 16);
};

#[cfg(test)]
mod function_layout_tests {
    use super::*;
    #[test]
    fn class_entry_layout() {
        type Hash = ZendArray<ZendBucket<Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>, ZendString>, Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>>;
        type Ce = ZendClassEntry<
            u8, u8, Hash, u8, u8, ZendType, u8, u8, u8, u8, u8, u8, u8,
            u8, u8, u8, u8, u8,
        >;
        assert_eq!(core::mem::size_of::<Hash>(), 56);
        assert_eq!(core::mem::offset_of!(Ce, function_table), 64);
        assert_eq!(core::mem::offset_of!(Ce, constructor), 256);
        assert_eq!(core::mem::offset_of!(Ce, get_iterator), 392);
        assert_eq!(core::mem::offset_of!(Ce, info), 504);
        assert_eq!(core::mem::size_of::<Ce>(), 520);
    }
}

/// zend_trait_method_reference (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendTraitMethodReference<Str> {
    pub method_name: *mut Str,
    pub class_name: *mut Str,
}

/// zend_trait_alias (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendTraitAlias<Str> {
    pub trait_method: ZendTraitMethodReference<Str>,
    pub alias: *mut Str,
    pub modifiers: u32,
}

/// zend_trait_precedence (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendTraitPrecedence<Str> {
    pub trait_method: ZendTraitMethodReference<Str>,
    pub num_excludes: u32,
    pub exclude_class_names: [*mut Str; 1],
}

/// Opaque zend_serialize_data (zend_types.h forward declaration).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendSerializeData {
    _private: [u8; 0],
}

/// Opaque zend_unserialize_data (zend_types.h forward declaration).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendUnserializeData {
    _private: [u8; 0],
}

/// zend_object_iterator (zend_types.h).
#[repr(C)]
pub struct ZendObjectIterator<Obj, Zv, Funcs> {
    pub std: Obj,
    pub data: Zv,
    pub funcs: *const Funcs,
    pub index: u64,
}

/// zend_object_iterator_funcs (zend_types.h).
#[repr(C)]
pub struct ZendObjectIteratorFuncs<Obj, Zv, Hash, Res> {
    pub dtor: OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, ()>,
    pub valid: OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, Res>,
    pub get_current_data:
        OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, *mut Zv>,
    pub get_current_key:
        OptRustFn2<*mut ZendObjectIterator<Obj, Zv, Self>, *mut Zv, ()>,
    pub move_forward: OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, ()>,
    pub rewind: OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, ()>,
    pub invalidate_current:
        OptRustFn1<*mut ZendObjectIterator<Obj, Zv, Self>, ()>,
    pub get_gc: OptRustFn3<*mut ZendObjectIterator<Obj, Zv, Self>, *mut *mut Zv, *mut core::ffi::c_int, *mut Hash>,
}

/// zend_internal_arg_info (zend_types.h).
#[repr(C)]
pub struct ZendInternalArgInfo<Type> {
    pub name: *const core::ffi::c_char,
    pub type_0: Type,
    pub default_value: *const core::ffi::c_char,
}

/// zend_ini_entry (zend_ini.h).
#[repr(C)]
pub struct ZendIniEntry<Str> {
    pub name: *mut Str,
    pub on_modify: OptRustFn6<*mut Self, *mut Str, *mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void, core::ffi::c_int, core::ffi::c_int>,
    pub mh_arg1: *mut core::ffi::c_void,
    pub mh_arg2: *mut core::ffi::c_void,
    pub mh_arg3: *mut core::ffi::c_void,
    pub value: *mut Str,
    pub orig_value: *mut Str,
    pub displayer: OptRustFn2<*mut Self, core::ffi::c_int, ()>,
    pub module_number: core::ffi::c_int,
    pub modifiable: u8,
    pub orig_modifiable: u8,
    pub modified: u8,
    pub def: *const ZendIniEntryDef<Self, Str>,
}

/// zend_inheritance_cache_entry (zend_types.h).
#[repr(C)]
pub struct ZendInheritanceCacheEntry<Ce, Str, Err> {
    pub next: *mut Self,
    pub ce: *mut Ce,
    pub parent: *mut Ce,
    pub dependencies: *mut ZendClassDependency<Str, Ce>,
    pub dependencies_count: u32,
    pub num_warnings: u32,
    pub warnings: *mut *mut Err,
    pub traits_and_interfaces: [*mut Ce; 1],
}

/// zend_function_entry (zend_types.h).
#[repr(C)]
pub struct ZendFunctionEntry<Handler, InternalArgInfo, Frameless> {
    pub fname: *const core::ffi::c_char,
    pub handler: Handler,
    pub arg_info: *const InternalArgInfo,
    pub num_args: u32,
    pub flags: u32,
    pub frameless_function_infos: *const Frameless,
    pub doc_comment: *const core::ffi::c_char,
}

/// zend_error_info (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendErrorInfo<Str> {
    pub type_0: core::ffi::c_int,
    pub lineno: u32,
    pub filename: *mut Str,
    pub message: *mut Str,
}

/// zend_class_name (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendClassName<Str> {
    pub name: *mut Str,
    pub lc_name: *mut Str,
}

/// zend_class_mutable_data (zend_types.h).
#[repr(C)]
pub struct ZendClassMutableData<Zv, Hash> {
    pub default_properties_table: *mut Zv,
    pub constants_table: *mut Hash,
    pub ce_flags: u32,
    pub backed_enum_table: *mut Hash,
}

/// zend_class_iterator_funcs (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendClassIteratorFuncs<Func> {
    pub zf_new_iterator: *mut Func,
    pub zf_valid: *mut Func,
    pub zf_current: *mut Func,
    pub zf_key: *mut Func,
    pub zf_next: *mut Func,
    pub zf_rewind: *mut Func,
}

/// zend_class_dependency (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendClassDependency<Str, Ce> {
    pub name: *mut Str,
    pub ce: *mut Ce,
}

/// zend_class_arrayaccess_funcs (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendClassArrayAccessFuncs<Func> {
    pub zf_offsetget: *mut Func,
    pub zf_offsetexists: *mut Func,
    pub zf_offsetset: *mut Func,
    pub zf_offsetunset: *mut Func,
}

impl<Obj: Copy, Zv: Copy, Funcs> Copy for ZendObjectIterator<Obj, Zv, Funcs> {}
impl<Obj: Copy, Zv: Copy, Funcs> Clone for ZendObjectIterator<Obj, Zv, Funcs> { fn clone(&self) -> Self { *self } }
impl<Obj, Zv, Hash, Res: Copy> Copy for ZendObjectIteratorFuncs<Obj, Zv, Hash, Res> {}
impl<Obj, Zv, Hash, Res: Copy> Clone for ZendObjectIteratorFuncs<Obj, Zv, Hash, Res> { fn clone(&self) -> Self { *self } }
impl<Type: Copy> Copy for ZendInternalArgInfo<Type> {}
impl<Type: Copy> Clone for ZendInternalArgInfo<Type> { fn clone(&self) -> Self { *self } }
impl<Str> Copy for ZendIniEntry<Str> {}
impl<Str> Clone for ZendIniEntry<Str> { fn clone(&self) -> Self { *self } }
impl<Ce, Str, Err> Copy for ZendInheritanceCacheEntry<Ce, Str, Err> {}
impl<Ce, Str, Err> Clone for ZendInheritanceCacheEntry<Ce, Str, Err> { fn clone(&self) -> Self { *self } }
impl<Handler: Copy, InternalArgInfo, Frameless> Copy for ZendFunctionEntry<Handler, InternalArgInfo, Frameless> {}
impl<Handler: Copy, InternalArgInfo, Frameless> Clone for ZendFunctionEntry<Handler, InternalArgInfo, Frameless> { fn clone(&self) -> Self { *self } }
impl<Zv, Hash> Copy for ZendClassMutableData<Zv, Hash> {}
impl<Zv, Hash> Clone for ZendClassMutableData<Zv, Hash> { fn clone(&self) -> Self { *self } }

const _: () = {
    assert!(core::mem::size_of::<ZendTraitMethodReference<u8>>() == 16);
    assert!(core::mem::size_of::<ZendTraitAlias<u8>>() == 32);
    assert!(core::mem::offset_of!(ZendTraitAlias<u8>, modifiers) == 24);
    assert!(core::mem::size_of::<ZendTraitPrecedence<u8>>() == 32);
    assert!(core::mem::offset_of!(ZendTraitPrecedence<u8>, exclude_class_names) == 24);
    assert!(core::mem::size_of::<ZendSerializeData>() == 0);
    assert!(core::mem::size_of::<ZendUnserializeData>() == 0);
    assert!(core::mem::size_of::<ZendObjectIteratorFuncs<u8, u8, u8, i32>>() == 64);
    assert!(core::mem::size_of::<ZendInternalArgInfo<ZendType>>() == 32);
    assert!(core::mem::offset_of!(ZendInternalArgInfo<ZendType>, default_value) == 24);
    assert!(core::mem::size_of::<ZendIniEntry<u8>>() == 80);
    assert!(core::mem::offset_of!(ZendIniEntry<u8>, def) == 72);
    assert!(core::mem::size_of::<ZendInheritanceCacheEntry<u8, u8, u8>>() == 56);
    assert!(core::mem::offset_of!(ZendInheritanceCacheEntry<u8, u8, u8>, warnings) == 40);
    assert!(core::mem::size_of::<ZendFunctionEntry<usize, u8, u8>>() == 48);
    assert!(core::mem::offset_of!(ZendFunctionEntry<usize, u8, u8>, frameless_function_infos) == 32);
    assert!(core::mem::size_of::<ZendErrorInfo<u8>>() == 24);
    assert!(core::mem::size_of::<ZendClassName<u8>>() == 16);
    assert!(core::mem::size_of::<ZendClassMutableData<u8, u8>>() == 32);
    assert!(core::mem::offset_of!(ZendClassMutableData<u8, u8>, backed_enum_table) == 24);
    assert!(core::mem::size_of::<ZendClassIteratorFuncs<u8>>() == 48);
    assert!(core::mem::size_of::<ZendClassDependency<u8, u8>>() == 16);
    assert!(core::mem::size_of::<ZendClassArrayAccessFuncs<u8>>() == 32);
};

#[cfg(test)]
mod mid_family_layout_tests {
    use super::*;
    #[test]
    fn object_iterator_layout() {
        type Obj = ZendObject<u8, u8, u8, Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>>;
        type Iter = ZendObjectIterator<Obj, Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>, u8>;
        assert_eq!(core::mem::size_of::<Obj>(), 56);
        assert_eq!(core::mem::offset_of!(Iter, data), 56);
        assert_eq!(core::mem::offset_of!(Iter, index), 80);
        assert_eq!(core::mem::size_of::<Iter>(), 88);
    }
}

/// zend_ini_entry_def (zend_ini.h).
#[repr(C)]
pub struct ZendIniEntryDef<IniEntry, Str> {
    pub name: *const core::ffi::c_char,
    pub on_modify: OptRustFn6<*mut IniEntry, *mut Str, *mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void, core::ffi::c_int, core::ffi::c_int>,
    pub mh_arg1: *mut core::ffi::c_void,
    pub mh_arg2: *mut core::ffi::c_void,
    pub mh_arg3: *mut core::ffi::c_void,
    pub value: *const core::ffi::c_char,
    pub displayer: OptRustFn2<*mut IniEntry, core::ffi::c_int, ()>,
    pub value_length: u32,
    pub name_length: u16,
    pub modifiable: u8,
}

/// zend_stack (zend_stack.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendStack {
    pub size: core::ffi::c_int,
    pub top: core::ffi::c_int,
    pub max: core::ffi::c_int,
    pub elements: *mut core::ffi::c_void,
}

/// zend_get_gc_buffer (zend_types.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendGetGcBuffer<Zv> {
    pub cur: *mut Zv,
    pub end: *mut Zv,
    pub start: *mut Zv,
}

/// zend_attribute (zend_attributes.h).
#[repr(C)]
pub struct ZendAttribute<Str, Arg> {
    pub name: *mut Str,
    pub lcname: *mut Str,
    pub validation_error: *mut Str,
    pub flags: u32,
    pub lineno: u32,
    pub offset: u32,
    pub argc: u32,
    pub args: [Arg; 1],
}

/// zend_constant (zend_constants.h).
#[repr(C)]
pub struct ZendConstant<Zv, Str, Hash> {
    pub value: Zv,
    pub name: *mut Str,
    pub filename: *mut Str,
    pub attributes: *mut Hash,
}

impl<IniEntry, Str> Copy for ZendIniEntryDef<IniEntry, Str> {}
impl<IniEntry, Str> Clone for ZendIniEntryDef<IniEntry, Str> { fn clone(&self) -> Self { *self } }
impl<Str, Arg: Copy> Copy for ZendAttribute<Str, Arg> {}
impl<Str, Arg: Copy> Clone for ZendAttribute<Str, Arg> { fn clone(&self) -> Self { *self } }
impl<Zv: Copy, Str, Hash> Copy for ZendConstant<Zv, Str, Hash> {}
impl<Zv: Copy, Str, Hash> Clone for ZendConstant<Zv, Str, Hash> { fn clone(&self) -> Self { *self } }

const _: () = {
    assert!(core::mem::size_of::<ZendIniEntryDef<u8, u8>>() == 64);
    assert!(core::mem::offset_of!(ZendIniEntryDef<u8, u8>, value_length) == 56);
    assert!(core::mem::size_of::<ZendStack>() == 24);
    assert!(core::mem::offset_of!(ZendStack, elements) == 16);
    assert!(core::mem::size_of::<ZendGetGcBuffer<u8>>() == 24);
    assert!(core::mem::offset_of!(ZendAttribute<u8, u8>, args) == 40);
    assert!(core::mem::offset_of!(ZendConstant<Zval<ZendValue<u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>>, u8, u8>, attributes) == 32);
};

/// glibc _IO_FILE (stdio.h), as translated in every TU that
/// mentions FILE. Self-referential chain stays concrete.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IoFile {
    pub _flags: core::ffi::c_int,
    pub _IO_read_ptr: *mut core::ffi::c_char,
    pub _IO_read_end: *mut core::ffi::c_char,
    pub _IO_read_base: *mut core::ffi::c_char,
    pub _IO_write_base: *mut core::ffi::c_char,
    pub _IO_write_ptr: *mut core::ffi::c_char,
    pub _IO_write_end: *mut core::ffi::c_char,
    pub _IO_buf_base: *mut core::ffi::c_char,
    pub _IO_buf_end: *mut core::ffi::c_char,
    pub _IO_save_base: *mut core::ffi::c_char,
    pub _IO_backup_base: *mut core::ffi::c_char,
    pub _IO_save_end: *mut core::ffi::c_char,
    pub _markers: *mut IoMarker,
    pub _chain: *mut IoFile,
    pub _fileno: core::ffi::c_int,
    pub _flags2: core::ffi::c_int,
    pub _old_offset: core::ffi::c_long,
    pub _cur_column: core::ffi::c_ushort,
    pub _vtable_offset: core::ffi::c_schar,
    pub _shortbuf: [core::ffi::c_char; 1],
    pub _lock: *mut core::ffi::c_void,
    pub _offset: core::ffi::c_long,
    pub _codecvt: *mut IoCodecvt,
    pub _wide_data: *mut IoWideData,
    pub _freeres_list: *mut IoFile,
    pub _freeres_buf: *mut core::ffi::c_void,
    pub __pad5: usize,
    pub _mode: core::ffi::c_int,
    pub _unused2: [core::ffi::c_char; 20],
}

/// Opaque glibc _IO_wide_data.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IoWideData {
    _private: [u8; 0],
}

/// Opaque glibc _IO_codecvt.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IoCodecvt {
    _private: [u8; 0],
}

/// Opaque glibc _IO_marker.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct IoMarker {
    _private: [u8; 0],
}

/// struct timespec (time.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Timespec {
    pub tv_sec: core::ffi::c_long,
    pub tv_nsec: core::ffi::c_long,
}

/// __sigset_t (signal.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Sigset {
    pub __val: [core::ffi::c_ulong; 16],
}

/// struct stat (sys/stat.h, x86_64 glibc layout).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Stat {
    pub st_dev: core::ffi::c_ulong,
    pub st_ino: core::ffi::c_ulong,
    pub st_nlink: core::ffi::c_ulong,
    pub st_mode: core::ffi::c_uint,
    pub st_uid: core::ffi::c_uint,
    pub st_gid: core::ffi::c_uint,
    pub __pad0: core::ffi::c_int,
    pub st_rdev: core::ffi::c_ulong,
    pub st_size: core::ffi::c_long,
    pub st_blksize: core::ffi::c_long,
    pub st_blocks: core::ffi::c_long,
    pub st_atim: Timespec,
    pub st_mtim: Timespec,
    pub st_ctim: Timespec,
    pub __glibc_reserved: [core::ffi::c_long; 3],
}

/// __jmp_buf_tag (setjmp.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct JmpBufTag {
    pub __jmpbuf: [core::ffi::c_long; 8],
    pub __mask_was_saved: core::ffi::c_int,
    pub __saved_mask: Sigset,
}

/// zend_atomic_bool (zend_atomic.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendAtomicBool {
    pub value: bool,
}

/// HashTableIterator (zend_hash.h).
#[repr(C)]
pub struct HashTableIterator<Hash> {
    pub ht: *mut Hash,
    pub pos: u32,
    pub next_copy: u32,
}

/// zend_oom_info (zend_globals.h).
#[repr(C)]
pub struct ZendOomInfo<Str> {
    pub state: core::ffi::c_uint,
    pub lineno: u32,
    pub message: *mut Str,
    pub filename: *mut Str,
}

/// zend_lazy_objects_store (zend_lazy_objects.h).
#[repr(C)]
pub struct ZendLazyObjectsStore<Hash> {
    pub infos: Hash,
}

/// zend_strtod_state (zend_strtod.h).
#[repr(C)]
pub struct ZendStrtodState<Bigint> {
    pub freelist: [*mut Bigint; 8],
    pub p5s: *mut Bigint,
    pub result: *mut core::ffi::c_char,
}

/// zend_call_stack (zend_call_stack.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendCallStack {
    pub base: *mut core::ffi::c_void,
    pub max_size: usize,
}

/// zend_objects_store (zend_objects_API.h).
#[repr(C)]
pub struct ZendObjectsStore<Obj> {
    pub object_buckets: *mut *mut Obj,
    pub top: u32,
    pub size: u32,
    pub free_list_head: core::ffi::c_int,
}

/// zend_vm_stack (zend_vm_stack.h); prev is the TU-local
/// `zend_vm_stack` pointer alias, i.e. *mut of this struct.
#[repr(C)]
pub struct ZendVmStack<Zv> {
    pub top: *mut Zv,
    pub end: *mut Zv,
    pub prev: *mut ZendVmStack<Zv>,
}

/// Opaque zend_fiber_context (zend_fiber.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendFiberContext {
    _private: [u8; 0],
}

/// Opaque zend_fiber (zend_fiber.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendFiber {
    _private: [u8; 0],
}

impl<Hash> Copy for HashTableIterator<Hash> {}
impl<Hash> Clone for HashTableIterator<Hash> { fn clone(&self) -> Self { *self } }
impl<Str> Copy for ZendOomInfo<Str> {}
impl<Str> Clone for ZendOomInfo<Str> { fn clone(&self) -> Self { *self } }
impl<Bigint> Copy for ZendStrtodState<Bigint> {}
impl<Bigint> Clone for ZendStrtodState<Bigint> { fn clone(&self) -> Self { *self } }
impl<Obj> Copy for ZendObjectsStore<Obj> {}
impl<Obj> Clone for ZendObjectsStore<Obj> { fn clone(&self) -> Self { *self } }
impl<Zv> Copy for ZendVmStack<Zv> {}
impl<Zv> Clone for ZendVmStack<Zv> { fn clone(&self) -> Self { *self } }
impl<Hash: Copy> Copy for ZendLazyObjectsStore<Hash> {}
impl<Hash: Copy> Clone for ZendLazyObjectsStore<Hash> { fn clone(&self) -> Self { *self } }

const _: () = {
    assert!(core::mem::size_of::<IoFile>() == 216);
    assert!(core::mem::offset_of!(IoFile, _chain) == 104);
    assert!(core::mem::offset_of!(IoFile, _offset) == 144);
    assert!(core::mem::size_of::<Timespec>() == 16);
    assert!(core::mem::size_of::<Sigset>() == 128);
    assert!(core::mem::size_of::<Stat>() == 144);
    assert!(core::mem::offset_of!(Stat, st_atim) == 72);
    assert!(core::mem::size_of::<JmpBufTag>() == 200);
    assert!(core::mem::offset_of!(JmpBufTag, __saved_mask) == 72);
    assert!(core::mem::size_of::<ZendAtomicBool>() == 1);
    assert!(core::mem::size_of::<HashTableIterator<u8>>() == 16);
    assert!(core::mem::size_of::<ZendOomInfo<u8>>() == 24);
    assert!(core::mem::size_of::<ZendStrtodState<u8>>() == 80);
    assert!(core::mem::size_of::<ZendCallStack>() == 16);
    assert!(core::mem::size_of::<ZendObjectsStore<u8>>() == 24);
    assert!(core::mem::size_of::<ZendVmStack<u8>>() == 24);
};

#[cfg(test)]
mod tests_r78 {
    use super::*;
    #[test]
    fn io_libc_executor_small_layout() {
        assert_eq!(core::mem::size_of::<IoFile>(), 216);
        assert_eq!(core::mem::size_of::<Stat>(), 144);
        assert_eq!(core::mem::size_of::<JmpBufTag>(), 200);
        assert_eq!(core::mem::offset_of!(ZendVmStack<u8>, prev), 16);
    }
}

/// zend_executor_globals (zend_globals.h), generic over the
/// TU-local anchor/pointer types. Embedded small types are the
/// shared layout types above.
#[repr(C)]
pub struct ZendExecutorGlobals<Zv, Arr, Hash, Exec, Ce, Obj, Op, Module, Ini, Str, Err, FiberCtx, Fiber, Func, Bigint> {
    pub uninitialized_zval: Zv,
    pub error_zval: Zv,
    pub symtable_cache: [*mut Arr; 32],
    pub symtable_cache_limit: *mut *mut Arr,
    pub symtable_cache_ptr: *mut *mut Arr,
    pub symbol_table: Arr,
    pub included_files: Hash,
    pub bailout: *mut [JmpBufTag; 1],
    pub error_reporting: core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: Zv,
    pub exit_status: core::ffi::c_int,
    pub function_table: *mut Hash,
    pub class_table: *mut Hash,
    pub zend_constants: *mut Hash,
    pub vm_stack_top: *mut Zv,
    pub vm_stack_end: *mut Zv,
    pub vm_stack: *mut ZendVmStack<Zv>,
    pub vm_stack_page_size: usize,
    pub current_execute_data: *mut Exec,
    pub fake_scope: *const Ce,
    pub jit_trace_num: u32,
    pub current_observed_frame: *mut Exec,
    pub ticks_count: core::ffi::c_int,
    pub precision: i64,
    pub persistent_constants_count: u32,
    pub persistent_functions_count: u32,
    pub persistent_classes_count: u32,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: ZendAtomicBool,
    pub timed_out: ZendAtomicBool,
    pub in_autoload: *mut Hash,
    pub hard_timeout: i64,
    pub stack_base: *mut core::ffi::c_void,
    pub stack_limit: *mut core::ffi::c_void,
    pub regular_list: Hash,
    pub persistent_list: Hash,
    pub user_error_handler_error_reporting: core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: Zv,
    pub user_exception_handler: Zv,
    pub user_error_handlers_error_reporting: ZendStack,
    pub user_error_handlers: ZendStack,
    pub user_exception_handlers: ZendStack,
    pub exception_class: *mut Ce,
    pub error_handling: core::ffi::c_uint,
    pub capture_warnings_during_sccp: core::ffi::c_int,
    pub timeout_seconds: i64,
    pub ini_directives: *mut Hash,
    pub modified_ini_directives: *mut Hash,
    pub error_reporting_ini_entry: *mut Ini,
    pub objects_store: ZendObjectsStore<Obj>,
    pub lazy_objects_store: ZendLazyObjectsStore<Hash>,
    pub exception: *mut Obj,
    pub prev_exception: *mut Obj,
    pub opline_before_exception: *const Op,
    pub exception_op: [Op; 3],
    pub current_module: *mut Module,
    pub active: bool,
    pub flags: u8,
    pub assertions: i64,
    pub ht_iterators_count: u32,
    pub ht_iterators_used: u32,
    pub ht_iterators: *mut HashTableIterator<Hash>,
    pub ht_iterators_slots: [HashTableIterator<Hash>; 16],
    pub saved_fpu_cw_ptr: *mut core::ffi::c_void,
    pub trampoline: Func,
    pub call_trampoline_op: Op,
    pub weakrefs: Hash,
    pub exception_string_param_max_len: i64,
    pub get_gc_buffer: ZendGetGcBuffer<Zv>,
    pub main_fiber_context: *mut FiberCtx,
    pub current_fiber_context: *mut FiberCtx,
    pub active_fiber: *mut Fiber,
    pub fiber_stack_size: usize,
    pub record_errors: bool,
    pub num_errors: u32,
    pub errors: *mut *mut Err,
    pub filename_override: *mut Str,
    pub lineno_override: i64,
    pub call_stack: ZendCallStack,
    pub max_allowed_stack_size: i64,
    pub reserved_stack_size: u64,
    pub strtod_state: ZendStrtodState<Bigint>,
    pub reserved: [*mut core::ffi::c_void; 6],
    pub delayed_oom: ZendOomInfo<Str>,
}

impl<Zv: Copy, Arr: Copy, Hash: Copy, Exec, Ce, Obj, Op: Copy, Module, Ini, Str, Err, FiberCtx, Fiber, Func: Copy, Bigint>
    Copy for ZendExecutorGlobals<Zv, Arr, Hash, Exec, Ce, Obj, Op, Module, Ini, Str, Err, FiberCtx, Fiber, Func, Bigint> {}
impl<Zv: Copy, Arr: Copy, Hash: Copy, Exec, Ce, Obj, Op: Copy, Module, Ini, Str, Err, FiberCtx, Fiber, Func: Copy, Bigint>
    Clone for ZendExecutorGlobals<Zv, Arr, Hash, Exec, Ce, Obj, Op, Module, Ini, Str, Err, FiberCtx, Fiber, Func, Bigint> {
    fn clone(&self) -> Self { *self }
}

/// php_stream_statbuf (php_streams.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PhpStreamStatbuf {
    pub sb: Stat,
}

/// php_stream_context (php_streams.h).
#[repr(C)]
pub struct PhpStreamContext<Zv, Res, Ssize> {
    pub notifier: *mut PhpStreamNotifier<Zv, Res, Ssize>,
    pub options: Zv,
    pub res: *mut Res,
}

/// php_stream_notifier (php_streams.h).
#[repr(C)]
pub struct PhpStreamNotifier<Zv, Res, Ssize> {
    pub func: Option<
        unsafe fn(
            *mut PhpStreamContext<Zv, Res, Ssize>,
            core::ffi::c_int,
            core::ffi::c_int,
            *mut core::ffi::c_char,
            core::ffi::c_int,
            usize,
            usize,
            *mut core::ffi::c_void,
        ),
    >,
    pub dtor: OptRustFn1<*mut PhpStreamNotifier<Zv, Res, Ssize>, ()>,
    pub ptr: *mut core::ffi::c_void,
    pub mask: core::ffi::c_int,
    pub progress: usize,
    pub progress_max: usize,
}

/// php_stream_wrapper (php_streams.h).
#[repr(C)]
pub struct PhpStreamWrapper<Zv, Res, Str, Ssize> {
    pub wops: *const PhpStreamWrapperOps<Zv, Res, Str, Ssize>,
    pub abstract_0: *mut core::ffi::c_void,
    pub is_url: core::ffi::c_int,
}

/// php_stream_wrapper_ops (php_streams.h).
#[repr(C)]
pub struct PhpStreamWrapperOps<Zv, Res, Str, Ssize> {
    pub stream_opener: OptRustFn6<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, *const core::ffi::c_char, core::ffi::c_int, *mut *mut Str, *mut PhpStreamContext<Zv, Res, Ssize>, *mut PhpStream<Zv, Res, Str, Ssize>>,
    pub stream_closer: OptRustFn2<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int>,
    pub stream_stat: OptRustFn3<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *mut PhpStream<Zv, Res, Str, Ssize>, *mut PhpStreamStatbuf, core::ffi::c_int>,
    pub url_stat: OptRustFn5<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, core::ffi::c_int, *mut PhpStreamStatbuf, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
    pub dir_opener: OptRustFn6<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, *const core::ffi::c_char, core::ffi::c_int, *mut *mut Str, *mut PhpStreamContext<Zv, Res, Ssize>, *mut PhpStream<Zv, Res, Str, Ssize>>,
    pub label: *const core::ffi::c_char,
    pub unlink: OptRustFn4<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, core::ffi::c_int, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
    pub rename: OptRustFn5<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, *const core::ffi::c_char, core::ffi::c_int, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
    pub stream_mkdir: OptRustFn5<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, core::ffi::c_int, core::ffi::c_int, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
    pub stream_rmdir: OptRustFn4<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, core::ffi::c_int, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
    pub stream_metadata: OptRustFn5<*mut PhpStreamWrapper<Zv, Res, Str, Ssize>, *const core::ffi::c_char, core::ffi::c_int, *mut core::ffi::c_void, *mut PhpStreamContext<Zv, Res, Ssize>, core::ffi::c_int>,
}

/// php_stream_filter_chain (php_streams.h).
#[repr(C)]
pub struct PhpStreamFilterChain<Zv, Res, Str, Ssize> {
    pub head: *mut PhpStreamFilter<Zv, Res, Str, Ssize>,
    pub tail: *mut PhpStreamFilter<Zv, Res, Str, Ssize>,
    pub stream: *mut PhpStream<Zv, Res, Str, Ssize>,
}

/// php_stream_filter (php_streams.h).
#[repr(C)]
pub struct PhpStreamFilter<Zv, Res, Str, Ssize> {
    pub fops: *const PhpStreamFilterOps<Zv, Res, Str, Ssize>,
    pub abstract_0: Zv,
    pub next: *mut PhpStreamFilter<Zv, Res, Str, Ssize>,
    pub prev: *mut PhpStreamFilter<Zv, Res, Str, Ssize>,
    pub is_persistent: core::ffi::c_int,
    pub chain: *mut PhpStreamFilterChain<Zv, Res, Str, Ssize>,
    pub buffer: PhpStreamBucketBrigade,
    pub res: *mut Res,
}

/// php_stream_bucket_brigade (php_streams.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PhpStreamBucketBrigade {
    pub head: *mut PhpStreamBucket,
    pub tail: *mut PhpStreamBucket,
}

/// php_stream_bucket (php_streams.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PhpStreamBucket {
    pub next: *mut PhpStreamBucket,
    pub prev: *mut PhpStreamBucket,
    pub brigade: *mut PhpStreamBucketBrigade,
    pub buf: *mut core::ffi::c_char,
    pub buflen: usize,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: core::ffi::c_int,
}

/// php_stream_filter_ops (php_streams.h).
#[repr(C)]
pub struct PhpStreamFilterOps<Zv, Res, Str, Ssize> {
    pub filter: OptRustFn6<*mut PhpStream<Zv, Res, Str, Ssize>, *mut PhpStreamFilter<Zv, Res, Str, Ssize>, *mut PhpStreamBucketBrigade, *mut PhpStreamBucketBrigade, *mut usize, core::ffi::c_int, core::ffi::c_uint>,
    pub dtor: OptRustFn1<*mut PhpStreamFilter<Zv, Res, Str, Ssize>, ()>,
    pub label: *const core::ffi::c_char,
}

/// php_stream (php_streams.h).
#[repr(C)]
pub struct PhpStream<Zv, Res, Str, Ssize> {
    pub ops: *const PhpStreamOps<Zv, Res, Str, Ssize>,
    pub abstract_0: *mut core::ffi::c_void,
    pub readfilters: PhpStreamFilterChain<Zv, Res, Str, Ssize>,
    pub writefilters: PhpStreamFilterChain<Zv, Res, Str, Ssize>,
    pub wrapper: *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
    pub wrapperthis: *mut core::ffi::c_void,
    pub wrapperdata: Zv,
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
    pub mode: [core::ffi::c_char; 16],
    pub flags: u32,
    pub res: *mut Res,
    pub stdiocast: *mut IoFile,
    pub orig_path: *mut core::ffi::c_char,
    pub ctx: *mut Res,
    pub position: i64,
    pub readbuf: *mut core::ffi::c_uchar,
    pub readbuflen: usize,
    pub readpos: i64,
    pub writepos: i64,
    pub chunk_size: usize,
    pub enclosing_stream: *mut PhpStream<Zv, Res, Str, Ssize>,
}

/// php_stream_ops (php_streams.h).
#[repr(C)]
pub struct PhpStreamOps<Zv, Res, Str, Ssize> {
    pub write: OptRustFn3<*mut PhpStream<Zv, Res, Str, Ssize>, *const core::ffi::c_char, usize, Ssize>,
    pub read: OptRustFn3<*mut PhpStream<Zv, Res, Str, Ssize>, *mut core::ffi::c_char, usize, Ssize>,
    pub close: OptRustFn2<*mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int, core::ffi::c_int>,
    pub flush: OptRustFn1<*mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int>,
    pub label: *const core::ffi::c_char,
    pub seek: OptRustFn4<*mut PhpStream<Zv, Res, Str, Ssize>, i64, core::ffi::c_int, *mut i64, core::ffi::c_int>,
    pub cast: OptRustFn3<*mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int, *mut *mut core::ffi::c_void, core::ffi::c_int>,
    pub stat: OptRustFn2<*mut PhpStream<Zv, Res, Str, Ssize>, *mut PhpStreamStatbuf, core::ffi::c_int>,
    pub set_option: OptRustFn4<*mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int, core::ffi::c_int, *mut core::ffi::c_void, core::ffi::c_int>,
}

/// zend_llist_element (zend_llist.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendLlistElement {
    pub next: *mut ZendLlistElement,
    pub prev: *mut ZendLlistElement,
    pub data: [core::ffi::c_char; 1],
}

/// zend_llist (zend_llist.h).
#[repr(C)]
pub struct ZendLlist {
    pub head: *mut ZendLlistElement,
    pub tail: *mut ZendLlistElement,
    pub count: usize,
    pub size: usize,
    pub dtor: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub persistent: core::ffi::c_uchar,
    pub traverse_ptr: *mut ZendLlistElement,
}

/// zend_fcall_info_cache (zend_API.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendFcallInfoCache<Func, Ce, Obj> {
    pub function_handler: *mut Func,
    pub calling_scope: *mut Ce,
    pub called_scope: *mut Ce,
    pub object: *mut Obj,
    pub closure: *mut Obj,
}

/// zend_arena (zend_arena.h); prev is the TU-local
/// `zend_arena` pointer alias, i.e. *mut of this struct.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendArena {
    pub ptr: *mut core::ffi::c_char,
    pub end: *mut core::ffi::c_char,
    pub prev: *mut ZendArena,
}

impl<Zv: Copy, Res, Ssize> Copy for PhpStreamContext<Zv, Res, Ssize> {}
impl<Zv: Copy, Res, Ssize> Clone for PhpStreamContext<Zv, Res, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Ssize> Copy for PhpStreamNotifier<Zv, Res, Ssize> {}
impl<Zv, Res, Ssize> Clone for PhpStreamNotifier<Zv, Res, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Str, Ssize> Copy for PhpStreamWrapper<Zv, Res, Str, Ssize> {}
impl<Zv, Res, Str, Ssize> Clone for PhpStreamWrapper<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Str, Ssize> Copy for PhpStreamWrapperOps<Zv, Res, Str, Ssize> {}
impl<Zv, Res, Str, Ssize> Clone for PhpStreamWrapperOps<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Str, Ssize> Copy for PhpStreamFilterChain<Zv, Res, Str, Ssize> {}
impl<Zv, Res, Str, Ssize> Clone for PhpStreamFilterChain<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv: Copy, Res, Str, Ssize> Copy for PhpStreamFilter<Zv, Res, Str, Ssize> {}
impl<Zv: Copy, Res, Str, Ssize> Clone for PhpStreamFilter<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Str, Ssize> Copy for PhpStreamFilterOps<Zv, Res, Str, Ssize> {}
impl<Zv, Res, Str, Ssize> Clone for PhpStreamFilterOps<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv: Copy, Res, Str, Ssize> Copy for PhpStream<Zv, Res, Str, Ssize> {}
impl<Zv: Copy, Res, Str, Ssize> Clone for PhpStream<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl<Zv, Res, Str, Ssize> Copy for PhpStreamOps<Zv, Res, Str, Ssize> {}
impl<Zv, Res, Str, Ssize> Clone for PhpStreamOps<Zv, Res, Str, Ssize> { fn clone(&self) -> Self { *self } }
impl Copy for ZendLlist {}
impl Clone for ZendLlist { fn clone(&self) -> Self { *self } }

const _: () = {
    assert!(core::mem::size_of::<PhpStreamStatbuf>() == 144);
    assert!(core::mem::size_of::<PhpStreamContext<u8, u8, isize>>() == 24);
    assert!(core::mem::size_of::<PhpStreamNotifier<u8, u8, isize>>() == 48);
    assert!(core::mem::size_of::<PhpStreamWrapper<u8, u8, u8, isize>>() == 24);
    assert!(core::mem::size_of::<PhpStreamWrapperOps<u8, u8, u8, isize>>() == 88);
    assert!(core::mem::size_of::<PhpStreamFilterChain<u8, u8, u8, isize>>() == 24);
    assert!(core::mem::size_of::<PhpStreamBucket>() == 48);
    assert!(core::mem::size_of::<PhpStreamBucketBrigade>() == 16);
    assert!(core::mem::size_of::<PhpStreamFilterOps<u8, u8, u8, isize>>() == 24);
    assert!(core::mem::size_of::<PhpStreamOps<u8, u8, u8, isize>>() == 72);
    assert!(core::mem::size_of::<ZendLlistElement>() == 24);
    assert!(core::mem::size_of::<ZendLlist>() == 56);
    assert!(core::mem::size_of::<ZendFcallInfoCache<u8, u8, u8>>() == 40);
    assert!(core::mem::size_of::<ZendArena>() == 24);
};

#[cfg(test)]
mod tests_r78b2 {
    use super::*;
    #[test]
    fn stream_llist_layout() {
        assert_eq!(core::mem::size_of::<PhpStreamWrapperOps<u8, u8, u8, isize>>(), 88);
        assert_eq!(core::mem::size_of::<ZendLlist>(), 56);
        assert_eq!(core::mem::offset_of!(PhpStream<[u64; 2], u8, u8, isize>, enclosing_stream), 200);
    }
}

impl<Zv, Res, Str, Ssize> PhpStream<Zv, Res, Str, Ssize> {
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub const fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub const fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value as u16 & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}

/// Opaque zend_strtod_bigint (zend_strtod.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendStrtodBigint {
    _private: [u8; 0],
}

/// smart_str (php_smart_str.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SmartStr<Str> {
    pub s: *mut Str,
    pub a: usize,
}

/// zend_ast (zend_ast.h); child points at this same layout.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendAst {
    pub kind: u16,
    pub attr: u16,
    pub lineno: u32,
    pub child: [*mut ZendAst; 1],
}

/// zend_fcall_info (zend_API.h).
#[repr(C)]
pub struct ZendFcallInfo<Zv, Obj, Hash> {
    pub size: usize,
    pub function_name: Zv,
    pub retval: *mut Zv,
    pub params: *mut Zv,
    pub object: *mut Obj,
    pub param_count: u32,
    pub named_params: *mut Hash,
}

/// Opaque zend_encoding (zend_multibyte.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendEncoding {
    _private: [u8; 0],
}

/// zend_declarables (zend_compile.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendDeclarables {
    pub ticks: i64,
}

/// zend_file_context (zend_compile.h).
#[repr(C)]
pub struct ZendFileContext<Str, Hash> {
    pub declarables: ZendDeclarables,
    pub current_namespace: *mut Str,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut Hash,
    pub imports_function: *mut Hash,
    pub imports_const: *mut Hash,
    pub seen_symbols: Hash,
}

/// zend_brk_cont_element (zend_compile.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendBrkContElement {
    pub start: core::ffi::c_int,
    pub cont: core::ffi::c_int,
    pub brk: core::ffi::c_int,
    pub parent: core::ffi::c_int,
    pub is_switch: bool,
}

/// zend_oparray_context (zend_compile.h).
#[repr(C)]
pub struct ZendOparrayContext<OpArray, Hash, Str> {
    pub prev: *mut ZendOparrayContext<OpArray, Hash, Str>,
    pub op_array: *mut OpArray,
    pub opcodes_size: u32,
    pub vars_size: core::ffi::c_int,
    pub literals_size: core::ffi::c_int,
    pub fast_call_var: u32,
    pub try_catch_offset: u32,
    pub current_brk_cont: core::ffi::c_int,
    pub last_brk_cont: core::ffi::c_int,
    pub brk_cont_array: *mut ZendBrkContElement,
    pub labels: *mut Hash,
    pub active_property_info_name: *mut Str,
    pub active_property_hook_kind: core::ffi::c_uint,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}

/// zend_compiler_globals (zend_globals.h).
#[repr(C)]
pub struct ZendCompilerGlobals<Ce, Str, OpArray, Hash, IniParserParam> {
    pub loop_var_stack: ZendStack,
    pub active_class_entry: *mut Ce,
    pub compiled_filename: *mut Str,
    pub zend_lineno: core::ffi::c_int,
    pub active_op_array: *mut OpArray,
    pub function_table: *mut Hash,
    pub class_table: *mut Hash,
    pub auto_globals: *mut Hash,
    pub parse_error: u8,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: ZendLlist,
    pub ini_parser_param: *mut IniParserParam,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut Str,
    pub extra_fn_flags: u32,
    pub compiler_options: u32,
    pub context: ZendOparrayContext<OpArray, Hash, Str>,
    pub file_context: ZendFileContext<Str, Hash>,
    pub arena: *mut ZendArena,
    pub interned_strings: Hash,
    pub script_encoding_list: *mut *const ZendEncoding,
    pub script_encoding_list_size: usize,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut ZendAst,
    pub ast_arena: *mut ZendArena,
    pub delayed_oplines_stack: ZendStack,
    pub memoized_exprs: *mut Hash,
    pub memoize_mode: core::ffi::c_uint,
    pub map_ptr_real_base: *mut core::ffi::c_void,
    pub map_ptr_base: *mut core::ffi::c_void,
    pub map_ptr_size: usize,
    pub map_ptr_last: usize,
    pub delayed_variance_obligations: *mut Hash,
    pub delayed_autoloads: *mut Hash,
    pub unlinked_uses: *mut Hash,
    pub current_linking_class: *mut Ce,
    pub rtd_key_counter: u32,
    pub internal_run_time_cache: *mut core::ffi::c_void,
    pub internal_run_time_cache_size: u32,
    pub short_circuiting_opnums: ZendStack,
}

impl<Zv: Copy, Obj, Hash> Copy for ZendFcallInfo<Zv, Obj, Hash> {}
impl<Zv: Copy, Obj, Hash> Clone for ZendFcallInfo<Zv, Obj, Hash> { fn clone(&self) -> Self { *self } }
impl<Str, Hash: Copy> Copy for ZendFileContext<Str, Hash> {}
impl<Str, Hash: Copy> Clone for ZendFileContext<Str, Hash> { fn clone(&self) -> Self { *self } }
impl<OpArray, Hash, Str> Copy for ZendOparrayContext<OpArray, Hash, Str> {}
impl<OpArray, Hash, Str> Clone for ZendOparrayContext<OpArray, Hash, Str> { fn clone(&self) -> Self { *self } }
impl<Ce, Str, OpArray, Hash: Copy, IniParserParam> Copy for ZendCompilerGlobals<Ce, Str, OpArray, Hash, IniParserParam> {}
impl<Ce, Str, OpArray, Hash: Copy, IniParserParam> Clone for ZendCompilerGlobals<Ce, Str, OpArray, Hash, IniParserParam> {
    fn clone(&self) -> Self { *self }
}

const _: () = {
    assert!(core::mem::size_of::<SmartStr<u8>>() == 16);
    assert!(core::mem::size_of::<ZendAst>() == 16);
    assert!(core::mem::offset_of!(ZendAst, child) == 8);
    assert!(core::mem::size_of::<ZendDeclarables>() == 8);
    assert!(core::mem::size_of::<ZendBrkContElement>() == 20);
    assert!(core::mem::size_of::<ZendOparrayContext<u8, u8, u8>>() == 80);
};

#[cfg(test)]
mod tests_r78b3 {
    use super::*;
    #[test]
    fn compiler_globals_layout() {
        assert_eq!(core::mem::size_of::<ZendAst>(), 16);
        assert_eq!(core::mem::size_of::<ZendOparrayContext<u8, u8, u8>>(), 80);
        assert_eq!(core::mem::offset_of!(ZendCompilerGlobals<u8, u8, u8, [u64; 7], u8>, context), 176);
    }
}

// ---- Round 78 batch 5: core globals / ini / generator / timeval ----

/// struct timeval (sys/time.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

/// arg_separators (main/php_globals.h).
#[repr(C)]
pub struct ArgSeparators<Str> {
    pub output: *mut Str,
    pub input: *mut Str,
}
impl<Str> Copy for ArgSeparators<Str> {}
impl<Str> Clone for ArgSeparators<Str> {
    fn clone(&self) -> Self { *self }
}

/// php_core_globals (main/php_globals.h). `arg_separator` and
/// `tick_functions` are embedded shared-layout types.
#[repr(C)]
pub struct PhpCoreGlobals<Str, Hash, Zv> {
    pub output_buffering: i64,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: u8,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut core::ffi::c_char,
    pub unserialize_callback_func: *mut core::ffi::c_char,
    pub serialize_precision: i64,
    pub memory_limit: i64,
    pub max_memory_limit: i64,
    pub max_input_time: i64,
    pub error_log: *mut core::ffi::c_char,
    pub doc_root: *mut core::ffi::c_char,
    pub user_dir: *mut core::ffi::c_char,
    pub include_path: *mut core::ffi::c_char,
    pub open_basedir: *mut core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut core::ffi::c_char,
    pub php_binary: *mut core::ffi::c_char,
    pub sys_temp_dir: *mut core::ffi::c_char,
    pub upload_tmp_dir: *mut core::ffi::c_char,
    pub upload_max_filesize: i64,
    pub error_append_string: *mut core::ffi::c_char,
    pub error_prepend_string: *mut core::ffi::c_char,
    pub auto_prepend_file: *mut core::ffi::c_char,
    pub auto_append_file: *mut core::ffi::c_char,
    pub input_encoding: *mut core::ffi::c_char,
    pub internal_encoding: *mut core::ffi::c_char,
    pub output_encoding: *mut core::ffi::c_char,
    pub arg_separator: ArgSeparators<Str>,
    pub variables_order: *mut core::ffi::c_char,
    pub rfc1867_protected_variables: Hash,
    pub connection_status: core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: core::ffi::c_uchar,
    pub tick_functions: ZendLlist,
    pub http_globals: [Zv; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut core::ffi::c_char,
    pub docref_ext: *mut core::ffi::c_char,
    pub xmlrpc_error_number: i64,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: core::ffi::c_int,
    pub last_error_lineno: core::ffi::c_int,
    pub last_error_message: *mut Str,
    pub last_error_file: *mut Str,
    pub php_sys_temp_dir: *mut core::ffi::c_char,
    pub max_input_nesting_level: i64,
    pub max_input_vars: i64,
    pub user_ini_filename: *mut core::ffi::c_char,
    pub user_ini_cache_ttl: i64,
    pub request_order: *mut core::ffi::c_char,
    pub mail_log: *mut core::ffi::c_char,
    pub mail_cr_lf_mode: *mut Str,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: i64,
    pub syslog_ident: *mut core::ffi::c_char,
    pub syslog_filter: i64,
    pub error_log_mode: i64,
}
impl<Str, Hash: Copy, Zv: Copy> Copy for PhpCoreGlobals<Str, Hash, Zv> {}
impl<Str, Hash: Copy, Zv: Copy> Clone for PhpCoreGlobals<Str, Hash, Zv> {
    fn clone(&self) -> Self { *self }
}

/// zend_attribute_arg (Zend/zend_attributes.h).
#[repr(C)]
pub struct ZendAttributeArg<Str, Zv> {
    pub name: *mut Str,
    pub value: Zv,
}
impl<Str, Zv: Copy> Copy for ZendAttributeArg<Str, Zv> {}
impl<Str, Zv: Copy> Clone for ZendAttributeArg<Str, Zv> {
    fn clone(&self) -> Self { *self }
}

/// zend_ini_parser_param (Zend/zend_ini.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendIniParserParam<Zv> {
    pub ini_parser_cb: Option<
        unsafe extern "C" fn(
            *mut Zv,
            *mut Zv,
            *mut Zv,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ),
    >,
    pub arg: *mut core::ffi::c_void,
}

/// zend_generator node child union.
#[repr(C)]
pub union ZendGeneratorNodeChild<Hash, Gen> {
    pub ht: *mut Hash,
    pub single: *mut Gen,
}
impl<Hash, Gen> Copy for ZendGeneratorNodeChild<Hash, Gen> {}
impl<Hash, Gen> Clone for ZendGeneratorNodeChild<Hash, Gen> {
    fn clone(&self) -> Self { *self }
}

/// zend_generator node ptr union.
#[repr(C)]
pub union ZendGeneratorNodePtr<Gen> {
    pub leaf: *mut Gen,
    pub root: *mut Gen,
}
impl<Gen> Copy for ZendGeneratorNodePtr<Gen> {}
impl<Gen> Clone for ZendGeneratorNodePtr<Gen> {
    fn clone(&self) -> Self { *self }
}

/// zend_generator_node (Zend/zend_generators.h).
#[repr(C)]
pub struct ZendGeneratorNode<Hash, Gen> {
    pub parent: *mut Gen,
    pub children: u32,
    pub child: ZendGeneratorNodeChild<Hash, Gen>,
    pub ptr: ZendGeneratorNodePtr<Gen>,
}
impl<Hash, Gen> Copy for ZendGeneratorNode<Hash, Gen> {}
impl<Hash, Gen> Clone for ZendGeneratorNode<Hash, Gen> {
    fn clone(&self) -> Self { *self }
}

/// zend_generator (Zend/zend_generators.h); `node` embeds the
/// shared node type instantiated with Self.
#[repr(C)]
pub struct ZendGenerator<Obj, ExecData, Zv, Func, Hash> {
    pub std: Obj,
    pub execute_data: *mut ExecData,
    pub frozen_call_stack: *mut ExecData,
    pub value: Zv,
    pub key: Zv,
    pub retval: Zv,
    pub send_target: *mut Zv,
    pub largest_used_integer_key: i64,
    pub values: Zv,
    pub node: ZendGeneratorNode<Hash, ZendGenerator<Obj, ExecData, Zv, Func, Hash>>,
    pub execute_fake: ExecData,
    pub func: *mut Func,
    pub flags: u8,
}
impl<Obj: Copy, ExecData: Copy, Zv: Copy, Func, Hash> Copy for ZendGenerator<Obj, ExecData, Zv, Func, Hash> {}
impl<Obj: Copy, ExecData: Copy, Zv: Copy, Func, Hash> Clone for ZendGenerator<Obj, ExecData, Zv, Func, Hash> {
    fn clone(&self) -> Self { *self }
}

const _: () = {
    assert!(core::mem::size_of::<Timeval>() == 16);
    assert!(core::mem::size_of::<ZendIniParserParam<u8>>() == 16);
    assert!(core::mem::size_of::<ZendGeneratorNode<u8, u8>>() == 32);
    assert!(core::mem::offset_of!(ZendGeneratorNode<u8, u8>, child) == 16);
};

#[cfg(test)]
mod tests_r78b5 {
    use super::*;
    #[test]
    fn core_globals_generator_layout() {
        assert_eq!(core::mem::size_of::<Timeval>(), 16);
        assert_eq!(core::mem::offset_of!(PhpCoreGlobals<u8, [u64; 7], [u64; 2]>, arg_separator), 208);
        assert_eq!(core::mem::size_of::<ZendGeneratorNode<u8, u8>>(), 32);
    }
}

/// sapi_headers_struct (main/SAPI.h).
#[repr(C)]
pub struct SapiHeaders<Llist> {
    pub headers: Llist,
    pub http_response_code: core::ffi::c_int,
    pub send_default_content_type: core::ffi::c_uchar,
    pub mimetype: *mut core::ffi::c_char,
    pub http_status_line: *mut core::ffi::c_char,
}
impl<Llist: Copy> Copy for SapiHeaders<Llist> {}
impl<Llist: Copy> Clone for SapiHeaders<Llist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sapi_post_entry (main/SAPI.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SapiPostEntry {
    pub content_type: *mut core::ffi::c_char,
    pub content_type_len: u32,
    pub post_reader: OptRustFn0<()>,
    pub post_handler: OptRustFn2<*mut core::ffi::c_char, *mut core::ffi::c_void, ()>,
}

/// sapi_request_info (main/SAPI.h).
#[repr(C)]
pub struct SapiRequestInfo<Stream, PostEntry> {
    pub request_method: *const core::ffi::c_char,
    pub query_string: *mut core::ffi::c_char,
    pub cookie_data: *mut core::ffi::c_char,
    pub content_length: i64,
    pub path_translated: *mut core::ffi::c_char,
    pub request_uri: *mut core::ffi::c_char,
    pub request_body: *mut Stream,
    pub content_type: *const core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut PostEntry,
    pub content_type_dup: *mut core::ffi::c_char,
    pub auth_user: *mut core::ffi::c_char,
    pub auth_password: *mut core::ffi::c_char,
    pub auth_digest: *mut core::ffi::c_char,
    pub argv0: *mut core::ffi::c_char,
    pub current_user: *mut core::ffi::c_char,
    pub current_user_length: core::ffi::c_int,
    pub argc: core::ffi::c_int,
    pub argv: *mut *mut core::ffi::c_char,
    pub proto_num: core::ffi::c_int,
}
impl<Stream, PostEntry> Copy for SapiRequestInfo<Stream, PostEntry> {}
impl<Stream, PostEntry> Clone for SapiRequestInfo<Stream, PostEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sapi_request_parse_body_context (main/SAPI.h).
#[repr(C)]
pub struct SapiRequestParseBodyContext<OptionCache> {
    pub throw_exceptions: bool,
    pub options_cache: [OptionCache; 5],
}
impl<OptionCache: Copy> Copy for SapiRequestParseBodyContext<OptionCache> {}
impl<OptionCache: Copy> Clone for SapiRequestParseBodyContext<OptionCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sapi_globals_struct (main/SAPI.h).
#[repr(C)]
pub struct SapiGlobals<RequestInfo, Headers, StatT, HashTable, Zval, FciCache, ParseBodyContext> {
    pub server_context: *mut core::ffi::c_void,
    pub request_info: RequestInfo,
    pub sapi_headers: Headers,
    pub read_post_bytes: i64,
    pub post_read: core::ffi::c_uchar,
    pub headers_sent: core::ffi::c_uchar,
    pub global_stat: StatT,
    pub default_mimetype: *mut core::ffi::c_char,
    pub default_charset: *mut core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: i64,
    pub options: core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: Zval,
    pub fci_cache: FciCache,
    pub request_parse_body_context: ParseBodyContext,
}
impl<RequestInfo: Copy, Headers: Copy, StatT: Copy, HashTable: Copy, Zval: Copy, FciCache: Copy, ParseBodyContext: Copy>
    Copy for SapiGlobals<RequestInfo, Headers, StatT, HashTable, Zval, FciCache, ParseBodyContext>
{
}
impl<RequestInfo: Copy, Headers: Copy, StatT: Copy, HashTable: Copy, Zval: Copy, FciCache: Copy, ParseBodyContext: Copy>
    Clone for SapiGlobals<RequestInfo, Headers, StatT, HashTable, Zval, FciCache, ParseBodyContext>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_class_constant (Zend/zend_types.h).
#[repr(C)]
pub struct ZendClassConstant<Zval, Str, HashTable, Ce, Type> {
    pub value: Zval,
    pub doc_comment: *mut Str,
    pub attributes: *mut HashTable,
    pub ce: *mut Ce,
    pub type_0: Type,
}
impl<Zval: Copy, Str, HashTable, Ce, Type: Copy> Copy
    for ZendClassConstant<Zval, Str, HashTable, Ce, Type>
{
}
impl<Zval: Copy, Str, HashTable, Ce, Type: Copy> Clone
    for ZendClassConstant<Zval, Str, HashTable, Ce, Type>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_stream (Zend/zend_stream.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ZendStream {
    pub handle: *mut core::ffi::c_void,
    pub isatty: core::ffi::c_int,
    pub reader: OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_char, usize, isize>,
    pub fsizer: OptRustFn1<*mut core::ffi::c_void, usize>,
    pub closer: OptRustFn1<*mut core::ffi::c_void, ()>,
}

/// _zend_file_handle (Zend/zend_types.h).
#[repr(C)]
pub struct ZendFileHandle<Handle, Str> {
    pub handle: Handle,
    pub filename: *mut Str,
    pub opened_path: *mut Str,
    pub type_0: u8,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut core::ffi::c_char,
    pub len: usize,
}
impl<Handle: Copy, Str> Copy for ZendFileHandle<Handle, Str> {}
impl<Handle: Copy, Str> Clone for ZendFileHandle<Handle, Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_str (xdebug src/lib/str.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XdebugStr {
    pub l: usize,
    pub a: usize,
    pub d: *mut core::ffi::c_char,
    pub rc: usize,
    pub is_static: bool,
}

/// _xdebug_llist_element (xdebug src/lib/llist.h).
#[repr(C)]
pub struct XdebugLlistElement {
    pub ptr: *mut core::ffi::c_void,
    pub prev: *mut Self,
    pub next: *mut Self,
}
impl Copy for XdebugLlistElement {}
impl Clone for XdebugLlistElement {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_llist (xdebug src/lib/llist.h).
#[repr(C)]
pub struct XdebugLlist<Element> {
    pub head: *mut Element,
    pub tail: *mut Element,
    pub dtor: OptRustFn2<*mut core::ffi::c_void, *mut core::ffi::c_void, ()>,
    pub size: usize,
}
impl<Element> Copy for XdebugLlist<Element> {}
impl<Element> Clone for XdebugLlist<Element> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_hash (xdebug src/lib/hash.h).
#[repr(C)]
pub struct XdebugHash<Llist> {
    pub table: *mut *mut Llist,
    pub dtor: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub sorter: OptRustFn2<*const core::ffi::c_void, *const core::ffi::c_void, core::ffi::c_int>,
    pub slots: core::ffi::c_int,
    pub size: usize,
}
impl<Llist> Copy for XdebugHash<Llist> {}
impl<Llist> Clone for XdebugHash<Llist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// __va_list_tag (System V AMD64 va_list).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct VaListTag {
    pub gp_offset: core::ffi::c_uint,
    pub fp_offset: core::ffi::c_uint,
    pub overflow_arg_area: *mut core::ffi::c_void,
    pub reg_save_area: *mut core::ffi::c_void,
}

const _: () = {
    assert!(core::mem::size_of::<SapiHeaders<ZendLlist>>() == 80);
    assert!(core::mem::size_of::<SapiPostEntry>() == 32);
    assert!(core::mem::size_of::<SapiRequestInfo<u8, u8>>() == 152);
    assert!(core::mem::offset_of!(SapiRequestInfo<u8, u8>, post_entry) == 72);
    assert!(core::mem::size_of::<ZendStream>() == 40);
    assert!(core::mem::size_of::<XdebugStr>() == 40);
    assert!(core::mem::size_of::<XdebugLlistElement>() == 24);
    assert!(core::mem::size_of::<XdebugLlist<u8>>() == 32);
    assert!(core::mem::size_of::<XdebugHash<u8>>() == 40);
    assert!(core::mem::size_of::<VaListTag>() == 24);
};

/// _dom_object (ext/dom/php_dom.h).
#[repr(C)]
pub struct DomObject<RefObj, HashTable, Object> {
    pub ptr: *mut core::ffi::c_void,
    pub document: *mut RefObj,
    pub prop_handler: *mut HashTable,
    pub std: Object,
}
impl<RefObj, HashTable, Object: Copy> Copy for DomObject<RefObj, HashTable, Object> {}
impl<RefObj, HashTable, Object: Copy> Clone for DomObject<RefObj, HashTable, Object> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_vector (xdebug src/lib/vector.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XdebugVector {
    pub capacity: usize,
    pub count: usize,
    pub element_size: usize,
    pub data: *mut core::ffi::c_void,
    pub dtor: OptRustFn1<*mut core::ffi::c_void, ()>,
}

/// xdebug_path_maps (xdebug src/lib/maps.h).
#[repr(C)]
pub struct XdebugPathMaps<Hash> {
    pub remote_to_local_map: *mut Hash,
    pub local_to_remote_map: *mut Hash,
}
impl<Hash> Copy for XdebugPathMaps<Hash> {}
impl<Hash> Clone for XdebugPathMaps<Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_set (xdebug src/lib/set.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XdebugSet {
    pub size: core::ffi::c_uint,
    pub setinfo: *mut core::ffi::c_uchar,
}

/// _xdebug_brk_info (xdebug src/debugger/debugger.h).
#[repr(C)]
pub struct XdebugBrkInfo<Str> {
    pub id: core::ffi::c_int,
    pub brk_type: core::ffi::c_int,
    pub resolved: core::ffi::c_int,
    pub classname: *mut core::ffi::c_char,
    pub functionname: *mut core::ffi::c_char,
    pub exceptionname: *mut core::ffi::c_char,
    pub function_break_type: core::ffi::c_int,
    pub filename: *mut Str,
    pub original_lineno: core::ffi::c_int,
    pub resolved_lineno: core::ffi::c_int,
    pub condition: *mut core::ffi::c_char,
    pub disabled: core::ffi::c_int,
    pub temporary: core::ffi::c_int,
    pub hit_count: core::ffi::c_int,
    pub hit_value: core::ffi::c_int,
    pub hit_condition: core::ffi::c_int,
}
impl<Str> Copy for XdebugBrkInfo<Str> {}
impl<Str> Clone for XdebugBrkInfo<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// gzFile_s (zlib gzlib.c).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct GzFile {
    pub have: core::ffi::c_uint,
    pub next: *mut core::ffi::c_uchar,
    pub pos: i64,
}

/// sigval (signal.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub union Sigval {
    pub sival_int: core::ffi::c_int,
    pub sival_ptr: *mut core::ffi::c_void,
}

/// siginfo_t (signal.h).
#[repr(C)]
pub struct Siginfo<Sifields> {
    pub si_signo: core::ffi::c_int,
    pub si_errno: core::ffi::c_int,
    pub si_code: core::ffi::c_int,
    pub __pad0: core::ffi::c_int,
    pub _sifields: Sifields,
}
impl<Sifields: Copy> Copy for Siginfo<Sifields> {}
impl<Sifields: Copy> Clone for Siginfo<Sifields> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sapi_header_struct (main/SAPI.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct SapiHeader {
    pub header: *mut core::ffi::c_char,
    pub header_len: usize,
}

/// hostent (netdb.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Hostent {
    pub h_name: *mut core::ffi::c_char,
    pub h_aliases: *mut *mut core::ffi::c_char,
    pub h_addrtype: core::ffi::c_int,
    pub h_length: core::ffi::c_int,
    pub h_addr_list: *mut *mut core::ffi::c_char,
}

/// _fd_buf (ext/standard/file.h).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FdBuf {
    pub buffer: *mut core::ffi::c_char,
    pub buffer_size: core::ffi::c_int,
}

const _: () = {
    assert!(core::mem::size_of::<XdebugVector>() == 40);
    assert!(core::mem::size_of::<XdebugPathMaps<u8>>() == 16);
    assert!(core::mem::size_of::<XdebugSet>() == 16);
    assert!(core::mem::size_of::<XdebugBrkInfo<u8>>() == 96);
    assert!(core::mem::size_of::<GzFile>() == 24);
    assert!(core::mem::size_of::<Sigval>() == 8);
    assert!(core::mem::size_of::<SapiHeader>() == 16);
    assert!(core::mem::size_of::<Hostent>() == 32);
    assert!(core::mem::size_of::<FdBuf>() == 16);
};
/// _xdebug_nanotime_context (shared layout, round 80).
#[repr(C)]
pub struct XdebugNanotimeContext {
    pub start_abs: u64,
    pub last_abs: u64,
    pub start_rel: u64,
    pub last_rel: u64,
    pub use_rel_time: core::ffi::c_int,
}
impl Copy for XdebugNanotimeContext {}
impl Clone for XdebugNanotimeContext {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_base_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugBaseGlobals<Str, XHash, Llist> {
    pub stack: *mut XdebugVector,
    pub fiber_stacks: *mut XHash,
    pub nanotime_context: XdebugNanotimeContext,
    pub start_nanotime: u64,
    pub working_tsc_clock: core::ffi::c_uint,
    pub prev_memory: core::ffi::c_uint,
    pub output_is_tty: core::ffi::c_int,
    pub in_debug_info: bool,
    pub error_reporting_override: i64,
    pub error_reporting_overridden: bool,
    pub function_count: core::ffi::c_uint,
    pub last_eval_statement: *mut Str,
    pub last_exception_trace: *mut core::ffi::c_char,
    pub in_execution: bool,
    pub in_var_serialisation: bool,
    pub private_tmp: *mut core::ffi::c_char,
    pub control_socket_path: *mut core::ffi::c_char,
    pub control_socket_last_trigger: i64,
    pub control_socket_fd: core::ffi::c_int,
    pub filter_type_code_coverage: i64,
    pub filter_type_stack: i64,
    pub filter_type_tracing: i64,
    pub filters_code_coverage: *mut Llist,
    pub filters_stack: *mut Llist,
    pub filters_tracing: *mut Llist,
    pub php_version_compile_time: *const core::ffi::c_char,
    pub php_version_run_time: *const core::ffi::c_char,
}
impl<Str, XHash, Llist: Copy> Copy for XdebugBaseGlobals<Str, XHash, Llist> {}
impl<Str, XHash, Llist: Copy> Clone for XdebugBaseGlobals<Str, XHash, Llist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_base_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugBaseSettings {
    pub control_socket_granularity: core::ffi::c_int,
    pub control_socket_threshold_ms: i64,
    pub max_nesting_level: i64,
}
impl Copy for XdebugBaseSettings {}
impl Clone for XdebugBaseSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_path (shared layout, round 80).
#[repr(C)]
pub struct XdebugPath {
    pub elements_count: core::ffi::c_uint,
    pub elements_size: core::ffi::c_uint,
    pub elements: *mut core::ffi::c_uint,
    pub hit: core::ffi::c_uchar,
}
impl Copy for XdebugPath {}
impl Clone for XdebugPath {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_path_info (shared layout, round 80).
#[repr(C)]
pub struct XdebugPathInfo<XHash, XPath> {
    pub paths_count: core::ffi::c_uint,
    pub paths_size: core::ffi::c_uint,
    pub paths: *mut *mut XPath,
    pub path_hash: *mut XHash,
}
impl<XHash, XPath> Copy for XdebugPathInfo<XHash, XPath> {}
impl<XHash, XPath> Clone for XdebugPathInfo<XHash, XPath> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_var_name (shared layout, round 80).
#[repr(C)]
pub struct XdebugVarName<Str, Zv> {
    pub name: *mut Str,
    pub data: Zv,
    pub is_variadic: core::ffi::c_int,
}
impl<Str, Zv: Copy> Copy for XdebugVarName<Str, Zv> {}
impl<Str, Zv: Copy> Clone for XdebugVarName<Str, Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_func (shared layout, round 80).
#[repr(C)]
pub struct XdebugFunc<Str> {
    pub object_class: *mut Str,
    pub scope_class: *mut Str,
    pub function: *mut Str,
    pub include_filename: *mut Str,
    pub type_0: core::ffi::c_int,
    pub internal: core::ffi::c_int,
}
impl<Str> Copy for XdebugFunc<Str> {}
impl<Str> Clone for XdebugFunc<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_profile (shared layout, round 80).
#[repr(C)]
pub struct XdebugProfile<Llist> {
    pub nanotime: u64,
    pub nanotime_mark: u64,
    pub memory: core::ffi::c_long,
    pub mem_mark: core::ffi::c_long,
    pub call_list: *mut Llist,
}
impl<Llist: Copy> Copy for XdebugProfile<Llist> {}
impl<Llist: Copy> Clone for XdebugProfile<Llist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _function_stack_entry (shared layout, round 80).
#[repr(C)]
pub struct FunctionStackEntry<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> {
    pub function: XdebugFunc<Str>,
    pub function_nr: core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: core::ffi::c_ushort,
    pub var: *mut VarName,
    pub return_value: *mut Zv,
    pub declared_vars: *mut Llist,
    pub symbol_table: *mut Hash,
    pub execute_data: *mut ExecuteData,
    pub is_variadic: core::ffi::c_uchar,
    pub is_trampoline: core::ffi::c_uchar,
    pub arg_done: core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: core::ffi::c_uchar,
    pub filtered_stack: core::ffi::c_uchar,
    pub filtered_tracing: core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut core::ffi::c_char,
    pub code_coverage_filename: *mut Str,
    pub lineno: core::ffi::c_int,
    pub filename: *mut Str,
    pub memory: core::ffi::c_long,
    pub prev_memory: core::ffi::c_long,
    pub nanotime: u64,
    pub function_call_traced: bool,
    pub profile: XdebugProfile<Llist>,
    pub profiler: Un,
    pub op_array: *mut OpArray,
    pub soap_error_cb: OptRustFn4<core::ffi::c_int, *mut Str, u32, *mut Str, ()>,
}
impl<Un: Copy, Str, Zv: Copy, Hash, ExecuteData, OpArray, Llist: Copy, VarName> Copy for FunctionStackEntry<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> {}
impl<Un: Copy, Str, Zv: Copy, Hash, ExecuteData, OpArray, Llist: Copy, VarName> Clone for FunctionStackEntry<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_multi_opcode_handler_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugMultiOpcodeHandler<UserOpcodeHandler> {
    pub handler: UserOpcodeHandler,
    pub next: *mut Self,
}
impl<UserOpcodeHandler: Copy> Copy for XdebugMultiOpcodeHandler<UserOpcodeHandler> {}
impl<UserOpcodeHandler: Copy> Clone for XdebugMultiOpcodeHandler<UserOpcodeHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_library_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugLibraryGlobals<Zv, Hash, ExecuteData, File, XHash, Llist, PathMaps, StackEntry, UserOpcodeHandler> {
    pub start_with_request: core::ffi::c_int,
    pub start_upon_error: core::ffi::c_int,
    pub mode_from_environment: core::ffi::c_int,
    pub active_execute_data: *mut ExecuteData,
    pub active_stack_entry: *mut StackEntry,
    pub active_symbol_table: *mut Hash,
    pub active_object: *mut Zv,
    pub headers: *mut Llist,
    pub dumped: bool,
    pub do_collect_errors: bool,
    pub log_file: *mut File,
    pub log_opened_message_sent: bool,
    pub log_open_timestring: *mut core::ffi::c_char,
    pub diagnosis_buffer: *mut XdebugStr,
    pub path_mapping_information: *mut PathMaps,
    pub trait_location_map: *mut XHash,
    pub original_opcode_handlers: [UserOpcodeHandler; 256],
    pub opcode_multi_handlers: [*mut XdebugMultiOpcodeHandler<UserOpcodeHandler>; 256],
    pub opcode_handlers_set: *mut XdebugSet,
}
impl<Zv: Copy, Hash, ExecuteData, File, XHash, Llist: Copy, PathMaps, StackEntry, UserOpcodeHandler: Copy> Copy for XdebugLibraryGlobals<Zv, Hash, ExecuteData, File, XHash, Llist, PathMaps, StackEntry, UserOpcodeHandler> {}
impl<Zv: Copy, Hash, ExecuteData, File, XHash, Llist: Copy, PathMaps, StackEntry, UserOpcodeHandler: Copy> Clone for XdebugLibraryGlobals<Zv, Hash, ExecuteData, File, XHash, Llist, PathMaps, StackEntry, UserOpcodeHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_library_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugLibrarySettings {
    pub requested_mode: *mut core::ffi::c_char,
    pub output_dir: *mut core::ffi::c_char,
    pub trigger_value: *mut core::ffi::c_char,
    pub file_link_format: *mut core::ffi::c_char,
    pub filename_format: *mut core::ffi::c_char,
    pub path_mapping: bool,
    pub use_compression: bool,
    pub display_max_children: i64,
    pub display_max_data: i64,
    pub display_max_depth: i64,
    pub log: *mut core::ffi::c_char,
    pub log_level: i64,
}
impl Copy for XdebugLibrarySettings {}
impl Clone for XdebugLibrarySettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_coverage_file (shared layout, round 80).
#[repr(C)]
pub struct XdebugCoverageFile<Str, XHash> {
    pub name: *mut Str,
    pub lines: *mut XHash,
    pub functions: *mut XHash,
    pub has_branch_info: core::ffi::c_int,
}
impl<Str, XHash> Copy for XdebugCoverageFile<Str, XHash> {}
impl<Str, XHash> Clone for XdebugCoverageFile<Str, XHash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_coverage_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugCoverageGlobals<Un, Str, XHash, CoverageFile, PathInfo> {
    pub code_coverage_active: bool,
    pub code_coverage_info: *mut XHash,
    pub code_coverage_unused: bool,
    pub code_coverage_dead_code_analysis: bool,
    pub code_coverage_branch_check: bool,
    pub dead_code_analysis_tracker_offset: core::ffi::c_int,
    pub dead_code_last_start_id: core::ffi::c_long,
    pub code_coverage_filter_offset: core::ffi::c_long,
    pub prefill_function_count: usize,
    pub prefill_class_count: usize,
    pub previous_filename: *mut Str,
    pub previous_file: *mut CoverageFile,
    pub previous_mark_filename: *mut Str,
    pub previous_mark_file: *mut CoverageFile,
    pub paths_stack: *mut PathInfo,
    pub fiber_path_info_stacks: *mut XHash,
    pub visited_branches: *mut XHash,
    pub branches: Un,
}
impl<Un: Copy, Str, XHash, CoverageFile, PathInfo> Copy for XdebugCoverageGlobals<Un, Str, XHash, CoverageFile, PathInfo> {}
impl<Un: Copy, Str, XHash, CoverageFile, PathInfo> Clone for XdebugCoverageGlobals<Un, Str, XHash, CoverageFile, PathInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_coverage_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugCoverageSettings {
    pub dummy: core::ffi::c_int,
}
impl Copy for XdebugCoverageSettings {}
impl Clone for XdebugCoverageSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_con (shared layout, round 80).
#[repr(C)]
pub struct XdebugCon<Str, XHash, Llist, BrkInfo, Zv, StackEntry> {
    pub socket: core::ffi::c_int,
    pub host_type: core::ffi::c_int,
    pub options: *mut core::ffi::c_void,
    pub handler: *mut XdebugRemoteHandler<Str, Zv, BrkInfo, StackEntry, Self>,
    pub buffer: *mut FdBuf,
    pub program_name: *mut Str,
    pub breakpoint_list: *mut XHash,
    pub function_breakpoints: *mut XHash,
    pub eval_id_lookup: *mut XHash,
    pub eval_id_sequence: core::ffi::c_int,
    pub line_breakpoints: *mut Llist,
    pub exception_breakpoints: *mut XHash,
    pub list: XdebugDebugList<Str>,
    pub do_break: core::ffi::c_int,
    pub pending_breakpoint: *mut BrkInfo,
    pub next_stack: *mut XdebugVector,
    pub do_step: core::ffi::c_int,
    pub do_next: core::ffi::c_int,
    pub next_level: core::ffi::c_int,
    pub do_finish: core::ffi::c_int,
    pub do_connect_to_client: core::ffi::c_int,
    pub finish_level: core::ffi::c_int,
    pub finish_func_nr: core::ffi::c_int,
    pub send_notifications: core::ffi::c_int,
    pub inhibit_notifications: core::ffi::c_int,
    pub resolved_breakpoints: core::ffi::c_int,
    pub breakpoint_details: core::ffi::c_int,
    pub breakpoint_include_return_value: core::ffi::c_int,
    pub virtual_exception_value: core::ffi::c_int,
    pub connected_hostname: *mut core::ffi::c_char,
    pub connected_port: core::ffi::c_int,
    pub detached_message: *mut core::ffi::c_char,
}
impl<Str, XHash, Llist, BrkInfo, Zv, StackEntry> Copy for XdebugCon<Str, XHash, Llist, BrkInfo, Zv, StackEntry> {}
impl<Str, XHash, Llist, BrkInfo, Zv, StackEntry> Clone for XdebugCon<Str, XHash, Llist, BrkInfo, Zv, StackEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_debug_list (shared layout, round 80).
#[repr(C)]
pub struct XdebugDebugList<Str> {
    pub last_filename: *mut Str,
    pub last_line: core::ffi::c_int,
}
impl<Str> Copy for XdebugDebugList<Str> {}
impl<Str> Clone for XdebugDebugList<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_remote_handler (shared layout, round 80).
#[repr(C)]
pub struct XdebugRemoteHandler<Str, Zv, BrkInfo, StackEntry, Con> {
    pub remote_init: OptRustFn2<*mut Con, core::ffi::c_int, core::ffi::c_int>,
    pub remote_deinit: OptRustFn1<*mut Con, core::ffi::c_int>,
    pub remote_error: OptRustFn7<*mut Con, core::ffi::c_int, *mut core::ffi::c_char, *mut core::ffi::c_char, *const core::ffi::c_char, core::ffi::c_uint, *mut XdebugVector, core::ffi::c_int>,
    pub break_on_line: OptRustFn4<*mut Con, *mut BrkInfo, *mut Str, core::ffi::c_int, core::ffi::c_int>,
    pub remote_breakpoint: OptRustFn10<*mut Con, *mut XdebugVector, *mut XdebugStr, core::ffi::c_long, core::ffi::c_int, *mut core::ffi::c_char, *mut core::ffi::c_char, *const core::ffi::c_char, *mut BrkInfo, *mut Zv, core::ffi::c_int>,
    pub resolve_breakpoints: OptRustFn2<*mut Con, *mut Str, core::ffi::c_int>,
    pub remote_stream_output: OptRustFn2<*const core::ffi::c_char, core::ffi::c_uint, core::ffi::c_int>,
    pub remote_notification: OptRustFn6<*mut Con, *mut XdebugStr, core::ffi::c_long, core::ffi::c_int, *mut core::ffi::c_char, *mut core::ffi::c_char, core::ffi::c_int>,
    pub user_notification: OptRustFn4<*mut Con, *mut Str, core::ffi::c_long, *mut Zv, core::ffi::c_int>,
    pub register_eval_id: OptRustFn2<*mut Con, *mut StackEntry, core::ffi::c_int>,
}
impl<Str, Zv: Copy, BrkInfo, StackEntry, Con: Copy> Copy for XdebugRemoteHandler<Str, Zv, BrkInfo, StackEntry, Con> {}
impl<Str, Zv: Copy, BrkInfo, StackEntry, Con: Copy> Clone for XdebugRemoteHandler<Str, Zv, BrkInfo, StackEntry, Con> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_debugger_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugDebuggerGlobals<Zv, XHash, Con> {
    pub status: core::ffi::c_int,
    pub reason: core::ffi::c_int,
    pub lastcmd: *const core::ffi::c_char,
    pub lasttransid: *mut core::ffi::c_char,
    pub current_return_value: *mut Zv,
    pub remote_connection_enabled: bool,
    pub remote_connection_pid: u64,
    pub breakpoints_allowed: bool,
    pub suppress_return_value_step: bool,
    pub detached: bool,
    pub context: Con,
    pub breakpoint_count: core::ffi::c_uint,
    pub no_exec: core::ffi::c_uint,
    pub ide_key: *mut core::ffi::c_char,
    pub function_count: usize,
    pub class_count: usize,
    pub breakable_lines_map: *mut XHash,
    pub stdout_mode: core::ffi::c_int,
}
impl<Zv: Copy, XHash, Con: Copy> Copy for XdebugDebuggerGlobals<Zv, XHash, Con> {}
impl<Zv: Copy, XHash, Con: Copy> Clone for XdebugDebuggerGlobals<Zv, XHash, Con> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_debugger_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugDebuggerSettings {
    pub cloud_id: *mut core::ffi::c_char,
    pub cloud_shared_key: *mut core::ffi::c_char,
    pub client_port: i64,
    pub client_host: *mut core::ffi::c_char,
    pub discover_client_host: bool,
    pub client_discovery_header: *mut core::ffi::c_char,
    pub connect_timeout_ms: i64,
    pub ide_key_setting: *mut core::ffi::c_char,
}
impl Copy for XdebugDebuggerSettings {}
impl Clone for XdebugDebuggerSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_develop_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugDevelopGlobals<Un, XHash, Llist> {
    pub do_monitor_functions: bool,
    pub functions_to_monitor: *mut XHash,
    pub monitored_functions_found: *mut Llist,
    pub server: Llist,
    pub get: Llist,
    pub post: Llist,
    pub cookie: Llist,
    pub files: Llist,
    pub env: Llist,
    pub request: Llist,
    pub session: Llist,
    pub collected_errors: *mut Llist,
    pub in_at: bool,
    pub last_exception_trace: Un,
}
impl<Un: Copy, XHash, Llist: Copy> Copy for XdebugDevelopGlobals<Un, XHash, Llist> {}
impl<Un: Copy, XHash, Llist: Copy> Clone for XdebugDevelopGlobals<Un, XHash, Llist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_develop_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugDevelopSettings {
    pub max_stack_frames: i64,
    pub show_ex_trace: bool,
    pub show_error_trace: bool,
    pub show_local_vars: bool,
    pub force_display_errors: bool,
    pub force_error_reporting: i64,
    pub halt_level: i64,
    pub cli_color: i64,
    pub dump_globals: bool,
    pub dump_once: bool,
    pub dump_undefined: bool,
    pub do_scream: bool,
}
impl Copy for XdebugDevelopSettings {}
impl Clone for XdebugDevelopSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_gc_stats_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugGcStatsSettings {
    pub output_name: *mut core::ffi::c_char,
}
impl Copy for XdebugGcStatsSettings {}
impl Clone for XdebugGcStatsSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_gc_stats_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugGcStatsGlobals<File> {
    pub active: bool,
    pub file: *mut File,
    pub filename: *mut core::ffi::c_char,
}
impl<File> Copy for XdebugGcStatsGlobals<File> {}
impl<File> Clone for XdebugGcStatsGlobals<File> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_file (shared layout, round 80).
#[repr(C)]
pub struct XdebugFile<Un> {
    pub type_0: core::ffi::c_int,
    pub fp: Un,
    pub name: *mut core::ffi::c_char,
}
impl<Un: Copy> Copy for XdebugFile<Un> {}
impl<Un: Copy> Clone for XdebugFile<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_profiler_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugProfilerGlobals<XHash, XFile> {
    pub active: bool,
    pub profiler_start_nanotime: u64,
    pub profile_file: XFile,
    pub profile_filename_refs: *mut XHash,
    pub profile_last_filename_ref: core::ffi::c_int,
    pub php_internal_seen_before: core::ffi::c_int,
    pub profile_functionname_refs: *mut XHash,
    pub profile_last_functionname_ref: core::ffi::c_int,
}
impl<XHash, XFile: Copy> Copy for XdebugProfilerGlobals<XHash, XFile> {}
impl<XHash, XFile: Copy> Clone for XdebugProfilerGlobals<XHash, XFile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_profiler_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugProfilerSettings {
    pub profiler_output_name: *mut core::ffi::c_char,
    pub profiler_append: bool,
}
impl Copy for XdebugProfilerSettings {}
impl Clone for XdebugProfilerSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_trace_handler_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugTraceHandler<Str, Zv, Generator, StackEntry> {
    pub init: OptRustFn3<*mut core::ffi::c_char, *mut Str, core::ffi::c_long, *mut core::ffi::c_void>,
    pub deinit: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub write_header: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub write_footer: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub get_filename: OptRustFn1<*mut core::ffi::c_void, *mut core::ffi::c_char>,
    pub function_entry: OptRustFn2<*mut core::ffi::c_void, *mut StackEntry, ()>,
    pub function_exit: OptRustFn2<*mut core::ffi::c_void, *mut StackEntry, ()>,
    pub return_value: OptRustFn3<*mut core::ffi::c_void, *mut StackEntry, *mut Zv, ()>,
    pub generator_return_value: OptRustFn3<*mut core::ffi::c_void, *mut StackEntry, *mut Generator, ()>,
    pub assignment: OptRustFn8<*mut core::ffi::c_void, *mut StackEntry, *mut core::ffi::c_char, *mut Zv, *mut core::ffi::c_char, *const core::ffi::c_char, *mut core::ffi::c_char, core::ffi::c_int, ()>,
}
impl<Str, Zv: Copy, Generator, StackEntry> Copy for XdebugTraceHandler<Str, Zv, Generator, StackEntry> {}
impl<Str, Zv: Copy, Generator, StackEntry> Clone for XdebugTraceHandler<Str, Zv, Generator, StackEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_tracing_globals_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugTracingGlobals<TraceHandler> {
    pub trace_handler: *mut TraceHandler,
    pub trace_context: *mut core::ffi::c_void,
}
impl<TraceHandler> Copy for XdebugTracingGlobals<TraceHandler> {}
impl<TraceHandler> Clone for XdebugTracingGlobals<TraceHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_tracing_settings_t (shared layout, round 80).
#[repr(C)]
pub struct XdebugTracingSettings {
    pub trace_output_name: *mut core::ffi::c_char,
    pub trace_options: i64,
    pub trace_format: i64,
    pub collect_assignments: bool,
    pub collect_params: bool,
    pub collect_return: bool,
}
impl Copy for XdebugTracingSettings {}
impl Clone for XdebugTracingSettings {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_xdebug_globals (shared layout, round 80).
#[repr(C)]
pub struct ZendXdebugGlobals<Un1, Un2> {
    pub globals: Un1,
    pub settings: Un2,
}
impl<Un1: Copy, Un2: Copy> Copy for ZendXdebugGlobals<Un1, Un2> {}
impl<Un1: Copy, Un2: Copy> Clone for ZendXdebugGlobals<Un1, Un2> {
    fn clone(&self) -> Self {
        *self
    }
}

const _: () = {
    assert!(core::mem::size_of::<XdebugNanotimeContext>() == 40);
    assert!(core::mem::size_of::<XdebugBaseGlobals<u8, u8, [u8;32]>>() == 216);
    assert!(core::mem::size_of::<XdebugBaseSettings>() == 24);
    assert!(core::mem::size_of::<XdebugPath>() == 24);
    assert!(core::mem::size_of::<XdebugPathInfo<u8, u8>>() == 24);
    assert!(core::mem::size_of::<XdebugVarName<u8, [u8;16]>>() == 32);
    assert!(core::mem::size_of::<XdebugFunc<u8>>() == 40);
    assert!(core::mem::size_of::<XdebugProfile<[u8;32]>>() == 40);
    assert!(core::mem::size_of::<XdebugMultiOpcodeHandler<u8>>() == 16);
    assert!(core::mem::size_of::<XdebugLibraryGlobals<[u8;16], u8, u8, u8, u8, [u8;32], u8, u8, u8>>() == 2424);
    assert!(core::mem::size_of::<XdebugLibrarySettings>() == 88);
    assert!(core::mem::size_of::<XdebugCoverageFile<u8, u8>>() == 32);
    assert!(core::mem::size_of::<XdebugCoverageSettings>() == 4);
    assert!(core::mem::size_of::<XdebugCon<u8, u8, [u8;32], u8, u8, u8>>() == 208);
    assert!(core::mem::size_of::<XdebugDebugList<u8>>() == 16);
    assert!(core::mem::size_of::<XdebugRemoteHandler<u8, [u8;16], u8, u8, u8>>() == 80);
    assert!(core::mem::size_of::<XdebugDebuggerSettings>() == 64);
    assert!(core::mem::size_of::<XdebugDevelopSettings>() == 48);
    assert!(core::mem::size_of::<XdebugGcStatsSettings>() == 8);
    assert!(core::mem::size_of::<XdebugGcStatsGlobals<u8>>() == 24);
    assert!(core::mem::size_of::<XdebugProfilerGlobals<u8, [u8;24]>>() == 72);
    assert!(core::mem::size_of::<XdebugProfilerSettings>() == 16);
    assert!(core::mem::size_of::<XdebugTraceHandler<u8, [u8;16], u8, u8>>() == 80);
    assert!(core::mem::size_of::<XdebugTracingGlobals<u8>>() == 16);
    assert!(core::mem::size_of::<XdebugTracingSettings>() == 32);
};

#[cfg(test)]
mod xdebug_layout_tests {
    #[test]
    fn b5_layout_sizes() {
        assert_eq!(core::mem::size_of::<super::Tm>(), 56);
        assert_eq!(core::mem::size_of::<super::SmartString>(), 24);
    }
    #[test]
    fn b3_layout_sizes() {
        assert_eq!(core::mem::size_of::<super::PdoScanner>(), 32);
        assert_eq!(core::mem::size_of::<super::BcStruct<i32>>(), 32);
    }
    #[test]
    fn mysqlnd_layout_sizes() {
        assert_eq!(core::mem::size_of::<super::StMysqlndString>(), 16);
        assert_eq!(core::mem::size_of::<super::StMysqlndConstString>(), 16);
        assert_eq!(core::mem::size_of::<super::StMysqlndCmdBuffer>(), 16);
    }
    #[test]
    fn xdebug_layout_sizes() {
        assert_eq!(core::mem::size_of::<super::XdebugBaseGlobals<u8, u8, u8>>(), 216);
        assert_eq!(core::mem::size_of::<super::XdebugCon<u8, u8, u8, u8, u8, u8>>(), 208);
    }
}

impl<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> FunctionStackEntry<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> {
    pub fn user_defined(&self) -> core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) & 1) as core::ffi::c_ushort
    }
    pub const fn set_user_defined(&mut self, val: core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level = ((cur & !1u16) | (val as u16 & 1)).to_le_bytes();
    }
    pub fn level(&self) -> core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) >> 1) as core::ffi::c_ushort
    }
    pub const fn set_level(&mut self, val: core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level = ((cur & 1u16) | ((val as u16 & 0x7fff) << 1)).to_le_bytes();
    }
}
/// st_mysqlnd_stats (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndStats {
    pub count: usize,
    pub values: [u64; 0],
}
impl Copy for StMysqlndStats {}
impl Clone for StMysqlndStats {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_string (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndString {
    pub s: *mut core::ffi::c_char,
    pub l: usize,
}
impl Copy for StMysqlndString {}
impl Clone for StMysqlndString {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_plugin_header (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPluginHeader<Un1, Un2> {
    pub plugin_api_version: core::ffi::c_uint,
    pub plugin_name: *const core::ffi::c_char,
    pub plugin_version: u64,
    pub plugin_string_version: *const core::ffi::c_char,
    pub plugin_license: *const core::ffi::c_char,
    pub plugin_author: *const core::ffi::c_char,
    pub plugin_stats: Un1,
    pub m: Un2,
}
impl<Un1: Copy, Un2: Copy> Copy for StMysqlndPluginHeader<Un1, Un2> {}
impl<Un1: Copy, Un2: Copy> Clone for StMysqlndPluginHeader<Un1, Un2> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_read_buffer (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndReadBuffer {
    pub data: *mut u8,
    pub offset: usize,
    pub size: usize,
    pub len: usize,
    pub is_empty: OptRustFn1<*const Self, bool>,
    pub read:
        OptRustFn3<*mut Self, usize, *mut u8, ()>,
    pub bytes_left: OptRustFn1<*const Self, usize>,
    pub free_buffer: OptRustFn1<*mut *mut Self, ()>,
}
impl Copy for StMysqlndReadBuffer {}
impl Clone for StMysqlndReadBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_memory_pool (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndMemoryPool<ZendArena, MysqlndMemoryPool> {
    pub arena: *mut ZendArena,
    pub checkpoint: *mut core::ffi::c_void,
    pub get_chunk:
        OptRustFn2<*mut MysqlndMemoryPool, usize, *mut core::ffi::c_void>,
}
impl<ZendArena, MysqlndMemoryPool> Copy for StMysqlndMemoryPool<ZendArena, MysqlndMemoryPool> {}
impl<ZendArena, MysqlndMemoryPool> Clone for StMysqlndMemoryPool<ZendArena, MysqlndMemoryPool> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_charset (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndCharset {
    pub nr: core::ffi::c_uint,
    pub name: *const core::ffi::c_char,
    pub collation: *const core::ffi::c_char,
    pub char_minlen: core::ffi::c_uint,
    pub char_maxlen: core::ffi::c_uint,
    pub comment: *const core::ffi::c_char,
    pub mb_charlen: core::ffi::c_short,
    pub mb_valid: core::ffi::c_short,
    pub lowest_mb_byte: core::ffi::c_uint,
}
impl Copy for StMysqlndCharset {}
impl Clone for StMysqlndCharset {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_connection (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnection<MysqlndConnData, StMysqlndConnMethods> {
    pub data: *mut MysqlndConnData,
    pub persistent: bool,
    pub m: *mut StMysqlndConnMethods,
}
impl<MysqlndConnData, StMysqlndConnMethods> Copy for StMysqlndConnection<MysqlndConnData, StMysqlndConnMethods> {}
impl<MysqlndConnData, StMysqlndConnMethods> Clone for StMysqlndConnection<MysqlndConnData, StMysqlndConnMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_conn_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnMethods<FuncMysqlndDataConnect, FuncMysqlndConnCloneObject, FuncMysqlndConnDtor, FuncMysqlndConnClose> {
    pub connect: FuncMysqlndDataConnect,
    pub clone_object: FuncMysqlndConnCloneObject,
    pub dtor: FuncMysqlndConnDtor,
    pub close: FuncMysqlndConnClose,
}
impl<FuncMysqlndDataConnect: Copy, FuncMysqlndConnCloneObject: Copy, FuncMysqlndConnDtor: Copy, FuncMysqlndConnClose: Copy> Copy for StMysqlndConnMethods<FuncMysqlndDataConnect, FuncMysqlndConnCloneObject, FuncMysqlndConnDtor, FuncMysqlndConnClose> {}
impl<FuncMysqlndDataConnect: Copy, FuncMysqlndConnCloneObject: Copy, FuncMysqlndConnDtor: Copy, FuncMysqlndConnClose: Copy> Clone for StMysqlndConnMethods<FuncMysqlndDataConnect, FuncMysqlndConnCloneObject, FuncMysqlndConnDtor, FuncMysqlndConnClose> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_const_string (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConstString {
    pub s: *const core::ffi::c_char,
    pub l: usize,
}
impl Copy for StMysqlndConstString {}
impl Clone for StMysqlndConstString {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_connection_data (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnectionData<Zv, MysqlndPfc, MysqlndVio, MysqlndProtocolPayloadDecoderFactory, MysqlndString, MysqlndCharset, MysqlndInfile, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndConnectionState, EnumMysqlndQueryType, MysqlndRes, MysqlndSessionOptions, MysqlndStats, StMysqlndCommandMethods, StMysqlndConnDataMethods, FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {
    pub protocol_frame_codec: *mut MysqlndPfc,
    pub vio: *mut MysqlndVio,
    pub payload_decoder_factory: *mut MysqlndProtocolPayloadDecoderFactory,
    pub scheme: MysqlndString,
    pub thread_id: u64,
    pub server_version: *mut core::ffi::c_char,
    pub host_info: *mut core::ffi::c_char,
    pub authentication_plugin_data: MysqlndString,
    pub charset: *const MysqlndCharset,
    pub greet_charset: *const MysqlndCharset,
    pub infile: MysqlndInfile,
    pub protocol_version: core::ffi::c_uint,
    pub port: core::ffi::c_uint,
    pub server_capabilities: u64,
    pub upsert_status: *mut MysqlndUpsertStatus,
    pub upsert_status_impl: MysqlndUpsertStatus,
    pub last_message: MysqlndString,
    pub error_info: *mut MysqlndErrorInfo,
    pub error_info_impl: MysqlndErrorInfo,
    pub state: MysqlndConnectionState,
    pub last_query_type: EnumMysqlndQueryType,
    pub current_result: *mut MysqlndRes,
    pub refcount: core::ffi::c_uint,
    pub field_count: core::ffi::c_uint,
    pub options: *mut MysqlndSessionOptions,
    pub options_impl: MysqlndSessionOptions,
    pub stats: *mut MysqlndStats,
    pub client_api_capabilities: usize,
    pub async_read_cb: Zv,
    pub async_err_cb: Zv,
    pub in_async_read_cb: bool,
    pub in_async_err_cb: bool,
    pub object_factory: StMysqlndObjectFactoryMethods<FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory>,
    pub command: *mut StMysqlndCommandMethods,
    pub m: *mut StMysqlndConnDataMethods,
    pub persistent: bool,
}
impl<Zv: Copy, MysqlndPfc, MysqlndVio, MysqlndProtocolPayloadDecoderFactory, MysqlndString: Copy, MysqlndCharset, MysqlndInfile: Copy, MysqlndUpsertStatus: Copy, MysqlndErrorInfo: Copy, MysqlndConnectionState: Copy, EnumMysqlndQueryType: Copy, MysqlndRes, MysqlndSessionOptions: Copy, MysqlndStats, StMysqlndCommandMethods, StMysqlndConnDataMethods, FuncMysqlndObjectFactoryGetConnection: Copy, FuncMysqlndObjectFactoryCloneConnectionObject: Copy, FuncMysqlndObjectFactoryGetPreparedStatement: Copy, FuncMysqlndObjectFactoryGetPfc: Copy, FuncMysqlndObjectFactoryGetVio: Copy, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory: Copy> Copy for StMysqlndConnectionData<Zv, MysqlndPfc, MysqlndVio, MysqlndProtocolPayloadDecoderFactory, MysqlndString, MysqlndCharset, MysqlndInfile, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndConnectionState, EnumMysqlndQueryType, MysqlndRes, MysqlndSessionOptions, MysqlndStats, StMysqlndCommandMethods, StMysqlndConnDataMethods, FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {}
impl<Zv: Copy, MysqlndPfc, MysqlndVio, MysqlndProtocolPayloadDecoderFactory, MysqlndString: Copy, MysqlndCharset, MysqlndInfile: Copy, MysqlndUpsertStatus: Copy, MysqlndErrorInfo: Copy, MysqlndConnectionState: Copy, EnumMysqlndQueryType: Copy, MysqlndRes, MysqlndSessionOptions: Copy, MysqlndStats, StMysqlndCommandMethods, StMysqlndConnDataMethods, FuncMysqlndObjectFactoryGetConnection: Copy, FuncMysqlndObjectFactoryCloneConnectionObject: Copy, FuncMysqlndObjectFactoryGetPreparedStatement: Copy, FuncMysqlndObjectFactoryGetPfc: Copy, FuncMysqlndObjectFactoryGetVio: Copy, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory: Copy> Clone for StMysqlndConnectionData<Zv, MysqlndPfc, MysqlndVio, MysqlndProtocolPayloadDecoderFactory, MysqlndString, MysqlndCharset, MysqlndInfile, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndConnectionState, EnumMysqlndQueryType, MysqlndRes, MysqlndSessionOptions, MysqlndStats, StMysqlndCommandMethods, StMysqlndConnDataMethods, FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_conn_data_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnDataMethods<FuncMysqlndConnDataConnect, FuncMysqlndConnDataEscapeString, FuncMysqlndConnDataSetCharset, FuncMysqlndConnDataQuery, FuncMysqlndConnDataSendQuery, FuncMysqlndConnDataReapQuery, FuncMysqlndConnDataUseResult, FuncMysqlndConnDataStoreResult, FuncMysqlndConnDataNextResult, FuncMysqlndConnDataMoreResults, FuncMysqlndConnDataStmtInit, FuncMysqlndConnDataRefreshServer, FuncMysqlndConnDataPing, FuncMysqlndConnDataKillConnection, FuncMysqlndConnDataSelectDb, FuncMysqlndConnDataServerDumpDebugInformation, FuncMysqlndConnDataChangeUser, FuncMysqlndConnDataGetErrorNo, FuncMysqlndConnDataGetErrorStr, FuncMysqlndConnDataGetSqlstate, FuncMysqlndConnDataGetThreadId, FuncMysqlndConnDataGetStatistics, FuncMysqlndConnDataGetServerVersion, FuncMysqlndConnDataGetServerInformation, FuncMysqlndConnDataGetServerStatistics, FuncMysqlndConnDataGetHostInformation, FuncMysqlndConnDataGetProtocolInformation, FuncMysqlndConnDataGetLastMessage, FuncMysqlndConnDataCharsetName, FuncMysqlndConnDataListMethod, FuncMysqlndConnDataGetLastInsertId, FuncMysqlndConnDataGetAffectedRows, FuncMysqlndConnDataGetWarningCount, FuncMysqlndConnDataGetFieldCount, FuncMysqlndConnDataGetServerStatus, FuncMysqlndConnDataSetServerOption, FuncMysqlndConnDataSetClientOption, FuncMysqlndConnDataFreeContents, FuncMysqlndConnDataFreeOptions, FuncMysqlndConnDataDtor, FuncMysqlndConnDataQueryReadResultSetHeader, FuncMysqlndConnDataGetReference, FuncMysqlndConnDataFreeReference, FuncMysqlndConnDataRestartPsession, FuncMysqlndConnDataEndPsession, FuncMysqlndConnDataSendClose, FuncMysqlndConnDataSslSet, FuncMysqlndConnDataResultInit, FuncMysqlndConnDataSetAutocommit, FuncMysqlndConnDataTxCommit, FuncMysqlndConnDataTxRollback, FuncMysqlndConnDataTxBegin, FuncMysqlndConnDataTxCommitOrRollback, FuncMysqlndConnDataTxCorOptionsToString, FuncMysqlndConnDataTxSavepoint, FuncMysqlndConnDataTxSavepointRelease, FuncMysqlndConnDataExecuteInitCommands, FuncMysqlndConnDataGetUpdatedConnectFlags, FuncMysqlndConnDataConnectHandshake, FuncMysqlndConnDataFetchAuthPluginByName, FuncMysqlndConnDataSetClientOption2d, FuncMysqlndConnDataNegotiateClientApiCapabilities, FuncMysqlndConnDataGetClientApiCapabilities, FuncMysqlndConnDataGetScheme> {
    pub connect: FuncMysqlndConnDataConnect,
    pub escape_string: FuncMysqlndConnDataEscapeString,
    pub set_charset: FuncMysqlndConnDataSetCharset,
    pub query: FuncMysqlndConnDataQuery,
    pub send_query: FuncMysqlndConnDataSendQuery,
    pub reap_query: FuncMysqlndConnDataReapQuery,
    pub use_result: FuncMysqlndConnDataUseResult,
    pub store_result: FuncMysqlndConnDataStoreResult,
    pub next_result: FuncMysqlndConnDataNextResult,
    pub more_results: FuncMysqlndConnDataMoreResults,
    pub stmt_init: FuncMysqlndConnDataStmtInit,
    pub refresh_server: FuncMysqlndConnDataRefreshServer,
    pub ping: FuncMysqlndConnDataPing,
    pub kill_connection: FuncMysqlndConnDataKillConnection,
    pub select_db: FuncMysqlndConnDataSelectDb,
    pub server_dump_debug_information: FuncMysqlndConnDataServerDumpDebugInformation,
    pub change_user: FuncMysqlndConnDataChangeUser,
    pub get_error_no: FuncMysqlndConnDataGetErrorNo,
    pub get_error_str: FuncMysqlndConnDataGetErrorStr,
    pub get_sqlstate: FuncMysqlndConnDataGetSqlstate,
    pub get_thread_id: FuncMysqlndConnDataGetThreadId,
    pub get_statistics: FuncMysqlndConnDataGetStatistics,
    pub get_server_version: FuncMysqlndConnDataGetServerVersion,
    pub get_server_information: FuncMysqlndConnDataGetServerInformation,
    pub get_server_statistics: FuncMysqlndConnDataGetServerStatistics,
    pub get_host_information: FuncMysqlndConnDataGetHostInformation,
    pub get_protocol_information: FuncMysqlndConnDataGetProtocolInformation,
    pub get_last_message: FuncMysqlndConnDataGetLastMessage,
    pub charset_name: FuncMysqlndConnDataCharsetName,
    pub list_method: FuncMysqlndConnDataListMethod,
    pub get_last_insert_id: FuncMysqlndConnDataGetLastInsertId,
    pub get_affected_rows: FuncMysqlndConnDataGetAffectedRows,
    pub get_warning_count: FuncMysqlndConnDataGetWarningCount,
    pub get_field_count: FuncMysqlndConnDataGetFieldCount,
    pub get_server_status: FuncMysqlndConnDataGetServerStatus,
    pub set_server_option: FuncMysqlndConnDataSetServerOption,
    pub set_client_option: FuncMysqlndConnDataSetClientOption,
    pub free_contents: FuncMysqlndConnDataFreeContents,
    pub free_options: FuncMysqlndConnDataFreeOptions,
    pub dtor: FuncMysqlndConnDataDtor,
    pub query_read_result_set_header: FuncMysqlndConnDataQueryReadResultSetHeader,
    pub get_reference: FuncMysqlndConnDataGetReference,
    pub free_reference: FuncMysqlndConnDataFreeReference,
    pub restart_psession: FuncMysqlndConnDataRestartPsession,
    pub end_psession: FuncMysqlndConnDataEndPsession,
    pub send_close: FuncMysqlndConnDataSendClose,
    pub ssl_set: FuncMysqlndConnDataSslSet,
    pub result_init: FuncMysqlndConnDataResultInit,
    pub set_autocommit: FuncMysqlndConnDataSetAutocommit,
    pub tx_commit: FuncMysqlndConnDataTxCommit,
    pub tx_rollback: FuncMysqlndConnDataTxRollback,
    pub tx_begin: FuncMysqlndConnDataTxBegin,
    pub tx_commit_or_rollback: FuncMysqlndConnDataTxCommitOrRollback,
    pub tx_cor_options_to_string: FuncMysqlndConnDataTxCorOptionsToString,
    pub tx_savepoint: FuncMysqlndConnDataTxSavepoint,
    pub tx_savepoint_release: FuncMysqlndConnDataTxSavepointRelease,
    pub execute_init_commands: FuncMysqlndConnDataExecuteInitCommands,
    pub get_updated_connect_flags: FuncMysqlndConnDataGetUpdatedConnectFlags,
    pub connect_handshake: FuncMysqlndConnDataConnectHandshake,
    pub fetch_auth_plugin_by_name: FuncMysqlndConnDataFetchAuthPluginByName,
    pub set_client_option_2d: FuncMysqlndConnDataSetClientOption2d,
    pub negotiate_client_api_capabilities:
        FuncMysqlndConnDataNegotiateClientApiCapabilities,
    pub get_client_api_capabilities: FuncMysqlndConnDataGetClientApiCapabilities,
    pub get_scheme: FuncMysqlndConnDataGetScheme,
}
impl<FuncMysqlndConnDataConnect: Copy, FuncMysqlndConnDataEscapeString: Copy, FuncMysqlndConnDataSetCharset: Copy, FuncMysqlndConnDataQuery: Copy, FuncMysqlndConnDataSendQuery: Copy, FuncMysqlndConnDataReapQuery: Copy, FuncMysqlndConnDataUseResult: Copy, FuncMysqlndConnDataStoreResult: Copy, FuncMysqlndConnDataNextResult: Copy, FuncMysqlndConnDataMoreResults: Copy, FuncMysqlndConnDataStmtInit: Copy, FuncMysqlndConnDataRefreshServer: Copy, FuncMysqlndConnDataPing: Copy, FuncMysqlndConnDataKillConnection: Copy, FuncMysqlndConnDataSelectDb: Copy, FuncMysqlndConnDataServerDumpDebugInformation: Copy, FuncMysqlndConnDataChangeUser: Copy, FuncMysqlndConnDataGetErrorNo: Copy, FuncMysqlndConnDataGetErrorStr: Copy, FuncMysqlndConnDataGetSqlstate: Copy, FuncMysqlndConnDataGetThreadId: Copy, FuncMysqlndConnDataGetStatistics: Copy, FuncMysqlndConnDataGetServerVersion: Copy, FuncMysqlndConnDataGetServerInformation: Copy, FuncMysqlndConnDataGetServerStatistics: Copy, FuncMysqlndConnDataGetHostInformation: Copy, FuncMysqlndConnDataGetProtocolInformation: Copy, FuncMysqlndConnDataGetLastMessage: Copy, FuncMysqlndConnDataCharsetName: Copy, FuncMysqlndConnDataListMethod: Copy, FuncMysqlndConnDataGetLastInsertId: Copy, FuncMysqlndConnDataGetAffectedRows: Copy, FuncMysqlndConnDataGetWarningCount: Copy, FuncMysqlndConnDataGetFieldCount: Copy, FuncMysqlndConnDataGetServerStatus: Copy, FuncMysqlndConnDataSetServerOption: Copy, FuncMysqlndConnDataSetClientOption: Copy, FuncMysqlndConnDataFreeContents: Copy, FuncMysqlndConnDataFreeOptions: Copy, FuncMysqlndConnDataDtor: Copy, FuncMysqlndConnDataQueryReadResultSetHeader: Copy, FuncMysqlndConnDataGetReference: Copy, FuncMysqlndConnDataFreeReference: Copy, FuncMysqlndConnDataRestartPsession: Copy, FuncMysqlndConnDataEndPsession: Copy, FuncMysqlndConnDataSendClose: Copy, FuncMysqlndConnDataSslSet: Copy, FuncMysqlndConnDataResultInit: Copy, FuncMysqlndConnDataSetAutocommit: Copy, FuncMysqlndConnDataTxCommit: Copy, FuncMysqlndConnDataTxRollback: Copy, FuncMysqlndConnDataTxBegin: Copy, FuncMysqlndConnDataTxCommitOrRollback: Copy, FuncMysqlndConnDataTxCorOptionsToString: Copy, FuncMysqlndConnDataTxSavepoint: Copy, FuncMysqlndConnDataTxSavepointRelease: Copy, FuncMysqlndConnDataExecuteInitCommands: Copy, FuncMysqlndConnDataGetUpdatedConnectFlags: Copy, FuncMysqlndConnDataConnectHandshake: Copy, FuncMysqlndConnDataFetchAuthPluginByName: Copy, FuncMysqlndConnDataSetClientOption2d: Copy, FuncMysqlndConnDataNegotiateClientApiCapabilities: Copy, FuncMysqlndConnDataGetClientApiCapabilities: Copy, FuncMysqlndConnDataGetScheme: Copy> Copy for StMysqlndConnDataMethods<FuncMysqlndConnDataConnect, FuncMysqlndConnDataEscapeString, FuncMysqlndConnDataSetCharset, FuncMysqlndConnDataQuery, FuncMysqlndConnDataSendQuery, FuncMysqlndConnDataReapQuery, FuncMysqlndConnDataUseResult, FuncMysqlndConnDataStoreResult, FuncMysqlndConnDataNextResult, FuncMysqlndConnDataMoreResults, FuncMysqlndConnDataStmtInit, FuncMysqlndConnDataRefreshServer, FuncMysqlndConnDataPing, FuncMysqlndConnDataKillConnection, FuncMysqlndConnDataSelectDb, FuncMysqlndConnDataServerDumpDebugInformation, FuncMysqlndConnDataChangeUser, FuncMysqlndConnDataGetErrorNo, FuncMysqlndConnDataGetErrorStr, FuncMysqlndConnDataGetSqlstate, FuncMysqlndConnDataGetThreadId, FuncMysqlndConnDataGetStatistics, FuncMysqlndConnDataGetServerVersion, FuncMysqlndConnDataGetServerInformation, FuncMysqlndConnDataGetServerStatistics, FuncMysqlndConnDataGetHostInformation, FuncMysqlndConnDataGetProtocolInformation, FuncMysqlndConnDataGetLastMessage, FuncMysqlndConnDataCharsetName, FuncMysqlndConnDataListMethod, FuncMysqlndConnDataGetLastInsertId, FuncMysqlndConnDataGetAffectedRows, FuncMysqlndConnDataGetWarningCount, FuncMysqlndConnDataGetFieldCount, FuncMysqlndConnDataGetServerStatus, FuncMysqlndConnDataSetServerOption, FuncMysqlndConnDataSetClientOption, FuncMysqlndConnDataFreeContents, FuncMysqlndConnDataFreeOptions, FuncMysqlndConnDataDtor, FuncMysqlndConnDataQueryReadResultSetHeader, FuncMysqlndConnDataGetReference, FuncMysqlndConnDataFreeReference, FuncMysqlndConnDataRestartPsession, FuncMysqlndConnDataEndPsession, FuncMysqlndConnDataSendClose, FuncMysqlndConnDataSslSet, FuncMysqlndConnDataResultInit, FuncMysqlndConnDataSetAutocommit, FuncMysqlndConnDataTxCommit, FuncMysqlndConnDataTxRollback, FuncMysqlndConnDataTxBegin, FuncMysqlndConnDataTxCommitOrRollback, FuncMysqlndConnDataTxCorOptionsToString, FuncMysqlndConnDataTxSavepoint, FuncMysqlndConnDataTxSavepointRelease, FuncMysqlndConnDataExecuteInitCommands, FuncMysqlndConnDataGetUpdatedConnectFlags, FuncMysqlndConnDataConnectHandshake, FuncMysqlndConnDataFetchAuthPluginByName, FuncMysqlndConnDataSetClientOption2d, FuncMysqlndConnDataNegotiateClientApiCapabilities, FuncMysqlndConnDataGetClientApiCapabilities, FuncMysqlndConnDataGetScheme> {}
impl<FuncMysqlndConnDataConnect: Copy, FuncMysqlndConnDataEscapeString: Copy, FuncMysqlndConnDataSetCharset: Copy, FuncMysqlndConnDataQuery: Copy, FuncMysqlndConnDataSendQuery: Copy, FuncMysqlndConnDataReapQuery: Copy, FuncMysqlndConnDataUseResult: Copy, FuncMysqlndConnDataStoreResult: Copy, FuncMysqlndConnDataNextResult: Copy, FuncMysqlndConnDataMoreResults: Copy, FuncMysqlndConnDataStmtInit: Copy, FuncMysqlndConnDataRefreshServer: Copy, FuncMysqlndConnDataPing: Copy, FuncMysqlndConnDataKillConnection: Copy, FuncMysqlndConnDataSelectDb: Copy, FuncMysqlndConnDataServerDumpDebugInformation: Copy, FuncMysqlndConnDataChangeUser: Copy, FuncMysqlndConnDataGetErrorNo: Copy, FuncMysqlndConnDataGetErrorStr: Copy, FuncMysqlndConnDataGetSqlstate: Copy, FuncMysqlndConnDataGetThreadId: Copy, FuncMysqlndConnDataGetStatistics: Copy, FuncMysqlndConnDataGetServerVersion: Copy, FuncMysqlndConnDataGetServerInformation: Copy, FuncMysqlndConnDataGetServerStatistics: Copy, FuncMysqlndConnDataGetHostInformation: Copy, FuncMysqlndConnDataGetProtocolInformation: Copy, FuncMysqlndConnDataGetLastMessage: Copy, FuncMysqlndConnDataCharsetName: Copy, FuncMysqlndConnDataListMethod: Copy, FuncMysqlndConnDataGetLastInsertId: Copy, FuncMysqlndConnDataGetAffectedRows: Copy, FuncMysqlndConnDataGetWarningCount: Copy, FuncMysqlndConnDataGetFieldCount: Copy, FuncMysqlndConnDataGetServerStatus: Copy, FuncMysqlndConnDataSetServerOption: Copy, FuncMysqlndConnDataSetClientOption: Copy, FuncMysqlndConnDataFreeContents: Copy, FuncMysqlndConnDataFreeOptions: Copy, FuncMysqlndConnDataDtor: Copy, FuncMysqlndConnDataQueryReadResultSetHeader: Copy, FuncMysqlndConnDataGetReference: Copy, FuncMysqlndConnDataFreeReference: Copy, FuncMysqlndConnDataRestartPsession: Copy, FuncMysqlndConnDataEndPsession: Copy, FuncMysqlndConnDataSendClose: Copy, FuncMysqlndConnDataSslSet: Copy, FuncMysqlndConnDataResultInit: Copy, FuncMysqlndConnDataSetAutocommit: Copy, FuncMysqlndConnDataTxCommit: Copy, FuncMysqlndConnDataTxRollback: Copy, FuncMysqlndConnDataTxBegin: Copy, FuncMysqlndConnDataTxCommitOrRollback: Copy, FuncMysqlndConnDataTxCorOptionsToString: Copy, FuncMysqlndConnDataTxSavepoint: Copy, FuncMysqlndConnDataTxSavepointRelease: Copy, FuncMysqlndConnDataExecuteInitCommands: Copy, FuncMysqlndConnDataGetUpdatedConnectFlags: Copy, FuncMysqlndConnDataConnectHandshake: Copy, FuncMysqlndConnDataFetchAuthPluginByName: Copy, FuncMysqlndConnDataSetClientOption2d: Copy, FuncMysqlndConnDataNegotiateClientApiCapabilities: Copy, FuncMysqlndConnDataGetClientApiCapabilities: Copy, FuncMysqlndConnDataGetScheme: Copy> Clone for StMysqlndConnDataMethods<FuncMysqlndConnDataConnect, FuncMysqlndConnDataEscapeString, FuncMysqlndConnDataSetCharset, FuncMysqlndConnDataQuery, FuncMysqlndConnDataSendQuery, FuncMysqlndConnDataReapQuery, FuncMysqlndConnDataUseResult, FuncMysqlndConnDataStoreResult, FuncMysqlndConnDataNextResult, FuncMysqlndConnDataMoreResults, FuncMysqlndConnDataStmtInit, FuncMysqlndConnDataRefreshServer, FuncMysqlndConnDataPing, FuncMysqlndConnDataKillConnection, FuncMysqlndConnDataSelectDb, FuncMysqlndConnDataServerDumpDebugInformation, FuncMysqlndConnDataChangeUser, FuncMysqlndConnDataGetErrorNo, FuncMysqlndConnDataGetErrorStr, FuncMysqlndConnDataGetSqlstate, FuncMysqlndConnDataGetThreadId, FuncMysqlndConnDataGetStatistics, FuncMysqlndConnDataGetServerVersion, FuncMysqlndConnDataGetServerInformation, FuncMysqlndConnDataGetServerStatistics, FuncMysqlndConnDataGetHostInformation, FuncMysqlndConnDataGetProtocolInformation, FuncMysqlndConnDataGetLastMessage, FuncMysqlndConnDataCharsetName, FuncMysqlndConnDataListMethod, FuncMysqlndConnDataGetLastInsertId, FuncMysqlndConnDataGetAffectedRows, FuncMysqlndConnDataGetWarningCount, FuncMysqlndConnDataGetFieldCount, FuncMysqlndConnDataGetServerStatus, FuncMysqlndConnDataSetServerOption, FuncMysqlndConnDataSetClientOption, FuncMysqlndConnDataFreeContents, FuncMysqlndConnDataFreeOptions, FuncMysqlndConnDataDtor, FuncMysqlndConnDataQueryReadResultSetHeader, FuncMysqlndConnDataGetReference, FuncMysqlndConnDataFreeReference, FuncMysqlndConnDataRestartPsession, FuncMysqlndConnDataEndPsession, FuncMysqlndConnDataSendClose, FuncMysqlndConnDataSslSet, FuncMysqlndConnDataResultInit, FuncMysqlndConnDataSetAutocommit, FuncMysqlndConnDataTxCommit, FuncMysqlndConnDataTxRollback, FuncMysqlndConnDataTxBegin, FuncMysqlndConnDataTxCommitOrRollback, FuncMysqlndConnDataTxCorOptionsToString, FuncMysqlndConnDataTxSavepoint, FuncMysqlndConnDataTxSavepointRelease, FuncMysqlndConnDataExecuteInitCommands, FuncMysqlndConnDataGetUpdatedConnectFlags, FuncMysqlndConnDataConnectHandshake, FuncMysqlndConnDataFetchAuthPluginByName, FuncMysqlndConnDataSetClientOption2d, FuncMysqlndConnDataNegotiateClientApiCapabilities, FuncMysqlndConnDataGetClientApiCapabilities, FuncMysqlndConnDataGetScheme> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_authentication_plugin (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndAuthenticationPlugin<Un, Un1, Un2> {
    pub plugin_header: StMysqlndPluginHeader<Un1, Un2>,
    pub methods: Un,
}
impl<Un: Copy, Un1: Copy, Un2: Copy> Copy for StMysqlndAuthenticationPlugin<Un, Un1, Un2> {}
impl<Un: Copy, Un1: Copy, Un2: Copy> Clone for StMysqlndAuthenticationPlugin<Un, Un1, Un2> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_protocol_frame_codec_data (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndProtocolFrameCodecData<PhpStream, MysqlndReadBuffer, FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {
    pub stream: *mut PhpStream,
    pub compressed: bool,
    pub ssl: bool,
    pub flags: u64,
    pub sha256_server_public_key: *mut core::ffi::c_char,
    pub uncompressed_data: *mut MysqlndReadBuffer,
    pub packet_no: u8,
    pub compressed_envelope_packet_no: u8,
    pub persistent: bool,
    pub m: StMysqlndProtocolPacketFrameCodecMethods<FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents>,
}
impl<PhpStream, MysqlndReadBuffer, FuncMysqlndPfcInit: Copy, FuncMysqlndPfcDtor: Copy, FuncMysqlndPfcReset: Copy, FuncMysqlndPfcSetClientOption: Copy, FuncMysqlndPfcDecode: Copy, FuncMysqlndPfcEncode: Copy, FuncMysqlndPfcSend: Copy, FuncMysqlndPfcReceive: Copy, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer: Copy, FuncMysqlndPfcFreeContents: Copy> Copy for StMysqlndProtocolFrameCodecData<PhpStream, MysqlndReadBuffer, FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {}
impl<PhpStream, MysqlndReadBuffer, FuncMysqlndPfcInit: Copy, FuncMysqlndPfcDtor: Copy, FuncMysqlndPfcReset: Copy, FuncMysqlndPfcSetClientOption: Copy, FuncMysqlndPfcDecode: Copy, FuncMysqlndPfcEncode: Copy, FuncMysqlndPfcSend: Copy, FuncMysqlndPfcReceive: Copy, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer: Copy, FuncMysqlndPfcFreeContents: Copy> Clone for StMysqlndProtocolFrameCodecData<PhpStream, MysqlndReadBuffer, FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_protocol_packet_frame_codec_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndProtocolPacketFrameCodecMethods<FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {
    pub init: FuncMysqlndPfcInit,
    pub dtor: FuncMysqlndPfcDtor,
    pub reset: FuncMysqlndPfcReset,
    pub set_client_option: FuncMysqlndPfcSetClientOption,
    pub decode: FuncMysqlndPfcDecode,
    pub encode: FuncMysqlndPfcEncode,
    pub send: FuncMysqlndPfcSend,
    pub receive: FuncMysqlndPfcReceive,
    pub read_compressed_packet_from_stream_and_fill_read_buffer:
        FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer,
    pub free_contents: FuncMysqlndPfcFreeContents,
}
impl<FuncMysqlndPfcInit: Copy, FuncMysqlndPfcDtor: Copy, FuncMysqlndPfcReset: Copy, FuncMysqlndPfcSetClientOption: Copy, FuncMysqlndPfcDecode: Copy, FuncMysqlndPfcEncode: Copy, FuncMysqlndPfcSend: Copy, FuncMysqlndPfcReceive: Copy, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer: Copy, FuncMysqlndPfcFreeContents: Copy> Copy for StMysqlndProtocolPacketFrameCodecMethods<FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {}
impl<FuncMysqlndPfcInit: Copy, FuncMysqlndPfcDtor: Copy, FuncMysqlndPfcReset: Copy, FuncMysqlndPfcSetClientOption: Copy, FuncMysqlndPfcDecode: Copy, FuncMysqlndPfcEncode: Copy, FuncMysqlndPfcSend: Copy, FuncMysqlndPfcReceive: Copy, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer: Copy, FuncMysqlndPfcFreeContents: Copy> Clone for StMysqlndProtocolPacketFrameCodecMethods<FuncMysqlndPfcInit, FuncMysqlndPfcDtor, FuncMysqlndPfcReset, FuncMysqlndPfcSetClientOption, FuncMysqlndPfcDecode, FuncMysqlndPfcEncode, FuncMysqlndPfcSend, FuncMysqlndPfcReceive, FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer, FuncMysqlndPfcFreeContents> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_protocol_frame_codec (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndProtocolFrameCodec<MysqlndCmdBuffer, StMysqlndProtocolFrameCodecData> {
    pub cmd_buffer: MysqlndCmdBuffer,
    pub data: *mut StMysqlndProtocolFrameCodecData,
    pub persistent: bool,
}
impl<MysqlndCmdBuffer: Copy, StMysqlndProtocolFrameCodecData> Copy for StMysqlndProtocolFrameCodec<MysqlndCmdBuffer, StMysqlndProtocolFrameCodecData> {}
impl<MysqlndCmdBuffer: Copy, StMysqlndProtocolFrameCodecData> Clone for StMysqlndProtocolFrameCodec<MysqlndCmdBuffer, StMysqlndProtocolFrameCodecData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_cmd_buffer (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndCmdBuffer {
    pub buffer: *mut u8,
    pub length: usize,
}
impl Copy for StMysqlndCmdBuffer {}
impl Clone for StMysqlndCmdBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_error_info (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndErrorInfo<ZendLlist, StMysqlndErrorInfoMethods> {
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
    pub error_list: ZendLlist,
    pub persistent: bool,
    pub m: *mut StMysqlndErrorInfoMethods,
}
impl<ZendLlist: Copy, StMysqlndErrorInfoMethods> Copy for StMysqlndErrorInfo<ZendLlist, StMysqlndErrorInfoMethods> {}
impl<ZendLlist: Copy, StMysqlndErrorInfoMethods> Clone for StMysqlndErrorInfo<ZendLlist, StMysqlndErrorInfoMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_error_info_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndErrorInfoMethods<FuncMysqlndErrorInfoReset, FuncMysqlndErrorInfoSetClientError> {
    pub reset: FuncMysqlndErrorInfoReset,
    pub set_client_error: FuncMysqlndErrorInfoSetClientError,
}
impl<FuncMysqlndErrorInfoReset: Copy, FuncMysqlndErrorInfoSetClientError: Copy> Copy for StMysqlndErrorInfoMethods<FuncMysqlndErrorInfoReset, FuncMysqlndErrorInfoSetClientError> {}
impl<FuncMysqlndErrorInfoReset: Copy, FuncMysqlndErrorInfoSetClientError: Copy> Clone for StMysqlndErrorInfoMethods<FuncMysqlndErrorInfoReset, FuncMysqlndErrorInfoSetClientError> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_vio (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndVio<StMysqlndVioData> {
    pub data: *mut StMysqlndVioData,
    pub persistent: bool,
}
impl<StMysqlndVioData> Copy for StMysqlndVio<StMysqlndVioData> {}
impl<StMysqlndVioData> Clone for StMysqlndVio<StMysqlndVioData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_vio_data (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndVioData<PhpStream, MysqlndVioOptions, FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {
    pub stream: *mut PhpStream,
    pub ssl: bool,
    pub options: MysqlndVioOptions,
    pub unused_pad1: u8,
    pub persistent: bool,
    pub m: StMysqlndVioMethods<FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents>,
}
impl<PhpStream, MysqlndVioOptions: Copy, FuncMysqlndVioInit: Copy, FuncMysqlndVioDtor: Copy, FuncMysqlndVioConnect: Copy, FuncMysqlndVioCloseStream: Copy, FuncMysqlndVioOpenStream: Copy, FuncMysqlndVioGetStream: Copy, FuncMysqlndVioSetStream: Copy, FuncMysqlndVioHasValidStream: Copy, FuncMysqlndVioGetOpenStream: Copy, FuncMysqlndVioSetClientOption: Copy, FuncMysqlndVioPostConnectSetOpt: Copy, FuncMysqlndVioEnableSsl: Copy, FuncMysqlndVioDisableSsl: Copy, FuncMysqlndVioNetworkRead: Copy, FuncMysqlndVioNetworkWrite: Copy, FuncMysqlndVioConsumeUneatenData: Copy, FuncMysqlndVioFreeContents: Copy> Copy for StMysqlndVioData<PhpStream, MysqlndVioOptions, FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {}
impl<PhpStream, MysqlndVioOptions: Copy, FuncMysqlndVioInit: Copy, FuncMysqlndVioDtor: Copy, FuncMysqlndVioConnect: Copy, FuncMysqlndVioCloseStream: Copy, FuncMysqlndVioOpenStream: Copy, FuncMysqlndVioGetStream: Copy, FuncMysqlndVioSetStream: Copy, FuncMysqlndVioHasValidStream: Copy, FuncMysqlndVioGetOpenStream: Copy, FuncMysqlndVioSetClientOption: Copy, FuncMysqlndVioPostConnectSetOpt: Copy, FuncMysqlndVioEnableSsl: Copy, FuncMysqlndVioDisableSsl: Copy, FuncMysqlndVioNetworkRead: Copy, FuncMysqlndVioNetworkWrite: Copy, FuncMysqlndVioConsumeUneatenData: Copy, FuncMysqlndVioFreeContents: Copy> Clone for StMysqlndVioData<PhpStream, MysqlndVioOptions, FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_vio_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndVioMethods<FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {
    pub init: FuncMysqlndVioInit,
    pub dtor: FuncMysqlndVioDtor,
    pub connect: FuncMysqlndVioConnect,
    pub close_stream: FuncMysqlndVioCloseStream,
    pub open_pipe: FuncMysqlndVioOpenStream,
    pub open_tcp_or_unix: FuncMysqlndVioOpenStream,
    pub get_stream: FuncMysqlndVioGetStream,
    pub set_stream: FuncMysqlndVioSetStream,
    pub has_valid_stream: FuncMysqlndVioHasValidStream,
    pub get_open_stream: FuncMysqlndVioGetOpenStream,
    pub set_client_option: FuncMysqlndVioSetClientOption,
    pub post_connect_set_opt: FuncMysqlndVioPostConnectSetOpt,
    pub enable_ssl: FuncMysqlndVioEnableSsl,
    pub disable_ssl: FuncMysqlndVioDisableSsl,
    pub network_read: FuncMysqlndVioNetworkRead,
    pub network_write: FuncMysqlndVioNetworkWrite,
    pub consume_uneaten_data: FuncMysqlndVioConsumeUneatenData,
    pub free_contents: FuncMysqlndVioFreeContents,
}
impl<FuncMysqlndVioInit: Copy, FuncMysqlndVioDtor: Copy, FuncMysqlndVioConnect: Copy, FuncMysqlndVioCloseStream: Copy, FuncMysqlndVioOpenStream: Copy, FuncMysqlndVioGetStream: Copy, FuncMysqlndVioSetStream: Copy, FuncMysqlndVioHasValidStream: Copy, FuncMysqlndVioGetOpenStream: Copy, FuncMysqlndVioSetClientOption: Copy, FuncMysqlndVioPostConnectSetOpt: Copy, FuncMysqlndVioEnableSsl: Copy, FuncMysqlndVioDisableSsl: Copy, FuncMysqlndVioNetworkRead: Copy, FuncMysqlndVioNetworkWrite: Copy, FuncMysqlndVioConsumeUneatenData: Copy, FuncMysqlndVioFreeContents: Copy> Copy for StMysqlndVioMethods<FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {}
impl<FuncMysqlndVioInit: Copy, FuncMysqlndVioDtor: Copy, FuncMysqlndVioConnect: Copy, FuncMysqlndVioCloseStream: Copy, FuncMysqlndVioOpenStream: Copy, FuncMysqlndVioGetStream: Copy, FuncMysqlndVioSetStream: Copy, FuncMysqlndVioHasValidStream: Copy, FuncMysqlndVioGetOpenStream: Copy, FuncMysqlndVioSetClientOption: Copy, FuncMysqlndVioPostConnectSetOpt: Copy, FuncMysqlndVioEnableSsl: Copy, FuncMysqlndVioDisableSsl: Copy, FuncMysqlndVioNetworkRead: Copy, FuncMysqlndVioNetworkWrite: Copy, FuncMysqlndVioConsumeUneatenData: Copy, FuncMysqlndVioFreeContents: Copy> Clone for StMysqlndVioMethods<FuncMysqlndVioInit, FuncMysqlndVioDtor, FuncMysqlndVioConnect, FuncMysqlndVioCloseStream, FuncMysqlndVioOpenStream, FuncMysqlndVioGetStream, FuncMysqlndVioSetStream, FuncMysqlndVioHasValidStream, FuncMysqlndVioGetOpenStream, FuncMysqlndVioSetClientOption, FuncMysqlndVioPostConnectSetOpt, FuncMysqlndVioEnableSsl, FuncMysqlndVioDisableSsl, FuncMysqlndVioNetworkRead, FuncMysqlndVioNetworkWrite, FuncMysqlndVioConsumeUneatenData, FuncMysqlndVioFreeContents> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_vio_options (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndVioOptions<MysqlndSslPeer> {
    pub timeout_connect: core::ffi::c_uint,
    pub timeout_read: core::ffi::c_uint,
    pub timeout_write: core::ffi::c_uint,
    pub net_read_buffer_size: usize,
    pub ssl_key: *mut core::ffi::c_char,
    pub ssl_cert: *mut core::ffi::c_char,
    pub ssl_ca: *mut core::ffi::c_char,
    pub ssl_capath: *mut core::ffi::c_char,
    pub ssl_cipher: *mut core::ffi::c_char,
    pub ssl_passphrase: *mut core::ffi::c_char,
    pub ssl_verify_peer: MysqlndSslPeer,
}
impl<MysqlndSslPeer: Copy> Copy for StMysqlndVioOptions<MysqlndSslPeer> {}
impl<MysqlndSslPeer: Copy> Clone for StMysqlndVioOptions<MysqlndSslPeer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_session_options (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndSessionOptions<Hash, EnumMysqlndSessionProtocolType> {
    pub flags: core::ffi::c_uint,
    pub num_commands: core::ffi::c_uint,
    pub init_commands: *mut *mut core::ffi::c_char,
    pub cfg_file: *mut core::ffi::c_char,
    pub cfg_section: *mut core::ffi::c_char,
    pub auth_protocol: *mut core::ffi::c_char,
    pub connect_attr: *mut Hash,
    pub unused1: *mut core::ffi::c_char,
    pub unused2: *mut core::ffi::c_char,
    pub unused3: *mut core::ffi::c_char,
    pub protocol: EnumMysqlndSessionProtocolType,
    pub charset_name: *mut core::ffi::c_char,
    pub max_allowed_packet: core::ffi::c_uint,
    pub int_and_float_native: bool,
    pub local_infile_directory: *mut core::ffi::c_char,
}
impl<Hash, EnumMysqlndSessionProtocolType: Copy> Copy for StMysqlndSessionOptions<Hash, EnumMysqlndSessionProtocolType> {}
impl<Hash, EnumMysqlndSessionProtocolType: Copy> Clone for StMysqlndSessionOptions<Hash, EnumMysqlndSessionProtocolType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_res (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndRes<Zv, MysqlndConnData, EnumMysqlndResType, MysqlndResMetadata, MysqlndResBuffered, MysqlndResUnbuffered, MysqlndMemoryPool, MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {
    pub conn: *mut MysqlndConnData,
    pub type_0: EnumMysqlndResType,
    pub field_count: core::ffi::c_uint,
    pub row_data: *mut Zv,
    pub free_row_data: bool,
    pub meta: *mut MysqlndResMetadata,
    pub stored_data: *mut MysqlndResBuffered,
    pub unbuf: *mut MysqlndResUnbuffered,
    pub memory_pool: *mut MysqlndMemoryPool,
    pub m: StMysqlndResMethods<MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit>,
}
impl<Zv: Copy, MysqlndConnData, EnumMysqlndResType: Copy, MysqlndResMetadata, MysqlndResBuffered, MysqlndResUnbuffered, MysqlndMemoryPool, MysqlndFetchRowFunc: Copy, FuncMysqlndResUseResult: Copy, FuncMysqlndResStoreResult: Copy, FuncMysqlndResFetchInto: Copy, FuncMysqlndResFetchRowC: Copy, FuncMysqlndResNumRows: Copy, FuncMysqlndResNumFields: Copy, FuncMysqlndResSkipResult: Copy, FuncMysqlndResSeekData: Copy, FuncMysqlndResSeekField: Copy, FuncMysqlndResFieldTell: Copy, FuncMysqlndResFetchField: Copy, FuncMysqlndResFetchFieldDirect: Copy, FuncMysqlndResFetchFields: Copy, FuncMysqlndResReadResultMetadata: Copy, FuncMysqlndResFetchLengths: Copy, FuncMysqlndResStoreResultFetchData: Copy, FuncMysqlndResFreeResultBuffers: Copy, FuncMysqlndResFreeResult: Copy, FuncMysqlndResFreeResultContents: Copy, FuncMysqlndResResultMetaInit: Copy> Copy for StMysqlndRes<Zv, MysqlndConnData, EnumMysqlndResType, MysqlndResMetadata, MysqlndResBuffered, MysqlndResUnbuffered, MysqlndMemoryPool, MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {}
impl<Zv: Copy, MysqlndConnData, EnumMysqlndResType: Copy, MysqlndResMetadata, MysqlndResBuffered, MysqlndResUnbuffered, MysqlndMemoryPool, MysqlndFetchRowFunc: Copy, FuncMysqlndResUseResult: Copy, FuncMysqlndResStoreResult: Copy, FuncMysqlndResFetchInto: Copy, FuncMysqlndResFetchRowC: Copy, FuncMysqlndResNumRows: Copy, FuncMysqlndResNumFields: Copy, FuncMysqlndResSkipResult: Copy, FuncMysqlndResSeekData: Copy, FuncMysqlndResSeekField: Copy, FuncMysqlndResFieldTell: Copy, FuncMysqlndResFetchField: Copy, FuncMysqlndResFetchFieldDirect: Copy, FuncMysqlndResFetchFields: Copy, FuncMysqlndResReadResultMetadata: Copy, FuncMysqlndResFetchLengths: Copy, FuncMysqlndResStoreResultFetchData: Copy, FuncMysqlndResFreeResultBuffers: Copy, FuncMysqlndResFreeResult: Copy, FuncMysqlndResFreeResultContents: Copy, FuncMysqlndResResultMetaInit: Copy> Clone for StMysqlndRes<Zv, MysqlndConnData, EnumMysqlndResType, MysqlndResMetadata, MysqlndResBuffered, MysqlndResUnbuffered, MysqlndMemoryPool, MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_res_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResMethods<MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {
    pub fetch_row: MysqlndFetchRowFunc,
    pub use_result: FuncMysqlndResUseResult,
    pub store_result: FuncMysqlndResStoreResult,
    pub fetch_into: FuncMysqlndResFetchInto,
    pub fetch_row_c: FuncMysqlndResFetchRowC,
    pub num_rows: FuncMysqlndResNumRows,
    pub num_fields: FuncMysqlndResNumFields,
    pub skip_result: FuncMysqlndResSkipResult,
    pub seek_data: FuncMysqlndResSeekData,
    pub seek_field: FuncMysqlndResSeekField,
    pub field_tell: FuncMysqlndResFieldTell,
    pub fetch_field: FuncMysqlndResFetchField,
    pub fetch_field_direct: FuncMysqlndResFetchFieldDirect,
    pub fetch_fields: FuncMysqlndResFetchFields,
    pub read_result_metadata: FuncMysqlndResReadResultMetadata,
    pub fetch_lengths: FuncMysqlndResFetchLengths,
    pub store_result_fetch_data: FuncMysqlndResStoreResultFetchData,
    pub free_result_buffers: FuncMysqlndResFreeResultBuffers,
    pub free_result: FuncMysqlndResFreeResult,
    pub free_result_contents: FuncMysqlndResFreeResultContents,
    pub result_meta_init: FuncMysqlndResResultMetaInit,
    pub unused1: *mut core::ffi::c_void,
    pub unused2: *mut core::ffi::c_void,
    pub unused3: *mut core::ffi::c_void,
    pub unused4: *mut core::ffi::c_void,
    pub unused5: *mut core::ffi::c_void,
}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResUseResult: Copy, FuncMysqlndResStoreResult: Copy, FuncMysqlndResFetchInto: Copy, FuncMysqlndResFetchRowC: Copy, FuncMysqlndResNumRows: Copy, FuncMysqlndResNumFields: Copy, FuncMysqlndResSkipResult: Copy, FuncMysqlndResSeekData: Copy, FuncMysqlndResSeekField: Copy, FuncMysqlndResFieldTell: Copy, FuncMysqlndResFetchField: Copy, FuncMysqlndResFetchFieldDirect: Copy, FuncMysqlndResFetchFields: Copy, FuncMysqlndResReadResultMetadata: Copy, FuncMysqlndResFetchLengths: Copy, FuncMysqlndResStoreResultFetchData: Copy, FuncMysqlndResFreeResultBuffers: Copy, FuncMysqlndResFreeResult: Copy, FuncMysqlndResFreeResultContents: Copy, FuncMysqlndResResultMetaInit: Copy> Copy for StMysqlndResMethods<MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResUseResult: Copy, FuncMysqlndResStoreResult: Copy, FuncMysqlndResFetchInto: Copy, FuncMysqlndResFetchRowC: Copy, FuncMysqlndResNumRows: Copy, FuncMysqlndResNumFields: Copy, FuncMysqlndResSkipResult: Copy, FuncMysqlndResSeekData: Copy, FuncMysqlndResSeekField: Copy, FuncMysqlndResFieldTell: Copy, FuncMysqlndResFetchField: Copy, FuncMysqlndResFetchFieldDirect: Copy, FuncMysqlndResFetchFields: Copy, FuncMysqlndResReadResultMetadata: Copy, FuncMysqlndResFetchLengths: Copy, FuncMysqlndResStoreResultFetchData: Copy, FuncMysqlndResFreeResultBuffers: Copy, FuncMysqlndResFreeResult: Copy, FuncMysqlndResFreeResultContents: Copy, FuncMysqlndResResultMetaInit: Copy> Clone for StMysqlndResMethods<MysqlndFetchRowFunc, FuncMysqlndResUseResult, FuncMysqlndResStoreResult, FuncMysqlndResFetchInto, FuncMysqlndResFetchRowC, FuncMysqlndResNumRows, FuncMysqlndResNumFields, FuncMysqlndResSkipResult, FuncMysqlndResSeekData, FuncMysqlndResSeekField, FuncMysqlndResFieldTell, FuncMysqlndResFetchField, FuncMysqlndResFetchFieldDirect, FuncMysqlndResFetchFields, FuncMysqlndResReadResultMetadata, FuncMysqlndResFetchLengths, FuncMysqlndResStoreResultFetchData, FuncMysqlndResFreeResultBuffers, FuncMysqlndResFreeResult, FuncMysqlndResFreeResultContents, FuncMysqlndResResultMetaInit> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_result_metadata (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResultMetadata<MysqlndField, StMysqlndResMetaMethods> {
    pub fields: *mut MysqlndField,
    pub m: *mut StMysqlndResMetaMethods,
    pub current_field: core::ffi::c_uint,
    pub field_count: core::ffi::c_uint,
}
impl<MysqlndField, StMysqlndResMetaMethods> Copy for StMysqlndResultMetadata<MysqlndField, StMysqlndResMetaMethods> {}
impl<MysqlndField, StMysqlndResMetaMethods> Clone for StMysqlndResultMetadata<MysqlndField, StMysqlndResMetaMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_res_meta_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResMetaMethods<FuncMysqlndResMetaFetchField, FuncMysqlndResMetaFetchFieldDirect, FuncMysqlndResMetaFetchFields, FuncMysqlndResMetaFieldTell, FuncMysqlndResMetaFieldSeek, FuncMysqlndResMetaReadMetadata, FuncMysqlndResMetaCloneMetadata, FuncMysqlndResMetaFreeMetadata> {
    pub fetch_field: FuncMysqlndResMetaFetchField,
    pub fetch_field_direct: FuncMysqlndResMetaFetchFieldDirect,
    pub fetch_fields: FuncMysqlndResMetaFetchFields,
    pub field_tell: FuncMysqlndResMetaFieldTell,
    pub field_seek: FuncMysqlndResMetaFieldSeek,
    pub read_metadata: FuncMysqlndResMetaReadMetadata,
    pub clone_metadata: FuncMysqlndResMetaCloneMetadata,
    pub free_metadata: FuncMysqlndResMetaFreeMetadata,
}
impl<FuncMysqlndResMetaFetchField: Copy, FuncMysqlndResMetaFetchFieldDirect: Copy, FuncMysqlndResMetaFetchFields: Copy, FuncMysqlndResMetaFieldTell: Copy, FuncMysqlndResMetaFieldSeek: Copy, FuncMysqlndResMetaReadMetadata: Copy, FuncMysqlndResMetaCloneMetadata: Copy, FuncMysqlndResMetaFreeMetadata: Copy> Copy for StMysqlndResMetaMethods<FuncMysqlndResMetaFetchField, FuncMysqlndResMetaFetchFieldDirect, FuncMysqlndResMetaFetchFields, FuncMysqlndResMetaFieldTell, FuncMysqlndResMetaFieldSeek, FuncMysqlndResMetaReadMetadata, FuncMysqlndResMetaCloneMetadata, FuncMysqlndResMetaFreeMetadata> {}
impl<FuncMysqlndResMetaFetchField: Copy, FuncMysqlndResMetaFetchFieldDirect: Copy, FuncMysqlndResMetaFetchFields: Copy, FuncMysqlndResMetaFieldTell: Copy, FuncMysqlndResMetaFieldSeek: Copy, FuncMysqlndResMetaReadMetadata: Copy, FuncMysqlndResMetaCloneMetadata: Copy, FuncMysqlndResMetaFreeMetadata: Copy> Clone for StMysqlndResMetaMethods<FuncMysqlndResMetaFetchField, FuncMysqlndResMetaFetchFieldDirect, FuncMysqlndResMetaFetchFields, FuncMysqlndResMetaFieldTell, FuncMysqlndResMetaFieldSeek, FuncMysqlndResMetaReadMetadata, FuncMysqlndResMetaCloneMetadata, FuncMysqlndResMetaFreeMetadata> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_field (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndField<Str, MysqlndFieldTypes> {
    pub sname: *mut Str,
    pub is_numeric: bool,
    pub num_key: u64,
    pub name: *const core::ffi::c_char,
    pub org_name: *const core::ffi::c_char,
    pub table: *const core::ffi::c_char,
    pub org_table: *const core::ffi::c_char,
    pub db: *const core::ffi::c_char,
    pub catalog: *const core::ffi::c_char,
    pub def: *mut core::ffi::c_char,
    pub length: u64,
    pub name_length: core::ffi::c_uint,
    pub org_name_length: core::ffi::c_uint,
    pub table_length: core::ffi::c_uint,
    pub org_table_length: core::ffi::c_uint,
    pub db_length: core::ffi::c_uint,
    pub catalog_length: core::ffi::c_uint,
    pub def_length: core::ffi::c_uint,
    pub flags: core::ffi::c_uint,
    pub decimals: core::ffi::c_uint,
    pub charsetnr: core::ffi::c_uint,
    pub type_0: MysqlndFieldTypes,
    pub root: *mut core::ffi::c_char,
    pub root_len: usize,
}
impl<Str, MysqlndFieldTypes: Copy> Copy for StMysqlndField<Str, MysqlndFieldTypes> {}
impl<Str, MysqlndFieldTypes: Copy> Clone for StMysqlndField<Str, MysqlndFieldTypes> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_row_buffer (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndRowBuffer {
    pub ptr: *mut core::ffi::c_void,
    pub size: usize,
}
impl Copy for StMysqlndRowBuffer {}
impl Clone for StMysqlndRowBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_stmt_data (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndStmtData<Zv, MysqlndConnData, EnumMysqlndStmtState, MysqlndRes, MysqlndParamBind, MysqlndResultBind, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndStmtUseOrStoreFunc, MysqlndCmdBuffer> {
    pub conn: *mut MysqlndConnData,
    pub stmt_id: u64,
    pub flags: u64,
    pub state: EnumMysqlndStmtState,
    pub result: *mut MysqlndRes,
    pub field_count: core::ffi::c_uint,
    pub param_count: core::ffi::c_uint,
    pub send_types_to_server: core::ffi::c_uchar,
    pub param_bind: *mut MysqlndParamBind,
    pub result_bind: *mut MysqlndResultBind,
    pub upsert_status: *mut MysqlndUpsertStatus,
    pub upsert_status_impl: MysqlndUpsertStatus,
    pub error_info: *mut MysqlndErrorInfo,
    pub error_info_impl: MysqlndErrorInfo,
    pub update_max_length: bool,
    pub cursor_exists: bool,
    pub default_rset_handler: MysqlndStmtUseOrStoreFunc,
    pub execute_read_cb: Zv,
    pub execute_err_cb: Zv,
    pub in_execute_read_cb: bool,
    pub in_execute_err_cb: bool,
    pub execute_cmd_buffer: MysqlndCmdBuffer,
    pub execute_count: core::ffi::c_uint,
}
impl<Zv: Copy, MysqlndConnData, EnumMysqlndStmtState: Copy, MysqlndRes, MysqlndParamBind, MysqlndResultBind, MysqlndUpsertStatus: Copy, MysqlndErrorInfo: Copy, MysqlndStmtUseOrStoreFunc: Copy, MysqlndCmdBuffer: Copy> Copy for StMysqlndStmtData<Zv, MysqlndConnData, EnumMysqlndStmtState, MysqlndRes, MysqlndParamBind, MysqlndResultBind, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndStmtUseOrStoreFunc, MysqlndCmdBuffer> {}
impl<Zv: Copy, MysqlndConnData, EnumMysqlndStmtState: Copy, MysqlndRes, MysqlndParamBind, MysqlndResultBind, MysqlndUpsertStatus: Copy, MysqlndErrorInfo: Copy, MysqlndStmtUseOrStoreFunc: Copy, MysqlndCmdBuffer: Copy> Clone for StMysqlndStmtData<Zv, MysqlndConnData, EnumMysqlndStmtState, MysqlndRes, MysqlndParamBind, MysqlndResultBind, MysqlndUpsertStatus, MysqlndErrorInfo, MysqlndStmtUseOrStoreFunc, MysqlndCmdBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_stmt (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndStmt<MysqlndStmtData, StMysqlndStmtMethods> {
    pub data: *mut MysqlndStmtData,
    pub m: *mut StMysqlndStmtMethods,
}
impl<MysqlndStmtData, StMysqlndStmtMethods> Copy for StMysqlndStmt<MysqlndStmtData, StMysqlndStmtMethods> {}
impl<MysqlndStmtData, StMysqlndStmtMethods> Clone for StMysqlndStmt<MysqlndStmtData, StMysqlndStmtMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_stmt_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndStmtMethods<FuncMysqlndStmtPrepare, FuncMysqlndStmtSendExecute, FuncMysqlndStmtExecute, FuncMysqlndStmtUseResult, FuncMysqlndStmtStoreResult, FuncMysqlndStmtGetResult, FuncMysqlndStmtMoreResults, FuncMysqlndStmtNextResult, FuncMysqlndStmtFreeResult, FuncMysqlndStmtSeekData, FuncMysqlndStmtReset, FuncMysqlndStmtCloseOnServer, FuncMysqlndStmtDtor, FuncMysqlndStmtFetch, FuncMysqlndStmtBindParameters, FuncMysqlndStmtBindOneParameter, FuncMysqlndStmtRefreshBindParam, FuncMysqlndStmtBindResult, FuncMysqlndStmtBindOneResult, FuncMysqlndStmtSendLongData, FuncMysqlndStmtGetResultMetadata, FuncMysqlndStmtGetLastInsertId, FuncMysqlndStmtGetAffectedRows, FuncMysqlndStmtGetNumRows, FuncMysqlndStmtGetParamCount, FuncMysqlndStmtGetFieldCount, FuncMysqlndStmtGetWarningCount, FuncMysqlndStmtGetErrorNo, FuncMysqlndStmtGetErrorStr, FuncMysqlndStmtGetSqlstate, FuncMysqlndStmtGetAttribute, FuncMysqlndStmtSetAttribute, FuncMysqlndStmtAllocParamBind, FuncMysqlndStmtAllocResultBind, FuncMysqlndStmtFreeParameterBind, FuncMysqlndStmtFreeResultBind, FuncMysqlndStmtServerStatus, FuncMysqlndStmtGenerateExecuteRequest, FuncMysqlndStmtParseExecuteResponse, FuncMysqlndStmtFreeStmtContent, FuncMysqlndStmtFlush, FuncMysqlndStmtFreeStmtResult> {
    pub prepare: FuncMysqlndStmtPrepare,
    pub send_execute: FuncMysqlndStmtSendExecute,
    pub execute: FuncMysqlndStmtExecute,
    pub use_result: FuncMysqlndStmtUseResult,
    pub store_result: FuncMysqlndStmtStoreResult,
    pub get_result: FuncMysqlndStmtGetResult,
    pub more_results: FuncMysqlndStmtMoreResults,
    pub next_result: FuncMysqlndStmtNextResult,
    pub free_result: FuncMysqlndStmtFreeResult,
    pub seek_data: FuncMysqlndStmtSeekData,
    pub reset: FuncMysqlndStmtReset,
    pub close_on_server: FuncMysqlndStmtCloseOnServer,
    pub dtor: FuncMysqlndStmtDtor,
    pub fetch: FuncMysqlndStmtFetch,
    pub bind_parameters: FuncMysqlndStmtBindParameters,
    pub bind_one_parameter: FuncMysqlndStmtBindOneParameter,
    pub refresh_bind_param: FuncMysqlndStmtRefreshBindParam,
    pub bind_result: FuncMysqlndStmtBindResult,
    pub bind_one_result: FuncMysqlndStmtBindOneResult,
    pub send_long_data: FuncMysqlndStmtSendLongData,
    pub get_result_metadata: FuncMysqlndStmtGetResultMetadata,
    pub get_last_insert_id: FuncMysqlndStmtGetLastInsertId,
    pub get_affected_rows: FuncMysqlndStmtGetAffectedRows,
    pub get_num_rows: FuncMysqlndStmtGetNumRows,
    pub get_param_count: FuncMysqlndStmtGetParamCount,
    pub get_field_count: FuncMysqlndStmtGetFieldCount,
    pub get_warning_count: FuncMysqlndStmtGetWarningCount,
    pub get_error_no: FuncMysqlndStmtGetErrorNo,
    pub get_error_str: FuncMysqlndStmtGetErrorStr,
    pub get_sqlstate: FuncMysqlndStmtGetSqlstate,
    pub get_attribute: FuncMysqlndStmtGetAttribute,
    pub set_attribute: FuncMysqlndStmtSetAttribute,
    pub alloc_parameter_bind: FuncMysqlndStmtAllocParamBind,
    pub alloc_result_bind: FuncMysqlndStmtAllocResultBind,
    pub free_parameter_bind: FuncMysqlndStmtFreeParameterBind,
    pub free_result_bind: FuncMysqlndStmtFreeResultBind,
    pub get_server_status: FuncMysqlndStmtServerStatus,
    pub generate_execute_request: FuncMysqlndStmtGenerateExecuteRequest,
    pub parse_execute_response: FuncMysqlndStmtParseExecuteResponse,
    pub free_stmt_content: FuncMysqlndStmtFreeStmtContent,
    pub flush: FuncMysqlndStmtFlush,
    pub free_stmt_result: FuncMysqlndStmtFreeStmtResult,
}
impl<FuncMysqlndStmtPrepare: Copy, FuncMysqlndStmtSendExecute: Copy, FuncMysqlndStmtExecute: Copy, FuncMysqlndStmtUseResult: Copy, FuncMysqlndStmtStoreResult: Copy, FuncMysqlndStmtGetResult: Copy, FuncMysqlndStmtMoreResults: Copy, FuncMysqlndStmtNextResult: Copy, FuncMysqlndStmtFreeResult: Copy, FuncMysqlndStmtSeekData: Copy, FuncMysqlndStmtReset: Copy, FuncMysqlndStmtCloseOnServer: Copy, FuncMysqlndStmtDtor: Copy, FuncMysqlndStmtFetch: Copy, FuncMysqlndStmtBindParameters: Copy, FuncMysqlndStmtBindOneParameter: Copy, FuncMysqlndStmtRefreshBindParam: Copy, FuncMysqlndStmtBindResult: Copy, FuncMysqlndStmtBindOneResult: Copy, FuncMysqlndStmtSendLongData: Copy, FuncMysqlndStmtGetResultMetadata: Copy, FuncMysqlndStmtGetLastInsertId: Copy, FuncMysqlndStmtGetAffectedRows: Copy, FuncMysqlndStmtGetNumRows: Copy, FuncMysqlndStmtGetParamCount: Copy, FuncMysqlndStmtGetFieldCount: Copy, FuncMysqlndStmtGetWarningCount: Copy, FuncMysqlndStmtGetErrorNo: Copy, FuncMysqlndStmtGetErrorStr: Copy, FuncMysqlndStmtGetSqlstate: Copy, FuncMysqlndStmtGetAttribute: Copy, FuncMysqlndStmtSetAttribute: Copy, FuncMysqlndStmtAllocParamBind: Copy, FuncMysqlndStmtAllocResultBind: Copy, FuncMysqlndStmtFreeParameterBind: Copy, FuncMysqlndStmtFreeResultBind: Copy, FuncMysqlndStmtServerStatus: Copy, FuncMysqlndStmtGenerateExecuteRequest: Copy, FuncMysqlndStmtParseExecuteResponse: Copy, FuncMysqlndStmtFreeStmtContent: Copy, FuncMysqlndStmtFlush: Copy, FuncMysqlndStmtFreeStmtResult: Copy> Copy for StMysqlndStmtMethods<FuncMysqlndStmtPrepare, FuncMysqlndStmtSendExecute, FuncMysqlndStmtExecute, FuncMysqlndStmtUseResult, FuncMysqlndStmtStoreResult, FuncMysqlndStmtGetResult, FuncMysqlndStmtMoreResults, FuncMysqlndStmtNextResult, FuncMysqlndStmtFreeResult, FuncMysqlndStmtSeekData, FuncMysqlndStmtReset, FuncMysqlndStmtCloseOnServer, FuncMysqlndStmtDtor, FuncMysqlndStmtFetch, FuncMysqlndStmtBindParameters, FuncMysqlndStmtBindOneParameter, FuncMysqlndStmtRefreshBindParam, FuncMysqlndStmtBindResult, FuncMysqlndStmtBindOneResult, FuncMysqlndStmtSendLongData, FuncMysqlndStmtGetResultMetadata, FuncMysqlndStmtGetLastInsertId, FuncMysqlndStmtGetAffectedRows, FuncMysqlndStmtGetNumRows, FuncMysqlndStmtGetParamCount, FuncMysqlndStmtGetFieldCount, FuncMysqlndStmtGetWarningCount, FuncMysqlndStmtGetErrorNo, FuncMysqlndStmtGetErrorStr, FuncMysqlndStmtGetSqlstate, FuncMysqlndStmtGetAttribute, FuncMysqlndStmtSetAttribute, FuncMysqlndStmtAllocParamBind, FuncMysqlndStmtAllocResultBind, FuncMysqlndStmtFreeParameterBind, FuncMysqlndStmtFreeResultBind, FuncMysqlndStmtServerStatus, FuncMysqlndStmtGenerateExecuteRequest, FuncMysqlndStmtParseExecuteResponse, FuncMysqlndStmtFreeStmtContent, FuncMysqlndStmtFlush, FuncMysqlndStmtFreeStmtResult> {}
impl<FuncMysqlndStmtPrepare: Copy, FuncMysqlndStmtSendExecute: Copy, FuncMysqlndStmtExecute: Copy, FuncMysqlndStmtUseResult: Copy, FuncMysqlndStmtStoreResult: Copy, FuncMysqlndStmtGetResult: Copy, FuncMysqlndStmtMoreResults: Copy, FuncMysqlndStmtNextResult: Copy, FuncMysqlndStmtFreeResult: Copy, FuncMysqlndStmtSeekData: Copy, FuncMysqlndStmtReset: Copy, FuncMysqlndStmtCloseOnServer: Copy, FuncMysqlndStmtDtor: Copy, FuncMysqlndStmtFetch: Copy, FuncMysqlndStmtBindParameters: Copy, FuncMysqlndStmtBindOneParameter: Copy, FuncMysqlndStmtRefreshBindParam: Copy, FuncMysqlndStmtBindResult: Copy, FuncMysqlndStmtBindOneResult: Copy, FuncMysqlndStmtSendLongData: Copy, FuncMysqlndStmtGetResultMetadata: Copy, FuncMysqlndStmtGetLastInsertId: Copy, FuncMysqlndStmtGetAffectedRows: Copy, FuncMysqlndStmtGetNumRows: Copy, FuncMysqlndStmtGetParamCount: Copy, FuncMysqlndStmtGetFieldCount: Copy, FuncMysqlndStmtGetWarningCount: Copy, FuncMysqlndStmtGetErrorNo: Copy, FuncMysqlndStmtGetErrorStr: Copy, FuncMysqlndStmtGetSqlstate: Copy, FuncMysqlndStmtGetAttribute: Copy, FuncMysqlndStmtSetAttribute: Copy, FuncMysqlndStmtAllocParamBind: Copy, FuncMysqlndStmtAllocResultBind: Copy, FuncMysqlndStmtFreeParameterBind: Copy, FuncMysqlndStmtFreeResultBind: Copy, FuncMysqlndStmtServerStatus: Copy, FuncMysqlndStmtGenerateExecuteRequest: Copy, FuncMysqlndStmtParseExecuteResponse: Copy, FuncMysqlndStmtFreeStmtContent: Copy, FuncMysqlndStmtFlush: Copy, FuncMysqlndStmtFreeStmtResult: Copy> Clone for StMysqlndStmtMethods<FuncMysqlndStmtPrepare, FuncMysqlndStmtSendExecute, FuncMysqlndStmtExecute, FuncMysqlndStmtUseResult, FuncMysqlndStmtStoreResult, FuncMysqlndStmtGetResult, FuncMysqlndStmtMoreResults, FuncMysqlndStmtNextResult, FuncMysqlndStmtFreeResult, FuncMysqlndStmtSeekData, FuncMysqlndStmtReset, FuncMysqlndStmtCloseOnServer, FuncMysqlndStmtDtor, FuncMysqlndStmtFetch, FuncMysqlndStmtBindParameters, FuncMysqlndStmtBindOneParameter, FuncMysqlndStmtRefreshBindParam, FuncMysqlndStmtBindResult, FuncMysqlndStmtBindOneResult, FuncMysqlndStmtSendLongData, FuncMysqlndStmtGetResultMetadata, FuncMysqlndStmtGetLastInsertId, FuncMysqlndStmtGetAffectedRows, FuncMysqlndStmtGetNumRows, FuncMysqlndStmtGetParamCount, FuncMysqlndStmtGetFieldCount, FuncMysqlndStmtGetWarningCount, FuncMysqlndStmtGetErrorNo, FuncMysqlndStmtGetErrorStr, FuncMysqlndStmtGetSqlstate, FuncMysqlndStmtGetAttribute, FuncMysqlndStmtSetAttribute, FuncMysqlndStmtAllocParamBind, FuncMysqlndStmtAllocResultBind, FuncMysqlndStmtFreeParameterBind, FuncMysqlndStmtFreeResultBind, FuncMysqlndStmtServerStatus, FuncMysqlndStmtGenerateExecuteRequest, FuncMysqlndStmtParseExecuteResponse, FuncMysqlndStmtFreeStmtContent, FuncMysqlndStmtFlush, FuncMysqlndStmtFreeStmtResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_result_bind (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResultBind<Zv> {
    pub zv: Zv,
    pub bound: bool,
}
impl<Zv: Copy> Copy for StMysqlndResultBind<Zv> {}
impl<Zv: Copy> Clone for StMysqlndResultBind<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_param_bind (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndParamBind<Zv, EnumParamBindFlags> {
    pub zv: Zv,
    pub type_0: u8,
    pub flags: EnumParamBindFlags,
}
impl<Zv: Copy, EnumParamBindFlags: Copy> Copy for StMysqlndParamBind<Zv, EnumParamBindFlags> {}
impl<Zv: Copy, EnumParamBindFlags: Copy> Clone for StMysqlndParamBind<Zv, EnumParamBindFlags> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_upsert_status (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndUpsertStatus<StMysqlndUpsertStatusMethods> {
    pub warning_count: core::ffi::c_uint,
    pub server_status: core::ffi::c_uint,
    pub affected_rows: u64,
    pub last_insert_id: u64,
    pub m: *mut StMysqlndUpsertStatusMethods,
}
impl<StMysqlndUpsertStatusMethods> Copy for StMysqlndUpsertStatus<StMysqlndUpsertStatusMethods> {}
impl<StMysqlndUpsertStatusMethods> Clone for StMysqlndUpsertStatus<StMysqlndUpsertStatusMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_upsert_status_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndUpsertStatusMethods<FuncMysqlndUpsertStatusReset, FuncMysqlndUpsertStatusSetAffectedRowsToError> {
    pub reset: FuncMysqlndUpsertStatusReset,
    pub set_affected_rows_to_error: FuncMysqlndUpsertStatusSetAffectedRowsToError,
}
impl<FuncMysqlndUpsertStatusReset: Copy, FuncMysqlndUpsertStatusSetAffectedRowsToError: Copy> Copy for StMysqlndUpsertStatusMethods<FuncMysqlndUpsertStatusReset, FuncMysqlndUpsertStatusSetAffectedRowsToError> {}
impl<FuncMysqlndUpsertStatusReset: Copy, FuncMysqlndUpsertStatusSetAffectedRowsToError: Copy> Clone for StMysqlndUpsertStatusMethods<FuncMysqlndUpsertStatusReset, FuncMysqlndUpsertStatusSetAffectedRowsToError> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_unbuffered_result (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndUnbufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, StMysqlndPacketRow, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {
    pub m: StMysqlndResultUnbufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult>,
    pub row_count: u64,
    pub last_row_buffer: MysqlndRowBuffer,
    pub lengths: *mut usize,
    pub result_set_memory_pool: *mut MysqlndMemoryPool,
    pub row_packet: *mut StMysqlndPacketRow,
    pub field_count: core::ffi::c_uint,
    pub eof_reached: bool,
    pub stmt: *mut MysqlndStmtData,
}
impl<MysqlndRowBuffer: Copy, MysqlndMemoryPool, StMysqlndPacketRow, MysqlndStmtData, MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultUnbufferedNumRows: Copy, FuncMysqlndResultUnbufferedFetchLengths: Copy, FuncMysqlndResultUnbufferedFreeResult: Copy> Copy for StMysqlndUnbufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, StMysqlndPacketRow, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {}
impl<MysqlndRowBuffer: Copy, MysqlndMemoryPool, StMysqlndPacketRow, MysqlndStmtData, MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultUnbufferedNumRows: Copy, FuncMysqlndResultUnbufferedFetchLengths: Copy, FuncMysqlndResultUnbufferedFreeResult: Copy> Clone for StMysqlndUnbufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, StMysqlndPacketRow, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_result_unbuffered_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResultUnbufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {
    pub fetch_row: MysqlndFetchRowFunc,
    pub row_decoder: FuncMysqlndResRowDecoder,
    pub num_rows: FuncMysqlndResultUnbufferedNumRows,
    pub fetch_lengths: FuncMysqlndResultUnbufferedFetchLengths,
    pub free_result: FuncMysqlndResultUnbufferedFreeResult,
}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultUnbufferedNumRows: Copy, FuncMysqlndResultUnbufferedFetchLengths: Copy, FuncMysqlndResultUnbufferedFreeResult: Copy> Copy for StMysqlndResultUnbufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultUnbufferedNumRows: Copy, FuncMysqlndResultUnbufferedFetchLengths: Copy, FuncMysqlndResultUnbufferedFreeResult: Copy> Clone for StMysqlndResultUnbufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultUnbufferedNumRows, FuncMysqlndResultUnbufferedFetchLengths, FuncMysqlndResultUnbufferedFreeResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_buffered_result (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndBufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, MysqlndErrorInfo, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {
    pub m: StMysqlndResultBufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult>,
    pub row_buffers: *mut MysqlndRowBuffer,
    pub row_count: u64,
    pub lengths: *mut usize,
    pub result_set_memory_pool: *mut MysqlndMemoryPool,
    pub references: core::ffi::c_uint,
    pub error_info: MysqlndErrorInfo,
    pub field_count: core::ffi::c_uint,
    pub stmt: *mut MysqlndStmtData,
    pub current_row: u64,
    pub unused1: *mut core::ffi::c_void,
    pub unused2: *mut core::ffi::c_void,
    pub unused3: *mut core::ffi::c_void,
}
impl<MysqlndRowBuffer, MysqlndMemoryPool, MysqlndErrorInfo: Copy, MysqlndStmtData, MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultBufferedNumRows: Copy, FuncMysqlndResultBufferedFetchLengths: Copy, FuncMysqlndResultBufferedDataSeek: Copy, FuncMysqlndResultBufferedFreeResult: Copy> Copy for StMysqlndBufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, MysqlndErrorInfo, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {}
impl<MysqlndRowBuffer, MysqlndMemoryPool, MysqlndErrorInfo: Copy, MysqlndStmtData, MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultBufferedNumRows: Copy, FuncMysqlndResultBufferedFetchLengths: Copy, FuncMysqlndResultBufferedDataSeek: Copy, FuncMysqlndResultBufferedFreeResult: Copy> Clone for StMysqlndBufferedResult<MysqlndRowBuffer, MysqlndMemoryPool, MysqlndErrorInfo, MysqlndStmtData, MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_result_buffered_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndResultBufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {
    pub fetch_row: MysqlndFetchRowFunc,
    pub row_decoder: FuncMysqlndResRowDecoder,
    pub num_rows: FuncMysqlndResultBufferedNumRows,
    pub fetch_lengths: FuncMysqlndResultBufferedFetchLengths,
    pub data_seek: FuncMysqlndResultBufferedDataSeek,
    pub free_result: FuncMysqlndResultBufferedFreeResult,
}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultBufferedNumRows: Copy, FuncMysqlndResultBufferedFetchLengths: Copy, FuncMysqlndResultBufferedDataSeek: Copy, FuncMysqlndResultBufferedFreeResult: Copy> Copy for StMysqlndResultBufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {}
impl<MysqlndFetchRowFunc: Copy, FuncMysqlndResRowDecoder: Copy, FuncMysqlndResultBufferedNumRows: Copy, FuncMysqlndResultBufferedFetchLengths: Copy, FuncMysqlndResultBufferedDataSeek: Copy, FuncMysqlndResultBufferedFreeResult: Copy> Clone for StMysqlndResultBufferedMethods<MysqlndFetchRowFunc, FuncMysqlndResRowDecoder, FuncMysqlndResultBufferedNumRows, FuncMysqlndResultBufferedFetchLengths, FuncMysqlndResultBufferedDataSeek, FuncMysqlndResultBufferedFreeResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_command_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndCommandMethods<FuncMysqlndExecuteComSetOption, FuncMysqlndExecuteComDebug, FuncMysqlndExecuteComInitDb, FuncMysqlndExecuteComPing, FuncMysqlndExecuteComStatistics, FuncMysqlndExecuteComProcessKill, FuncMysqlndExecuteComRefresh, FuncMysqlndExecuteComQuit, FuncMysqlndExecuteComQuery, FuncMysqlndExecuteComChangeUser, FuncMysqlndExecuteComReapResult, FuncMysqlndExecuteComStmtPrepare, FuncMysqlndExecuteComStmtExecute, FuncMysqlndExecuteComStmtFetch, FuncMysqlndExecuteComStmtReset, FuncMysqlndExecuteComStmtSendLongData, FuncMysqlndExecuteComStmtClose, FuncMysqlndExecuteComEnableSsl, FuncMysqlndExecuteComHandshake> {
    pub set_option: FuncMysqlndExecuteComSetOption,
    pub debug: FuncMysqlndExecuteComDebug,
    pub init_db: FuncMysqlndExecuteComInitDb,
    pub ping: FuncMysqlndExecuteComPing,
    pub statistics: FuncMysqlndExecuteComStatistics,
    pub process_kill: FuncMysqlndExecuteComProcessKill,
    pub refresh: FuncMysqlndExecuteComRefresh,
    pub quit: FuncMysqlndExecuteComQuit,
    pub query: FuncMysqlndExecuteComQuery,
    pub change_user: FuncMysqlndExecuteComChangeUser,
    pub reap_result: FuncMysqlndExecuteComReapResult,
    pub stmt_prepare: FuncMysqlndExecuteComStmtPrepare,
    pub stmt_execute: FuncMysqlndExecuteComStmtExecute,
    pub stmt_fetch: FuncMysqlndExecuteComStmtFetch,
    pub stmt_reset: FuncMysqlndExecuteComStmtReset,
    pub stmt_send_long_data: FuncMysqlndExecuteComStmtSendLongData,
    pub stmt_close: FuncMysqlndExecuteComStmtClose,
    pub enable_ssl: FuncMysqlndExecuteComEnableSsl,
    pub handshake: FuncMysqlndExecuteComHandshake,
}
impl<FuncMysqlndExecuteComSetOption: Copy, FuncMysqlndExecuteComDebug: Copy, FuncMysqlndExecuteComInitDb: Copy, FuncMysqlndExecuteComPing: Copy, FuncMysqlndExecuteComStatistics: Copy, FuncMysqlndExecuteComProcessKill: Copy, FuncMysqlndExecuteComRefresh: Copy, FuncMysqlndExecuteComQuit: Copy, FuncMysqlndExecuteComQuery: Copy, FuncMysqlndExecuteComChangeUser: Copy, FuncMysqlndExecuteComReapResult: Copy, FuncMysqlndExecuteComStmtPrepare: Copy, FuncMysqlndExecuteComStmtExecute: Copy, FuncMysqlndExecuteComStmtFetch: Copy, FuncMysqlndExecuteComStmtReset: Copy, FuncMysqlndExecuteComStmtSendLongData: Copy, FuncMysqlndExecuteComStmtClose: Copy, FuncMysqlndExecuteComEnableSsl: Copy, FuncMysqlndExecuteComHandshake: Copy> Copy for StMysqlndCommandMethods<FuncMysqlndExecuteComSetOption, FuncMysqlndExecuteComDebug, FuncMysqlndExecuteComInitDb, FuncMysqlndExecuteComPing, FuncMysqlndExecuteComStatistics, FuncMysqlndExecuteComProcessKill, FuncMysqlndExecuteComRefresh, FuncMysqlndExecuteComQuit, FuncMysqlndExecuteComQuery, FuncMysqlndExecuteComChangeUser, FuncMysqlndExecuteComReapResult, FuncMysqlndExecuteComStmtPrepare, FuncMysqlndExecuteComStmtExecute, FuncMysqlndExecuteComStmtFetch, FuncMysqlndExecuteComStmtReset, FuncMysqlndExecuteComStmtSendLongData, FuncMysqlndExecuteComStmtClose, FuncMysqlndExecuteComEnableSsl, FuncMysqlndExecuteComHandshake> {}
impl<FuncMysqlndExecuteComSetOption: Copy, FuncMysqlndExecuteComDebug: Copy, FuncMysqlndExecuteComInitDb: Copy, FuncMysqlndExecuteComPing: Copy, FuncMysqlndExecuteComStatistics: Copy, FuncMysqlndExecuteComProcessKill: Copy, FuncMysqlndExecuteComRefresh: Copy, FuncMysqlndExecuteComQuit: Copy, FuncMysqlndExecuteComQuery: Copy, FuncMysqlndExecuteComChangeUser: Copy, FuncMysqlndExecuteComReapResult: Copy, FuncMysqlndExecuteComStmtPrepare: Copy, FuncMysqlndExecuteComStmtExecute: Copy, FuncMysqlndExecuteComStmtFetch: Copy, FuncMysqlndExecuteComStmtReset: Copy, FuncMysqlndExecuteComStmtSendLongData: Copy, FuncMysqlndExecuteComStmtClose: Copy, FuncMysqlndExecuteComEnableSsl: Copy, FuncMysqlndExecuteComHandshake: Copy> Clone for StMysqlndCommandMethods<FuncMysqlndExecuteComSetOption, FuncMysqlndExecuteComDebug, FuncMysqlndExecuteComInitDb, FuncMysqlndExecuteComPing, FuncMysqlndExecuteComStatistics, FuncMysqlndExecuteComProcessKill, FuncMysqlndExecuteComRefresh, FuncMysqlndExecuteComQuit, FuncMysqlndExecuteComQuery, FuncMysqlndExecuteComChangeUser, FuncMysqlndExecuteComReapResult, FuncMysqlndExecuteComStmtPrepare, FuncMysqlndExecuteComStmtExecute, FuncMysqlndExecuteComStmtFetch, FuncMysqlndExecuteComStmtReset, FuncMysqlndExecuteComStmtSendLongData, FuncMysqlndExecuteComStmtClose, FuncMysqlndExecuteComEnableSsl, FuncMysqlndExecuteComHandshake> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_object_factory_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndObjectFactoryMethods<FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {
    pub get_connection: FuncMysqlndObjectFactoryGetConnection,
    pub clone_connection_object: FuncMysqlndObjectFactoryCloneConnectionObject,
    pub get_prepared_statement: FuncMysqlndObjectFactoryGetPreparedStatement,
    pub get_protocol_frame_codec: FuncMysqlndObjectFactoryGetPfc,
    pub get_vio: FuncMysqlndObjectFactoryGetVio,
    pub get_protocol_payload_decoder_factory:
        FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory,
}
impl<FuncMysqlndObjectFactoryGetConnection: Copy, FuncMysqlndObjectFactoryCloneConnectionObject: Copy, FuncMysqlndObjectFactoryGetPreparedStatement: Copy, FuncMysqlndObjectFactoryGetPfc: Copy, FuncMysqlndObjectFactoryGetVio: Copy, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory: Copy> Copy for StMysqlndObjectFactoryMethods<FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {}
impl<FuncMysqlndObjectFactoryGetConnection: Copy, FuncMysqlndObjectFactoryCloneConnectionObject: Copy, FuncMysqlndObjectFactoryGetPreparedStatement: Copy, FuncMysqlndObjectFactoryGetPfc: Copy, FuncMysqlndObjectFactoryGetVio: Copy, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory: Copy> Clone for StMysqlndObjectFactoryMethods<FuncMysqlndObjectFactoryGetConnection, FuncMysqlndObjectFactoryCloneConnectionObject, FuncMysqlndObjectFactoryGetPreparedStatement, FuncMysqlndObjectFactoryGetPfc, FuncMysqlndObjectFactoryGetVio, FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_protocol_payload_decoder_factory (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndProtocolPayloadDecoderFactory<MysqlndConnData, FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {
    pub conn: *mut MysqlndConnData,
    pub persistent: bool,
    pub m: StMysqlndProtocolPayloadDecoderFactoryMethods<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof>,
}
impl<MysqlndConnData, FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommand: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof: Copy> Copy for StMysqlndProtocolPayloadDecoderFactory<MysqlndConnData, FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {}
impl<MysqlndConnData, FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommand: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof: Copy> Clone for StMysqlndProtocolPayloadDecoderFactory<MysqlndConnData, FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_protocol_payload_decoder_factory_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndProtocolPayloadDecoderFactoryMethods<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {
    pub init_greet_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket,
    pub init_auth_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket,
    pub init_auth_response_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket,
    pub init_change_auth_response_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket,
    pub init_ok_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket,
    pub init_command_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket,
    pub init_eof_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket,
    pub init_rset_header_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket,
    pub init_result_field_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket,
    pub init_row_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket,
    pub init_stats_packet: FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket,
    pub init_prepare_response_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket,
    pub init_change_user_response_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket,
    pub init_sha256_pk_request_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket,
    pub init_sha256_pk_request_response_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket,
    pub init_cached_sha2_result_packet:
        FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket,
    pub send_command: FuncMysqlndProtocolPayloadDecoderFactorySendCommand,
    pub send_command_handle_response:
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse,
    pub send_command_handle_OK:
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk,
    pub send_command_handle_EOF:
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof,
}
impl<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommand: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof: Copy> Copy for StMysqlndProtocolPayloadDecoderFactoryMethods<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {}
impl<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket: Copy, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommand: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk: Copy, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof: Copy> Clone for StMysqlndProtocolPayloadDecoderFactoryMethods<FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket, FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket, FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket, FuncMysqlndProtocolPayloadDecoderFactorySendCommand, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOk, FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEof> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_connection_state (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnectionState<MysqlndConnectionState, StMysqlndConnectionStateMethods> {
    pub state: MysqlndConnectionState,
    pub m: *mut StMysqlndConnectionStateMethods,
}
impl<MysqlndConnectionState: Copy, StMysqlndConnectionStateMethods> Copy for StMysqlndConnectionState<MysqlndConnectionState, StMysqlndConnectionStateMethods> {}
impl<MysqlndConnectionState: Copy, StMysqlndConnectionStateMethods> Clone for StMysqlndConnectionState<MysqlndConnectionState, StMysqlndConnectionStateMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_connection_state_methods (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndConnectionStateMethods<FuncMysqlndConnectionStateGet, FuncMysqlndConnectionStateSet> {
    pub get: FuncMysqlndConnectionStateGet,
    pub set: FuncMysqlndConnectionStateSet,
}
impl<FuncMysqlndConnectionStateGet: Copy, FuncMysqlndConnectionStateSet: Copy> Copy for StMysqlndConnectionStateMethods<FuncMysqlndConnectionStateGet, FuncMysqlndConnectionStateSet> {}
impl<FuncMysqlndConnectionStateGet: Copy, FuncMysqlndConnectionStateSet: Copy> Clone for StMysqlndConnectionStateMethods<FuncMysqlndConnectionStateGet, FuncMysqlndConnectionStateSet> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_infile (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndInfile<FuncMysqlndLocalInfileInit, FuncMysqlndLocalInfileRead, FuncMysqlndLocalInfileError, FuncMysqlndLocalInfileEnd> {
    pub local_infile_init: FuncMysqlndLocalInfileInit,
    pub local_infile_read: FuncMysqlndLocalInfileRead,
    pub local_infile_error: FuncMysqlndLocalInfileError,
    pub local_infile_end: FuncMysqlndLocalInfileEnd,
}
impl<FuncMysqlndLocalInfileInit: Copy, FuncMysqlndLocalInfileRead: Copy, FuncMysqlndLocalInfileError: Copy, FuncMysqlndLocalInfileEnd: Copy> Copy for StMysqlndInfile<FuncMysqlndLocalInfileInit, FuncMysqlndLocalInfileRead, FuncMysqlndLocalInfileError, FuncMysqlndLocalInfileEnd> {}
impl<FuncMysqlndLocalInfileInit: Copy, FuncMysqlndLocalInfileRead: Copy, FuncMysqlndLocalInfileError: Copy, FuncMysqlndLocalInfileEnd: Copy> Clone for StMysqlndInfile<FuncMysqlndLocalInfileInit, FuncMysqlndLocalInfileRead, FuncMysqlndLocalInfileError, FuncMysqlndLocalInfileEnd> {
    fn clone(&self) -> Self {
        *self
    }
}
/// _mbfl_convert_filter (shared layout, round 80).
#[repr(C)]
pub struct MbflConvertFilter<FilterFlush, OutputFunction, FlushFunction, MbflEncoding> {
    pub filter_dtor: OptRustFn1<*mut Self, ()>,
    pub filter_copy:
        OptRustFn2<*mut Self, *mut Self, ()>,
    pub filter_function: OptRustFn2<core::ffi::c_int, *mut Self, core::ffi::c_int>,
    pub filter_flush: FilterFlush,
    pub output_function: OutputFunction,
    pub flush_function: FlushFunction,
    pub data: *mut core::ffi::c_void,
    pub status: core::ffi::c_int,
    pub cache: core::ffi::c_int,
    pub from: *const MbflEncoding,
    pub to: *const MbflEncoding,
    pub illegal_mode: core::ffi::c_int,
    pub illegal_substchar: u32,
    pub num_illegalchar: usize,
    pub opaque: *mut core::ffi::c_void,
}
impl<FilterFlush: Copy, OutputFunction: Copy, FlushFunction: Copy, MbflEncoding> Copy for MbflConvertFilter<FilterFlush, OutputFunction, FlushFunction, MbflEncoding> {}
impl<FilterFlush: Copy, OutputFunction: Copy, FlushFunction: Copy, MbflEncoding> Clone for MbflConvertFilter<FilterFlush, OutputFunction, FlushFunction, MbflEncoding> {
    fn clone(&self) -> Self {
        *self
    }
}

/// mbfl_encoding (shared layout, round 80).
#[repr(C)]
pub struct MbflEncoding<MbflNoEncoding, MbflConvertVtbl, MbToWcharFn, MbFromWcharFn, MbCheckFn, MbCutFn> {
    pub no_encoding: MbflNoEncoding,
    pub name: *const core::ffi::c_char,
    pub mime_name: *const core::ffi::c_char,
    pub aliases: *mut *const core::ffi::c_char,
    pub mblen_table: *const core::ffi::c_uchar,
    pub flag: core::ffi::c_uint,
    pub input_filter: *const MbflConvertVtbl,
    pub output_filter: *const MbflConvertVtbl,
    pub to_wchar: MbToWcharFn,
    pub from_wchar: MbFromWcharFn,
    pub check: MbCheckFn,
    pub cut: MbCutFn,
}
impl<MbflNoEncoding: Copy, MbflConvertVtbl, MbToWcharFn: Copy, MbFromWcharFn: Copy, MbCheckFn: Copy, MbCutFn: Copy> Copy for MbflEncoding<MbflNoEncoding, MbflConvertVtbl, MbToWcharFn, MbFromWcharFn, MbCheckFn, MbCutFn> {}
impl<MbflNoEncoding: Copy, MbflConvertVtbl, MbToWcharFn: Copy, MbFromWcharFn: Copy, MbCheckFn: Copy, MbCutFn: Copy> Clone for MbflEncoding<MbflNoEncoding, MbflConvertVtbl, MbToWcharFn, MbFromWcharFn, MbCheckFn, MbCutFn> {
    fn clone(&self) -> Self {
        *self
    }
}

/// mb_convert_buf (shared layout, round 80).
#[repr(C)]
pub struct MbConvertBuf<Str> {
    pub out: *mut core::ffi::c_uchar,
    pub limit: *mut core::ffi::c_uchar,
    pub state: u32,
    pub errors: u32,
    pub replacement_char: u32,
    pub error_mode: core::ffi::c_uint,
    pub str_0: *mut Str,
}
impl<Str> Copy for MbConvertBuf<Str> {}
impl<Str> Clone for MbConvertBuf<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// mbfl_convert_vtbl (shared layout, round 80).
#[repr(C)]
pub struct MbflConvertVtbl<MbflNoEncoding, MbflConvertFilter> {
    pub from: MbflNoEncoding,
    pub to: MbflNoEncoding,
    pub filter_ctor: OptRustFn1<*mut MbflConvertFilter, ()>,
    pub filter_dtor: OptRustFn1<*mut MbflConvertFilter, ()>,
    pub filter_function: OptRustFn2<core::ffi::c_int, *mut MbflConvertFilter, core::ffi::c_int>,
    pub filter_flush: OptRustFn1<*mut MbflConvertFilter, core::ffi::c_int>,
    pub filter_copy:
        OptRustFn2<*mut MbflConvertFilter, *mut MbflConvertFilter, ()>,
}
impl<MbflNoEncoding: Copy, MbflConvertFilter> Copy for MbflConvertVtbl<MbflNoEncoding, MbflConvertFilter> {}
impl<MbflNoEncoding: Copy, MbflConvertFilter> Clone for MbflConvertVtbl<MbflNoEncoding, MbflConvertFilter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sapi_module_struct (shared layout, round 80).
#[repr(C)]
pub struct SapiModuleStruct<Zv, Hash, ZendStat, SapiHeaderStruct, SapiHeaderOpEnum, SapiHeadersStruct, ZendResult, Uid, Gid, ZendFunctionEntry> {
    pub name: *mut core::ffi::c_char,
    pub pretty_name: *mut core::ffi::c_char,
    pub startup: OptRustFn1<*mut Self, core::ffi::c_int>,
    pub shutdown: OptRustFn1<*mut Self, core::ffi::c_int>,
    pub activate: OptRustFn0<core::ffi::c_int>,
    pub deactivate: OptRustFn0<core::ffi::c_int>,
    pub ub_write: OptRustFn2<*const core::ffi::c_char, usize, usize>,
    pub flush: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub get_stat: OptRustFn0<*mut ZendStat>,
    pub getenv: OptRustFn2<*const core::ffi::c_char, usize, *mut core::ffi::c_char>,
    pub sapi_error: Option<
        unsafe extern "C" fn(core::ffi::c_int, *const core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: OptRustFn3<*mut SapiHeaderStruct, SapiHeaderOpEnum, *mut SapiHeadersStruct, core::ffi::c_int>,
    pub send_headers: OptRustFn1<*mut SapiHeadersStruct, core::ffi::c_int>,
    pub send_header: OptRustFn2<*mut SapiHeaderStruct, *mut core::ffi::c_void, ()>,
    pub read_post: OptRustFn2<*mut core::ffi::c_char, usize, usize>,
    pub read_cookies: OptRustFn0<*mut core::ffi::c_char>,
    pub register_server_variables: OptRustFn1<*mut Zv, ()>,
    pub log_message: OptRustFn2<*const core::ffi::c_char, core::ffi::c_int, ()>,
    pub get_request_time: OptRustFn1<*mut core::ffi::c_double, ZendResult>,
    pub terminate_process: OptRustFn0<()>,
    pub php_ini_path_override: *mut core::ffi::c_char,
    pub default_post_reader: OptRustFn0<()>,
    pub treat_data: OptRustFn3<core::ffi::c_int, *mut core::ffi::c_char, *mut Zv, ()>,
    pub executable_location: *mut core::ffi::c_char,
    pub php_ini_ignore: core::ffi::c_int,
    pub php_ini_ignore_cwd: core::ffi::c_int,
    pub get_fd: OptRustFn1<*mut core::ffi::c_int, core::ffi::c_int>,
    pub force_http_10: OptRustFn0<core::ffi::c_int>,
    pub get_target_uid: OptRustFn1<*mut Uid, core::ffi::c_int>,
    pub get_target_gid: OptRustFn1<*mut Gid, core::ffi::c_int>,
    pub input_filter: OptRustFn5<core::ffi::c_int, *const core::ffi::c_char, *mut *mut core::ffi::c_char, usize, *mut usize, core::ffi::c_uint>,
    pub ini_defaults: OptRustFn1<*mut Hash, ()>,
    pub phpinfo_as_text: core::ffi::c_int,
    pub ini_entries: *const core::ffi::c_char,
    pub additional_functions: *const ZendFunctionEntry,
    pub input_filter_init: OptRustFn0<core::ffi::c_uint>,
    pub pre_request_init: OptRustFn0<core::ffi::c_int>,
}
impl<Zv: Copy, Hash, ZendStat, SapiHeaderStruct, SapiHeaderOpEnum, SapiHeadersStruct, ZendResult, Uid, Gid, ZendFunctionEntry> Copy for SapiModuleStruct<Zv, Hash, ZendStat, SapiHeaderStruct, SapiHeaderOpEnum, SapiHeadersStruct, ZendResult, Uid, Gid, ZendFunctionEntry> {}
impl<Zv: Copy, Hash, ZendStat, SapiHeaderStruct, SapiHeaderOpEnum, SapiHeadersStruct, ZendResult, Uid, Gid, ZendFunctionEntry> Clone for SapiModuleStruct<Zv, Hash, ZendStat, SapiHeaderStruct, SapiHeaderOpEnum, SapiHeadersStruct, ZendResult, Uid, Gid, ZendFunctionEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_fiber_context (shared layout, round 80).
#[repr(C)]
pub struct ZendFiberContextFull<ExecuteData, ZendFiberCoroutine, ZendFiberClean, ZendFiberStack, ZendFiberStatus> {
    pub handle: *mut core::ffi::c_void,
    pub kind: *mut core::ffi::c_void,
    pub function: ZendFiberCoroutine,
    pub cleanup: ZendFiberClean,
    pub stack: *mut ZendFiberStack,
    pub status: ZendFiberStatus,
    pub top_observed_frame: *mut ExecuteData,
    pub reserved: [*mut core::ffi::c_void; 6],
}
impl<ExecuteData, ZendFiberCoroutine: Copy, ZendFiberClean: Copy, ZendFiberStack, ZendFiberStatus: Copy> Copy for ZendFiberContextFull<ExecuteData, ZendFiberCoroutine, ZendFiberClean, ZendFiberStack, ZendFiberStatus> {}
impl<ExecuteData, ZendFiberCoroutine: Copy, ZendFiberClean: Copy, ZendFiberStack, ZendFiberStatus: Copy> Clone for ZendFiberContextFull<ExecuteData, ZendFiberCoroutine, ZendFiberClean, ZendFiberStack, ZendFiberStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_fiber_transfer (shared layout, round 80).
#[repr(C)]
pub struct ZendFiberTransfer<Zv, ZendFiberContextFull> {
    pub context: *mut ZendFiberContextFull,
    pub value: Zv,
    pub flags: u8,
}
impl<Zv: Copy, ZendFiberContextFull> Copy for ZendFiberTransfer<Zv, ZendFiberContextFull> {}
impl<Zv: Copy, ZendFiberContextFull> Clone for ZendFiberTransfer<Zv, ZendFiberContextFull> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_script (shared layout, round 80).
#[repr(C)]
pub struct ZendScript<Str, Hash, OpArray> {
    pub filename: *mut Str,
    pub main_op_array: OpArray,
    pub function_table: Hash,
    pub class_table: Hash,
}
impl<Str, Hash: Copy, OpArray: Copy> Copy for ZendScript<Str, Hash, OpArray> {}
impl<Str, Hash: Copy, OpArray: Copy> Clone for ZendScript<Str, Hash, OpArray> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_fiber (shared layout, round 80).
#[repr(C)]
pub struct ZendFiberFull<Zv, ExecuteData, ZendObject, ZendFiberContextFull, ZendFcallInfo, ZendFcallInfoCache, ZendVmStack> {
    pub std: ZendObject,
    pub flags: u8,
    pub context: ZendFiberContextFull,
    pub caller: *mut ZendFiberContextFull,
    pub previous: *mut ZendFiberContextFull,
    pub fci: ZendFcallInfo,
    pub fci_cache: ZendFcallInfoCache,
    pub execute_data: *mut ExecuteData,
    pub stack_bottom: *mut ExecuteData,
    pub vm_stack: ZendVmStack,
    pub result: Zv,
}
impl<Zv: Copy, ExecuteData, ZendObject: Copy, ZendFiberContextFull: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy, ZendVmStack: Copy> Copy for ZendFiberFull<Zv, ExecuteData, ZendObject, ZendFiberContextFull, ZendFcallInfo, ZendFcallInfoCache, ZendVmStack> {}
impl<Zv: Copy, ExecuteData, ZendObject: Copy, ZendFiberContextFull: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy, ZendVmStack: Copy> Clone for ZendFiberFull<Zv, ExecuteData, ZendObject, ZendFiberContextFull, ZendFcallInfo, ZendFcallInfoCache, ZendVmStack> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_file_globals (shared layout, round 80).
#[repr(C)]
pub struct PhpFileGlobals<Hash, PhpStreamContext, Hostent> {
    pub pclose_ret: core::ffi::c_int,
    pub def_chunk_size: usize,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: i64,
    pub user_agent: *mut core::ffi::c_char,
    pub from_address: *mut core::ffi::c_char,
    pub user_stream_current_filename: *const core::ffi::c_char,
    pub default_context: *mut PhpStreamContext,
    pub stream_wrappers: *mut Hash,
    pub stream_filters: *mut Hash,
    pub wrapper_errors: *mut Hash,
    pub pclose_wait: core::ffi::c_int,
    pub tmp_host_info: Hostent,
    pub tmp_host_buf: *mut core::ffi::c_char,
    pub tmp_host_buf_len: usize,
}
impl<Hash, PhpStreamContext, Hostent: Copy> Copy for PhpFileGlobals<Hash, PhpStreamContext, Hostent> {}
impl<Hash, PhpStreamContext, Hostent: Copy> Clone for PhpFileGlobals<Hash, PhpStreamContext, Hostent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_scanner_t (shared layout, round 80).
#[repr(C)]
pub struct PdoScanner {
    pub ptr: *const core::ffi::c_char,
    pub cur: *const core::ffi::c_char,
    pub tok: *const core::ffi::c_char,
    pub end: *const core::ffi::c_char,
}
impl Copy for PdoScanner {}
impl Clone for PdoScanner {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_libxml_node_ptr (shared layout, round 80).
#[repr(C)]
pub struct PhpLibxmlNodePtr<Xmlnodeptr> {
    pub node: Xmlnodeptr,
    pub refcount: core::ffi::c_uint,
    pub _private: *mut core::ffi::c_void,
}
impl<Xmlnodeptr: Copy> Copy for PhpLibxmlNodePtr<Xmlnodeptr> {}
impl<Xmlnodeptr: Copy> Clone for PhpLibxmlNodePtr<Xmlnodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// bc_struct (shared layout, round 80).
#[repr(C)]
pub struct BcStruct<Sign> {
    pub n_len: usize,
    pub n_scale: usize,
    pub n_value: *mut core::ffi::c_char,
    pub n_refs: core::ffi::c_uint,
    pub n_sign: Sign,
}
impl<Sign: Copy> Copy for BcStruct<Sign> {}
impl<Sign: Copy> Clone for BcStruct<Sign> {
    fn clone(&self) -> Self {
        *self
    }
}
/// sigaction (shared layout, round 80).
#[repr(C)]
pub struct Sigaction<Un, Sigset> {
    pub __sigaction_handler: Un,
    pub sa_mask: Sigset,
    pub sa_flags: core::ffi::c_int,
    pub sa_restorer: OptRustFn0<()>,
}
impl<Un: Copy, Sigset: Copy> Copy for Sigaction<Un, Sigset> {}
impl<Un: Copy, Sigset: Copy> Clone for Sigaction<Un, Sigset> {
    fn clone(&self) -> Self {
        *self
    }
}

/// tm (shared layout, round 80).
#[repr(C)]
pub struct Tm {
    pub tm_sec: core::ffi::c_int,
    pub tm_min: core::ffi::c_int,
    pub tm_hour: core::ffi::c_int,
    pub tm_mday: core::ffi::c_int,
    pub tm_mon: core::ffi::c_int,
    pub tm_year: core::ffi::c_int,
    pub tm_wday: core::ffi::c_int,
    pub tm_yday: core::ffi::c_int,
    pub tm_isdst: core::ffi::c_int,
    pub tm_gmtoff: core::ffi::c_long,
    pub tm_zone: *const core::ffi::c_char,
}
impl Copy for Tm {}
impl Clone for Tm {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_dbh_t (shared layout, round 80).
#[repr(C)]
pub struct PdoDbh<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {
    pub methods: *const PdoDbhMethods,
    pub driver_data: *mut core::ffi::c_void,
    pub username: *mut core::ffi::c_char,
    pub password: *mut core::ffi::c_char,
    pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: u8,
    pub error_mode: u8,
    pub oracle_nulls: u8,
    pub native_case: u8,
    pub desired_case: u8,
    pub max_escaped_char_length: u8,
    pub data_source: *const core::ffi::c_char,
    pub data_source_len: usize,
    pub error_code: PdoErrorType,
    pub default_fetch_type: u16,
    pub persistent_id: *const core::ffi::c_char,
    pub persistent_id_len: usize,
    pub refcount: u32,
    pub cls_methods: [*mut Hash; 2],
    pub driver: *mut PdoDriver,
    pub def_stmt_ce: *mut ZendClassEntry,
    pub def_stmt_ctor_args: Zv,
    pub query_stmt: *mut PdoStmt,
    pub query_stmt_obj: *mut ZendObject,
}
impl<Zv: Copy, Hash, PdoDbhMethods, PdoErrorType: Copy, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> Copy for PdoDbh<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {}
impl<Zv: Copy, Hash, PdoDbhMethods, PdoErrorType: Copy, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> Clone for PdoDbh<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_stmt_t (shared layout, round 80).
#[repr(C)]
pub struct PdoStmt<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {
    pub methods: *const PdoStmtMethods,
    pub driver_data: *mut core::ffi::c_void,
    pub error_code: PdoErrorType,
    pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut Hash,
    pub bound_param_map: *mut Hash,
    pub bound_columns: *mut Hash,
    pub columns: *mut PdoColumnData,
    pub column_count: i32,
    pub default_fetch_type: PdoFetchType,
    pub fetch: Un,
    pub lazy_object_ref: *mut ZendObject,
    pub dbh: *mut PdoDbh,
    pub database_object_handle: *mut ZendObject,
    pub row_count: i64,
    pub query_string: *mut Str,
    pub active_query_string: *mut Str,
    pub named_rewrite_template: *const core::ffi::c_char,
    pub std: ZendObject,
}
impl<Un: Copy, Str, Hash, PdoStmtMethods, PdoErrorType: Copy, PdoColumnData, PdoFetchType: Copy, ZendObject: Copy, PdoDbh> Copy for PdoStmt<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {}
impl<Un: Copy, Str, Hash, PdoStmtMethods, PdoErrorType: Copy, PdoColumnData, PdoFetchType: Copy, ZendObject: Copy, PdoDbh> Clone for PdoStmt<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_column_data (shared layout, round 80).
#[repr(C)]
pub struct PdoColumnData<Str> {
    pub name: *mut Str,
    pub maxlen: usize,
    pub precision: u64,
}
impl<Str> Copy for PdoColumnData<Str> {}
impl<Str> Clone for PdoColumnData<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_stmt_methods (shared layout, round 80).
#[repr(C)]
pub struct PdoStmtMethods<PdoStmtDtorFunc, PdoStmtExecuteFunc, PdoStmtFetchFunc, PdoStmtDescribeColFunc, PdoStmtGetColDataFunc, PdoStmtParamHookFunc, PdoStmtSetAttrFunc, PdoStmtGetAttrFunc, PdoStmtGetColumnMetaFunc, PdoStmtNextRowsetFunc, PdoStmtCursorCloserFunc> {
    pub dtor: PdoStmtDtorFunc,
    pub executer: PdoStmtExecuteFunc,
    pub fetcher: PdoStmtFetchFunc,
    pub describer: PdoStmtDescribeColFunc,
    pub get_col: PdoStmtGetColDataFunc,
    pub param_hook: PdoStmtParamHookFunc,
    pub set_attribute: PdoStmtSetAttrFunc,
    pub get_attribute: PdoStmtGetAttrFunc,
    pub get_column_meta: PdoStmtGetColumnMetaFunc,
    pub next_rowset: PdoStmtNextRowsetFunc,
    pub cursor_closer: PdoStmtCursorCloserFunc,
}
impl<PdoStmtDtorFunc: Copy, PdoStmtExecuteFunc: Copy, PdoStmtFetchFunc: Copy, PdoStmtDescribeColFunc: Copy, PdoStmtGetColDataFunc: Copy, PdoStmtParamHookFunc: Copy, PdoStmtSetAttrFunc: Copy, PdoStmtGetAttrFunc: Copy, PdoStmtGetColumnMetaFunc: Copy, PdoStmtNextRowsetFunc: Copy, PdoStmtCursorCloserFunc: Copy> Copy for PdoStmtMethods<PdoStmtDtorFunc, PdoStmtExecuteFunc, PdoStmtFetchFunc, PdoStmtDescribeColFunc, PdoStmtGetColDataFunc, PdoStmtParamHookFunc, PdoStmtSetAttrFunc, PdoStmtGetAttrFunc, PdoStmtGetColumnMetaFunc, PdoStmtNextRowsetFunc, PdoStmtCursorCloserFunc> {}
impl<PdoStmtDtorFunc: Copy, PdoStmtExecuteFunc: Copy, PdoStmtFetchFunc: Copy, PdoStmtDescribeColFunc: Copy, PdoStmtGetColDataFunc: Copy, PdoStmtParamHookFunc: Copy, PdoStmtSetAttrFunc: Copy, PdoStmtGetAttrFunc: Copy, PdoStmtGetColumnMetaFunc: Copy, PdoStmtNextRowsetFunc: Copy, PdoStmtCursorCloserFunc: Copy> Clone for PdoStmtMethods<PdoStmtDtorFunc, PdoStmtExecuteFunc, PdoStmtFetchFunc, PdoStmtDescribeColFunc, PdoStmtGetColDataFunc, PdoStmtParamHookFunc, PdoStmtSetAttrFunc, PdoStmtGetAttrFunc, PdoStmtGetColumnMetaFunc, PdoStmtNextRowsetFunc, PdoStmtCursorCloserFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_bound_param_data (shared layout, round 80).
#[repr(C)]
pub struct PdoBoundParamData<Str, Zv, PdoStmt, PdoParamType> {
    pub parameter: Zv,
    pub driver_params: Zv,
    pub paramno: i64,
    pub name: *mut Str,
    pub max_value_len: i64,
    pub driver_data: *mut core::ffi::c_void,
    pub stmt: *mut PdoStmt,
    pub param_type: PdoParamType,
    pub is_param: core::ffi::c_int,
}
impl<Str, Zv: Copy, PdoStmt, PdoParamType: Copy> Copy for PdoBoundParamData<Str, Zv, PdoStmt, PdoParamType> {}
impl<Str, Zv: Copy, PdoStmt, PdoParamType: Copy> Clone for PdoBoundParamData<Str, Zv, PdoStmt, PdoParamType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_driver_t (shared layout, round 80).
#[repr(C)]
pub struct PdoDriver<Zv, PdoDbh> {
    pub driver_name: *const core::ffi::c_char,
    pub driver_name_len: usize,
    pub api_version: u64,
    pub db_handle_factory: OptRustFn2<*mut PdoDbh, *mut Zv, core::ffi::c_int>,
}
impl<Zv: Copy, PdoDbh> Copy for PdoDriver<Zv, PdoDbh> {}
impl<Zv: Copy, PdoDbh> Clone for PdoDriver<Zv, PdoDbh> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_dbh_methods (shared layout, round 80).
#[repr(C)]
pub struct PdoDbhMethods<PdoDbhCloseFunc, PdoDbhPrepareFunc, PdoDbhDoFunc, PdoDbhQuoteFunc, PdoDbhTxnFunc, PdoDbhSetAttrFunc, PdoDbhLastIdFunc, PdoDbhFetchErrorFunc, PdoDbhGetAttrFunc, PdoDbhCheckLivenessFunc, PdoDbhGetDriverMethodsFunc, PdoDbhRequestShutdown, PdoDbhGetGcFunc, PdoDbhSqlScanner> {
    pub closer: PdoDbhCloseFunc,
    pub preparer: PdoDbhPrepareFunc,
    pub doer: PdoDbhDoFunc,
    pub quoter: PdoDbhQuoteFunc,
    pub begin: PdoDbhTxnFunc,
    pub commit: PdoDbhTxnFunc,
    pub rollback: PdoDbhTxnFunc,
    pub set_attribute: PdoDbhSetAttrFunc,
    pub last_id: PdoDbhLastIdFunc,
    pub fetch_err: PdoDbhFetchErrorFunc,
    pub get_attribute: PdoDbhGetAttrFunc,
    pub check_liveness: PdoDbhCheckLivenessFunc,
    pub get_driver_methods: PdoDbhGetDriverMethodsFunc,
    pub persistent_shutdown: PdoDbhRequestShutdown,
    pub in_transaction: PdoDbhTxnFunc,
    pub get_gc: PdoDbhGetGcFunc,
    pub scanner: PdoDbhSqlScanner,
}
impl<PdoDbhCloseFunc: Copy, PdoDbhPrepareFunc: Copy, PdoDbhDoFunc: Copy, PdoDbhQuoteFunc: Copy, PdoDbhTxnFunc: Copy, PdoDbhSetAttrFunc: Copy, PdoDbhLastIdFunc: Copy, PdoDbhFetchErrorFunc: Copy, PdoDbhGetAttrFunc: Copy, PdoDbhCheckLivenessFunc: Copy, PdoDbhGetDriverMethodsFunc: Copy, PdoDbhRequestShutdown: Copy, PdoDbhGetGcFunc: Copy, PdoDbhSqlScanner: Copy> Copy for PdoDbhMethods<PdoDbhCloseFunc, PdoDbhPrepareFunc, PdoDbhDoFunc, PdoDbhQuoteFunc, PdoDbhTxnFunc, PdoDbhSetAttrFunc, PdoDbhLastIdFunc, PdoDbhFetchErrorFunc, PdoDbhGetAttrFunc, PdoDbhCheckLivenessFunc, PdoDbhGetDriverMethodsFunc, PdoDbhRequestShutdown, PdoDbhGetGcFunc, PdoDbhSqlScanner> {}
impl<PdoDbhCloseFunc: Copy, PdoDbhPrepareFunc: Copy, PdoDbhDoFunc: Copy, PdoDbhQuoteFunc: Copy, PdoDbhTxnFunc: Copy, PdoDbhSetAttrFunc: Copy, PdoDbhLastIdFunc: Copy, PdoDbhFetchErrorFunc: Copy, PdoDbhGetAttrFunc: Copy, PdoDbhCheckLivenessFunc: Copy, PdoDbhGetDriverMethodsFunc: Copy, PdoDbhRequestShutdown: Copy, PdoDbhGetGcFunc: Copy, PdoDbhSqlScanner: Copy> Clone for PdoDbhMethods<PdoDbhCloseFunc, PdoDbhPrepareFunc, PdoDbhDoFunc, PdoDbhQuoteFunc, PdoDbhTxnFunc, PdoDbhSetAttrFunc, PdoDbhLastIdFunc, PdoDbhFetchErrorFunc, PdoDbhGetAttrFunc, PdoDbhCheckLivenessFunc, PdoDbhGetDriverMethodsFunc, PdoDbhRequestShutdown, PdoDbhGetGcFunc, PdoDbhSqlScanner> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_libxml_node_object (shared layout, round 80).
#[repr(C)]
pub struct PhpLibxmlNodeObject<PhpLibxmlNodePtr, PhpLibxmlRefObj, ZendObject> {
    pub node: *mut PhpLibxmlNodePtr,
    pub document: *mut PhpLibxmlRefObj,
    pub std: ZendObject,
}
impl<PhpLibxmlNodePtr, PhpLibxmlRefObj, ZendObject: Copy> Copy for PhpLibxmlNodeObject<PhpLibxmlNodePtr, PhpLibxmlRefObj, ZendObject> {}
impl<PhpLibxmlNodePtr, PhpLibxmlRefObj, ZendObject: Copy> Clone for PhpLibxmlNodeObject<PhpLibxmlNodePtr, PhpLibxmlRefObj, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriMemoryManagerStruct (shared layout, round 80).
#[repr(C)]
pub struct Urimemorymanagerstruct<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {
    pub malloc: Urifuncmalloc,
    pub calloc: Urifunccalloc,
    pub realloc: Urifuncrealloc,
    pub reallocarray: Urifuncreallocarray,
    pub free: Urifuncfree,
    pub userData: *mut core::ffi::c_void,
}
impl<Urifuncmalloc: Copy, Urifunccalloc: Copy, Urifuncrealloc: Copy, Urifuncreallocarray: Copy, Urifuncfree: Copy> Copy for Urimemorymanagerstruct<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {}
impl<Urifuncmalloc: Copy, Urifunccalloc: Copy, Urifuncrealloc: Copy, Urifuncreallocarray: Copy, Urifuncfree: Copy> Clone for Urimemorymanagerstruct<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriUriStructA (shared layout, round 80).
#[repr(C)]
pub struct Uriuristructa<Uritextrangea, Urihostdataa, Uripathsegmenta, Uribool> {
    pub scheme: Uritextrangea,
    pub userInfo: Uritextrangea,
    pub hostText: Uritextrangea,
    pub hostData: Urihostdataa,
    pub portText: Uritextrangea,
    pub pathHead: *mut Uripathsegmenta,
    pub pathTail: *mut Uripathsegmenta,
    pub query: Uritextrangea,
    pub fragment: Uritextrangea,
    pub absolutePath: Uribool,
    pub owner: Uribool,
    pub reserved: *mut core::ffi::c_void,
}
impl<Uritextrangea: Copy, Urihostdataa: Copy, Uripathsegmenta, Uribool: Copy> Copy for Uriuristructa<Uritextrangea, Urihostdataa, Uripathsegmenta, Uribool> {}
impl<Uritextrangea: Copy, Urihostdataa: Copy, Uripathsegmenta, Uribool: Copy> Clone for Uriuristructa<Uritextrangea, Urihostdataa, Uripathsegmenta, Uribool> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriTextRangeStructA (shared layout, round 80).
#[repr(C)]
pub struct Uritextrangestructa {
    pub first: *const core::ffi::c_char,
    pub afterLast: *const core::ffi::c_char,
}
impl Copy for Uritextrangestructa {}
impl Clone for Uritextrangestructa {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriPathSegmentStructA (shared layout, round 80).
#[repr(C)]
pub struct Uripathsegmentstructa<Uritextrangea> {
    pub text: Uritextrangea,
    pub next: *mut Self,
    pub reserved: *mut core::ffi::c_void,
}
impl<Uritextrangea: Copy> Copy for Uripathsegmentstructa<Uritextrangea> {}
impl<Uritextrangea: Copy> Clone for Uripathsegmentstructa<Uritextrangea> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriHostDataStructA (shared layout, round 80).
#[repr(C)]
pub struct Urihostdatastructa<Uriip4, Uriip6, Uritextrangea> {
    pub ip4: *mut Uriip4,
    pub ip6: *mut Uriip6,
    pub ipFuture: Uritextrangea,
}
impl<Uriip4, Uriip6, Uritextrangea: Copy> Copy for Urihostdatastructa<Uriip4, Uriip6, Uritextrangea> {}
impl<Uriip4, Uriip6, Uritextrangea: Copy> Clone for Urihostdatastructa<Uriip4, Uriip6, Uritextrangea> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriIp6Struct (shared layout, round 80).
#[repr(C)]
pub struct Uriip6struct {
    pub data: [core::ffi::c_uchar; 16],
}
impl Copy for Uriip6struct {}
impl Clone for Uriip6struct {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriIp4Struct (shared layout, round 80).
#[repr(C)]
pub struct Uriip4struct {
    pub data: [core::ffi::c_uchar; 4],
}
impl Copy for Uriip4struct {}
impl Clone for Uriip4struct {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr (shared layout, round 80).
#[repr(C)]
pub struct Sockaddr<SaFamily> {
    pub sa_family: SaFamily,
    pub sa_data: [core::ffi::c_char; 14],
}
impl<SaFamily: Copy> Copy for Sockaddr<SaFamily> {}
impl<SaFamily: Copy> Clone for Sockaddr<SaFamily> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriTextRangeStructW (shared layout, round 80).
#[repr(C)]
pub struct Uritextrangestructw<Wchar> {
    pub first: *const Wchar,
    pub afterLast: *const Wchar,
}
impl<Wchar> Copy for Uritextrangestructw<Wchar> {}
impl<Wchar> Clone for Uritextrangestructw<Wchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriPathSegmentStructW (shared layout, round 80).
#[repr(C)]
pub struct Uripathsegmentstructw<Uritextrangew> {
    pub text: Uritextrangew,
    pub next: *mut Self,
    pub reserved: *mut core::ffi::c_void,
}
impl<Uritextrangew: Copy> Copy for Uripathsegmentstructw<Uritextrangew> {}
impl<Uritextrangew: Copy> Clone for Uripathsegmentstructw<Uritextrangew> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriHostDataStructW (shared layout, round 80).
#[repr(C)]
pub struct Urihostdatastructw<Uriip4, Uriip6, Uritextrangew> {
    pub ip4: *mut Uriip4,
    pub ip6: *mut Uriip6,
    pub ipFuture: Uritextrangew,
}
impl<Uriip4, Uriip6, Uritextrangew: Copy> Copy for Urihostdatastructw<Uriip4, Uriip6, Uritextrangew> {}
impl<Uriip4, Uriip6, Uritextrangew: Copy> Clone for Urihostdatastructw<Uriip4, Uriip6, Uritextrangew> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriUriStructW (shared layout, round 80).
#[repr(C)]
pub struct Uriuristructw<Uritextrangew, Urihostdataw, Uripathsegmentw, Uribool> {
    pub scheme: Uritextrangew,
    pub userInfo: Uritextrangew,
    pub hostText: Uritextrangew,
    pub hostData: Urihostdataw,
    pub portText: Uritextrangew,
    pub pathHead: *mut Uripathsegmentw,
    pub pathTail: *mut Uripathsegmentw,
    pub query: Uritextrangew,
    pub fragment: Uritextrangew,
    pub absolutePath: Uribool,
    pub owner: Uribool,
    pub reserved: *mut core::ffi::c_void,
}
impl<Uritextrangew: Copy, Urihostdataw: Copy, Uripathsegmentw, Uribool: Copy> Copy for Uriuristructw<Uritextrangew, Urihostdataw, Uripathsegmentw, Uribool> {}
impl<Uritextrangew: Copy, Urihostdataw: Copy, Uripathsegmentw, Uribool: Copy> Clone for Uriuristructw<Uritextrangew, Urihostdataw, Uripathsegmentw, Uribool> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_hashcontext_object (shared layout, round 80).
#[repr(C)]
pub struct PhpHashcontextObject<PhpHashOps, ZendObject> {
    pub ops: *const PhpHashOps,
    pub context: *mut core::ffi::c_void,
    pub options: i64,
    pub key: *mut core::ffi::c_uchar,
    pub std: ZendObject,
}
impl<PhpHashOps, ZendObject: Copy> Copy for PhpHashcontextObject<PhpHashOps, ZendObject> {}
impl<PhpHashOps, ZendObject: Copy> Clone for PhpHashcontextObject<PhpHashOps, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_hash_ops (shared layout, round 80).
#[repr(C)]
pub struct PhpHashOps<PhpHashInitFunc, PhpHashUpdateFunc, PhpHashFinalFunc, PhpHashCopyFunc, PhpHashSerializeFunc, PhpHashUnserializeFunc> {
    pub algo: *const core::ffi::c_char,
    pub hash_init: PhpHashInitFunc,
    pub hash_update: PhpHashUpdateFunc,
    pub hash_final: PhpHashFinalFunc,
    pub hash_copy: PhpHashCopyFunc,
    pub hash_serialize: PhpHashSerializeFunc,
    pub hash_unserialize: PhpHashUnserializeFunc,
    pub serialize_spec: *const core::ffi::c_char,
    pub digest_size: usize,
    pub block_size: usize,
    pub context_size: usize,
    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: usize,
}
impl<PhpHashInitFunc: Copy, PhpHashUpdateFunc: Copy, PhpHashFinalFunc: Copy, PhpHashCopyFunc: Copy, PhpHashSerializeFunc: Copy, PhpHashUnserializeFunc: Copy> Copy for PhpHashOps<PhpHashInitFunc, PhpHashUpdateFunc, PhpHashFinalFunc, PhpHashCopyFunc, PhpHashSerializeFunc, PhpHashUnserializeFunc> {}
impl<PhpHashInitFunc: Copy, PhpHashUpdateFunc: Copy, PhpHashFinalFunc: Copy, PhpHashCopyFunc: Copy, PhpHashSerializeFunc: Copy, PhpHashUnserializeFunc: Copy> Clone for PhpHashOps<PhpHashInitFunc, PhpHashUpdateFunc, PhpHashFinalFunc, PhpHashCopyFunc, PhpHashSerializeFunc, PhpHashUnserializeFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_basic_globals (shared layout, round 80).
#[repr(C)]
pub struct PhpBasicGlobals<Un1, Un2, Str, Zv, Hash, ZendFcallInfo, ZendFcallInfoCache, ZendLlist, Time, PhpStreamStatbuf, UrlAdaptStateEx> {
    pub user_shutdown_function_names: *mut Hash,
    pub putenv_ht: Hash,
    pub strtok_string: *mut Str,
    pub ctype_string: *mut Str,
    pub locale_changed: bool,
    pub strtok_last: *mut core::ffi::c_char,
    pub strtok_table: [core::ffi::c_char; 256],
    pub strtok_len: usize,
    pub user_compare_fci: ZendFcallInfo,
    pub user_compare_fci_cache: ZendFcallInfoCache,
    pub user_tick_functions: *mut ZendLlist,
    pub active_ini_file_section: Zv,
    pub last_http_headers: Zv,
    pub page_uid: i64,
    pub page_gid: i64,
    pub page_inode: i64,
    pub page_mtime: Time,
    pub CurrentStatFile: *mut Str,
    pub CurrentLStatFile: *mut Str,
    pub ssb: PhpStreamStatbuf,
    pub lssb: PhpStreamStatbuf,
    pub syslog_device: *mut core::ffi::c_char,
    pub serialize_lock: core::ffi::c_uint,
    pub serialize: Un1,
    pub unserialize: Un2,
    pub url_adapt_session_ex: UrlAdaptStateEx,
    pub url_adapt_session_hosts_ht: Hash,
    pub url_adapt_output_ex: UrlAdaptStateEx,
    pub url_adapt_output_hosts_ht: Hash,
    pub user_filter_map: *mut Hash,
    pub umask: core::ffi::c_int,
    pub unserialize_max_depth: i64,
}
impl<Un1: Copy, Un2: Copy, Str, Zv: Copy, Hash: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy, ZendLlist, Time: Copy, PhpStreamStatbuf: Copy, UrlAdaptStateEx: Copy> Copy for PhpBasicGlobals<Un1, Un2, Str, Zv, Hash, ZendFcallInfo, ZendFcallInfoCache, ZendLlist, Time, PhpStreamStatbuf, UrlAdaptStateEx> {}
impl<Un1: Copy, Un2: Copy, Str, Zv: Copy, Hash: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy, ZendLlist, Time: Copy, PhpStreamStatbuf: Copy, UrlAdaptStateEx: Copy> Clone for PhpBasicGlobals<Un1, Un2, Str, Zv, Hash, ZendFcallInfo, ZendFcallInfoCache, ZendLlist, Time, PhpStreamStatbuf, UrlAdaptStateEx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// url_adapt_state_ex_t (shared layout, round 80).
#[repr(C)]
pub struct UrlAdaptStateEx<Hash, SmartStr> {
    pub tag: SmartStr,
    pub arg: SmartStr,
    pub val: SmartStr,
    pub buf: SmartStr,
    pub result: SmartStr,
    pub form_app: SmartStr,
    pub url_app: SmartStr,
    pub active: core::ffi::c_int,
    pub lookup_data: *mut core::ffi::c_char,
    pub state: core::ffi::c_int,
    pub type_0: core::ffi::c_int,
    pub attr_val: SmartStr,
    pub tag_type: core::ffi::c_int,
    pub attr_type: core::ffi::c_int,
    pub tags: *mut Hash,
}
impl<Hash, SmartStr: Copy> Copy for UrlAdaptStateEx<Hash, SmartStr> {}
impl<Hash, SmartStr: Copy> Clone for UrlAdaptStateEx<Hash, SmartStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// in_addr (shared layout, round 80).
#[repr(C)]
pub struct InAddr<InAddrT> {
    pub s_addr: InAddrT,
}
impl<InAddrT: Copy> Copy for InAddr<InAddrT> {}
impl<InAddrT: Copy> Clone for InAddr<InAddrT> {
    fn clone(&self) -> Self {
        *self
    }
}

/// smart_string (shared layout, round 80).
#[repr(C)]
pub struct SmartString {
    pub c: *mut core::ffi::c_char,
    pub len: usize,
    pub a: usize,
}
impl Copy for SmartString {}
impl Clone for SmartString {
    fn clone(&self) -> Self {
        *self
    }
}

/// in6_addr (shared layout, round 80).
#[repr(C)]
pub struct In6Addr<Un> {
    pub __in6_u: Un,
}
impl<Un: Copy> Copy for In6Addr<Un> {}
impl<Un: Copy> Clone for In6Addr<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_in (shared layout, round 80).
#[repr(C)]
pub struct SockaddrIn<SaFamily, InPort, InAddr> {
    pub sin_family: SaFamily,
    pub sin_port: InPort,
    pub sin_addr: InAddr,
    pub sin_zero: [core::ffi::c_uchar; 8],
}
impl<SaFamily: Copy, InPort: Copy, InAddr: Copy> Copy for SockaddrIn<SaFamily, InPort, InAddr> {}
impl<SaFamily: Copy, InPort: Copy, InAddr: Copy> Clone for SockaddrIn<SaFamily, InPort, InAddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_in6 (shared layout, round 80).
#[repr(C)]
pub struct SockaddrIn6<SaFamily, InPort, In6Addr> {
    pub sin6_family: SaFamily,
    pub sin6_port: InPort,
    pub sin6_flowinfo: u32,
    pub sin6_addr: In6Addr,
    pub sin6_scope_id: u32,
}
impl<SaFamily: Copy, InPort: Copy, In6Addr: Copy> Copy for SockaddrIn6<SaFamily, InPort, In6Addr> {}
impl<SaFamily: Copy, InPort: Copy, In6Addr: Copy> Clone for SockaddrIn6<SaFamily, InPort, In6Addr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_row (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketRow {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketRow {}
impl Clone for StMysqlndPacketRow {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_cached_sha2_result (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketCachedSha2Result {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketCachedSha2Result {}
impl Clone for StMysqlndPacketCachedSha2Result {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_sha256_pk_request_response (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketSha256PkRequestResponse {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketSha256PkRequestResponse {}
impl Clone for StMysqlndPacketSha256PkRequestResponse {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_sha256_pk_request (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketSha256PkRequest {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketSha256PkRequest {}
impl Clone for StMysqlndPacketSha256PkRequest {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_chg_user_resp (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketChgUserResp {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketChgUserResp {}
impl Clone for StMysqlndPacketChgUserResp {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_prepare_response (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketPrepareResponse {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketPrepareResponse {}
impl Clone for StMysqlndPacketPrepareResponse {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_stats (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketStats {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketStats {}
impl Clone for StMysqlndPacketStats {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_res_field (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketResField {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketResField {}
impl Clone for StMysqlndPacketResField {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_rset_header (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketRsetHeader {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketRsetHeader {}
impl Clone for StMysqlndPacketRsetHeader {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_eof (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketEof {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketEof {}
impl Clone for StMysqlndPacketEof {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_command (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketCommand {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketCommand {}
impl Clone for StMysqlndPacketCommand {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_ok (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketOk {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketOk {}
impl Clone for StMysqlndPacketOk {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_change_auth_response (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketChangeAuthResponse {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketChangeAuthResponse {}
impl Clone for StMysqlndPacketChangeAuthResponse {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_auth_response (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketAuthResponse {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketAuthResponse {}
impl Clone for StMysqlndPacketAuthResponse {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_auth (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketAuth {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketAuth {}
impl Clone for StMysqlndPacketAuth {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_greet (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketGreet {
    _private: [u8; 0],
}
impl Copy for StMysqlndPacketGreet {}
impl Clone for StMysqlndPacketGreet {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_allocator_methods (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndAllocatorMethods {
    pub m_emalloc: OptRustFn1<usize, *mut core::ffi::c_void>,
    pub m_pemalloc: OptRustFn2<usize, bool, *mut core::ffi::c_void>,
    pub m_ecalloc:
        OptRustFn2<core::ffi::c_uint, usize, *mut core::ffi::c_void>,
    pub m_pecalloc:
        OptRustFn3<core::ffi::c_uint, usize, bool, *mut core::ffi::c_void>,
    pub m_erealloc:
        OptRustFn2<*mut core::ffi::c_void, usize, *mut core::ffi::c_void>,
    pub m_perealloc: OptRustFn3<*mut core::ffi::c_void, usize, bool, *mut core::ffi::c_void>,
    pub m_efree: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub m_pefree: OptRustFn2<*mut core::ffi::c_void, bool, ()>,
    pub m_pememdup: OptRustFn3<*const core::ffi::c_char, usize, bool, *mut core::ffi::c_char>,
    pub m_pestrndup: OptRustFn3<*const core::ffi::c_char, usize, bool, *mut core::ffi::c_char>,
    pub m_pestrdup:
        OptRustFn2<*const core::ffi::c_char, bool, *mut core::ffi::c_char>,
}
impl Copy for StMysqlndAllocatorMethods {}
impl Clone for StMysqlndAllocatorMethods {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_header (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketHeader<MysqlndPacketMethods> {
    pub size: usize,
    pub packet_no: u8,
    pub m: *mut MysqlndPacketMethods,
}
impl<MysqlndPacketMethods> Copy for StMysqlndPacketHeader<MysqlndPacketMethods> {}
impl<MysqlndPacketMethods> Clone for StMysqlndPacketHeader<MysqlndPacketMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_methods (shared layout, round 81).
#[repr(C)]
pub struct StMysqlndPacketMethods<MysqlndConnData, EnumFuncStatus> {
    pub read_from_net: OptRustFn2<*mut MysqlndConnData, *mut core::ffi::c_void, EnumFuncStatus>,
    pub write_to_net:
        OptRustFn2<*mut MysqlndConnData, *mut core::ffi::c_void, usize>,
    pub free_mem: OptRustFn1<*mut core::ffi::c_void, ()>,
}
impl<MysqlndConnData, EnumFuncStatus> Copy for StMysqlndPacketMethods<MysqlndConnData, EnumFuncStatus> {}
impl<MysqlndConnData, EnumFuncStatus> Clone for StMysqlndPacketMethods<MysqlndConnData, EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_param (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgParam<Un1, Un2, PhpdbgParamType> {
    pub type_0: PhpdbgParamType,
    pub num: i64,
    pub addr: u64,
    pub file: Un1,
    pub method: Un2,
    pub str_0: *mut core::ffi::c_char,
    pub len: usize,
    pub next: *mut Self,
    pub top: *mut Self,
}
impl<Un1: Copy, Un2: Copy, PhpdbgParamType: Copy> Copy for PhpdbgParam<Un1, Un2, PhpdbgParamType> {}
impl<Un1: Copy, Un2: Copy, PhpdbgParamType: Copy> Clone for PhpdbgParam<Un1, Un2, PhpdbgParamType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_btree_result (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgBtreeResult {
    pub idx: u64,
    pub ptr: *mut core::ffi::c_void,
}
impl Copy for PhpdbgBtreeResult {}
impl Clone for PhpdbgBtreeResult {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_btree_branch (shared layout, round 81).
#[repr(C)]
pub union PhpdbgBtreeBranch<PhpdbgBtreeResult: Copy> {
    pub branches: [*mut Self; 2],
    pub result: PhpdbgBtreeResult,
}
impl<PhpdbgBtreeResult: Copy> Copy for PhpdbgBtreeBranch<PhpdbgBtreeResult> {}
impl<PhpdbgBtreeResult: Copy> Clone for PhpdbgBtreeBranch<PhpdbgBtreeResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_btree (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgBtree<PhpdbgBtreeBranch> {
    pub count: u64,
    pub depth: u64,
    pub persistent: bool,
    pub branch: *mut PhpdbgBtreeBranch,
}
impl<PhpdbgBtreeBranch> Copy for PhpdbgBtree<PhpdbgBtreeBranch> {}
impl<PhpdbgBtreeBranch> Clone for PhpdbgBtree<PhpdbgBtreeBranch> {
    fn clone(&self) -> Self {
        *self
    }
}

/// key_value_s (shared layout, round 81).
#[repr(C)]
pub struct KeyValueS {
    pub next: *mut Self,
    pub key: *mut core::ffi::c_char,
    pub value: *mut core::ffi::c_char,
}
impl Copy for KeyValueS {}
impl Clone for KeyValueS {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_signal_safe_mem (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgSignalSafeMem<ZendMmHeap> {
    pub mem: *mut core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut ZendMmHeap,
    pub old_heap: *mut ZendMmHeap,
}
impl<ZendMmHeap> Copy for PhpdbgSignalSafeMem<ZendMmHeap> {}
impl<ZendMmHeap> Clone for PhpdbgSignalSafeMem<ZendMmHeap> {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_frame_t (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgFrame<ExecuteData, Generator> {
    pub num: core::ffi::c_int,
    pub generator: *mut Generator,
    pub execute_data: *mut ExecuteData,
}
impl<ExecuteData, Generator> Copy for PhpdbgFrame<ExecuteData, Generator> {}
impl<ExecuteData, Generator> Clone for PhpdbgFrame<ExecuteData, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_lexer_data (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgLexerData {
    pub len: core::ffi::c_uint,
    pub text: *mut core::ffi::c_uchar,
    pub cursor: *mut core::ffi::c_uchar,
    pub marker: *mut core::ffi::c_uchar,
    pub ctxmarker: *mut core::ffi::c_uchar,
    pub state: core::ffi::c_int,
}
impl Copy for PhpdbgLexerData {}
impl Clone for PhpdbgLexerData {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_color_t (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgColor {
    pub name: *mut core::ffi::c_char,
    pub name_length: usize,
    pub code: [core::ffi::c_char; 12],
}
impl Copy for PhpdbgColor {}
impl Clone for PhpdbgColor {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_watch_collision (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgWatchCollision<Hash, PhpdbgWatchpoint> {
    pub ref_0: PhpdbgWatchpoint,
    pub reference: PhpdbgWatchpoint,
    pub parents: Hash,
}
impl<Hash: Copy, PhpdbgWatchpoint: Copy> Copy for PhpdbgWatchCollision<Hash, PhpdbgWatchpoint> {}
impl<Hash: Copy, PhpdbgWatchpoint: Copy> Clone for PhpdbgWatchCollision<Hash, PhpdbgWatchpoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_watchpoint_t (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgWatchpoint<Un1, Un2, Hash, PhpdbgWatchtype, ZendRefcounted, PhpdbgWatchCollision> {
    pub addr: Un1,
    pub size: usize,
    pub type_0: PhpdbgWatchtype,
    pub ref_0: *mut ZendRefcounted,
    pub elements: Hash,
    pub coll: *mut PhpdbgWatchCollision,
    pub backup: Un2,
}
impl<Un1: Copy, Un2: Copy, Hash: Copy, PhpdbgWatchtype: Copy, ZendRefcounted, PhpdbgWatchCollision> Copy for PhpdbgWatchpoint<Un1, Un2, Hash, PhpdbgWatchtype, ZendRefcounted, PhpdbgWatchCollision> {}
impl<Un1: Copy, Un2: Copy, Hash: Copy, PhpdbgWatchtype: Copy, ZendRefcounted, PhpdbgWatchCollision> Clone for PhpdbgWatchpoint<Un1, Un2, Hash, PhpdbgWatchtype, ZendRefcounted, PhpdbgWatchCollision> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_watch_element (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgWatchElement<Un, Str, Hash, PhpdbgWatchpoint> {
    pub id: u32,
    pub watch: *mut PhpdbgWatchpoint,
    pub flags: core::ffi::c_char,
    pub child: *mut Self,
    pub parent: *mut Self,
    pub child_container: Hash,
    pub parent_container: *mut Hash,
    pub name_in_parent: *mut Str,
    pub str_0: *mut Str,
    pub backup: Un,
}
impl<Un: Copy, Str, Hash: Copy, PhpdbgWatchpoint> Copy for PhpdbgWatchElement<Un, Str, Hash, PhpdbgWatchpoint> {}
impl<Un: Copy, Str, Hash: Copy, PhpdbgWatchpoint> Clone for PhpdbgWatchElement<Un, Str, Hash, PhpdbgWatchpoint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_oplog_entry (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgOplogEntry<Str, ZendClassEntry, ZendOp> {
    pub next: *mut Self,
    pub function_name: *mut Str,
    pub scope: *mut ZendClassEntry,
    pub filename: *mut Str,
    pub opcodes: *mut ZendOp,
    pub op: *mut ZendOp,
}
impl<Str, ZendClassEntry, ZendOp> Copy for PhpdbgOplogEntry<Str, ZendClassEntry, ZendOp> {}
impl<Str, ZendClassEntry, ZendOp> Clone for PhpdbgOplogEntry<Str, ZendClassEntry, ZendOp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_oplog_list (shared layout, round 81).
#[repr(C)]
pub struct PhpdbgOplogList<PhpdbgOplogEntry> {
    pub prev: *mut Self,
    pub start: PhpdbgOplogEntry,
}
impl<PhpdbgOplogEntry: Copy> Copy for PhpdbgOplogList<PhpdbgOplogEntry> {}
impl<PhpdbgOplogEntry: Copy> Clone for PhpdbgOplogList<PhpdbgOplogEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_phpdbg_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendPhpdbgGlobals<Un1, Un2, Str, Zv, Hash, ExecuteData, OpArray, File, ZendObject, PhpdbgFrame, PhpdbgLexerData, PhpdbgParam, Sigaction, Pthread, PhpdbgBtree, PhpdbgWatchElement, ZendFileHandle, ZendCompilePosition, ZendArena, PhpdbgOplogList, PhpdbgOplogEntry, PhpStream, PhpdbgColor, PhpStreamWrapper, PhpdbgSignalSafeMem, SigjmpBuf> {
    pub bp: [Hash; 11],
    pub registered: Hash,
    pub seek: Hash,
    pub seek_ex: *mut ExecuteData,
    pub handled_exception: *mut ZendObject,
    pub frame: PhpdbgFrame,
    pub last_line: u32,
    pub cur_command: *mut core::ffi::c_char,
    pub lexer: PhpdbgLexerData,
    pub parser_stack: *mut PhpdbgParam,
    pub old_sigsegv_signal: Sigaction,
    pub watch_userfaultfd: core::ffi::c_int,
    pub watch_userfault_thread: Pthread,
    pub watchpoint_tree: PhpdbgBtree,
    pub watch_HashTables: PhpdbgBtree,
    pub watch_elements: Hash,
    pub watch_collisions: Hash,
    pub watch_recreation: Hash,
    pub watch_free: Hash,
    pub watchlist_mem: *mut Hash,
    pub original_watchlist_mem: *mut Hash,
    pub watchlist_mem_backup: *mut Hash,
    pub watchpoint_hit: bool,
    pub original_free_function: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub watch_tmp: *mut PhpdbgWatchElement,
    pub exec: *mut core::ffi::c_char,
    pub exec_len: usize,
    pub ops: *mut OpArray,
    pub retval: Zv,
    pub bp_count: core::ffi::c_int,
    pub vmret: core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: OptRustFn2<*mut ZendFileHandle, core::ffi::c_int, *mut OpArray>,
    pub init_compile_file: OptRustFn2<*mut ZendFileHandle, core::ffi::c_int, *mut OpArray>,
    pub compile_string: OptRustFn3<*mut Str, *const core::ffi::c_char, ZendCompilePosition, *mut OpArray>,
    pub file_sources: Hash,
    pub oplog_arena: *mut ZendArena,
    pub oplog_list: *mut PhpdbgOplogList,
    pub oplog_cur: *mut PhpdbgOplogEntry,
    pub io: [Un1; 3],
    pub php_stdiop_write: OptRustFn3<*mut PhpStream, *const core::ffi::c_char, usize, isize>,
    pub err_buf: Un2,
    pub req_id: u64,
    pub prompt: [*mut core::ffi::c_char; 2],
    pub colors: [*const PhpdbgColor; 3],
    pub buffer: *mut core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut File,
    pub orig_url_wrap_php: *const PhpStreamWrapper,
    pub input_buffer: [core::ffi::c_char; 500],
    pub input_buflen: core::ffi::c_int,
    pub sigsafe_mem: PhpdbgSignalSafeMem,
    pub sigsegv_bailout: *mut SigjmpBuf,
    pub flags: u64,
    pub sapi_name_ptr: *mut core::ffi::c_char,
    pub lines: u64,
}
impl<Un1: Copy, Un2: Copy, Str, Zv: Copy, Hash: Copy, ExecuteData, OpArray, File, ZendObject, PhpdbgFrame: Copy, PhpdbgLexerData: Copy, PhpdbgParam, Sigaction: Copy, Pthread: Copy, PhpdbgBtree: Copy, PhpdbgWatchElement, ZendFileHandle, ZendCompilePosition, ZendArena, PhpdbgOplogList, PhpdbgOplogEntry, PhpStream, PhpdbgColor, PhpStreamWrapper, PhpdbgSignalSafeMem: Copy, SigjmpBuf> Copy for ZendPhpdbgGlobals<Un1, Un2, Str, Zv, Hash, ExecuteData, OpArray, File, ZendObject, PhpdbgFrame, PhpdbgLexerData, PhpdbgParam, Sigaction, Pthread, PhpdbgBtree, PhpdbgWatchElement, ZendFileHandle, ZendCompilePosition, ZendArena, PhpdbgOplogList, PhpdbgOplogEntry, PhpStream, PhpdbgColor, PhpStreamWrapper, PhpdbgSignalSafeMem, SigjmpBuf> {}
impl<Un1: Copy, Un2: Copy, Str, Zv: Copy, Hash: Copy, ExecuteData, OpArray, File, ZendObject, PhpdbgFrame: Copy, PhpdbgLexerData: Copy, PhpdbgParam, Sigaction: Copy, Pthread: Copy, PhpdbgBtree: Copy, PhpdbgWatchElement, ZendFileHandle, ZendCompilePosition, ZendArena, PhpdbgOplogList, PhpdbgOplogEntry, PhpStream, PhpdbgColor, PhpStreamWrapper, PhpdbgSignalSafeMem: Copy, SigjmpBuf> Clone for ZendPhpdbgGlobals<Un1, Un2, Str, Zv, Hash, ExecuteData, OpArray, File, ZendObject, PhpdbgFrame, PhpdbgLexerData, PhpdbgParam, Sigaction, Pthread, PhpdbgBtree, PhpdbgWatchElement, ZendFileHandle, ZendCompilePosition, ZendArena, PhpdbgOplogList, PhpdbgOplogEntry, PhpStream, PhpdbgColor, PhpStreamWrapper, PhpdbgSignalSafeMem, SigjmpBuf> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_event_s (shared layout, round 81).
#[repr(C)]
pub struct FpmEventS<Timeval> {
    pub fd: core::ffi::c_int,
    pub timeout: Timeval,
    pub frequency: Timeval,
    pub callback: OptRustFn3<*mut Self, core::ffi::c_short, *mut core::ffi::c_void, ()>,
    pub arg: *mut core::ffi::c_void,
    pub flags: core::ffi::c_int,
    pub index: core::ffi::c_int,
    pub which: core::ffi::c_short,
}
impl<Timeval: Copy> Copy for FpmEventS<Timeval> {}
impl<Timeval: Copy> Clone for FpmEventS<Timeval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_scoreboard_s (shared layout, round 81).
#[repr(C)]
pub struct FpmScoreboardS<Un, Atomic, Time, FpmScoreboardProcS> {
    pub c2rust_unnamed: Un,
    pub writer_active: Atomic,
    pub reader_count: core::ffi::c_uint,
    pub pool: [core::ffi::c_char; 32],
    pub pm: core::ffi::c_int,
    pub start_epoch: Time,
    pub idle: core::ffi::c_int,
    pub active: core::ffi::c_int,
    pub active_max: core::ffi::c_int,
    pub requests: core::ffi::c_ulong,
    pub max_children_reached: core::ffi::c_uint,
    pub lq: core::ffi::c_int,
    pub lq_max: core::ffi::c_int,
    pub lq_len: core::ffi::c_uint,
    pub nprocs: core::ffi::c_uint,
    pub free_proc: core::ffi::c_int,
    pub slow_rq: core::ffi::c_ulong,
    pub memory_peak: usize,
    pub shared: *mut Self,
    pub procs: [FpmScoreboardProcS; 0],
}
impl<Un: Copy, Atomic: Copy, Time: Copy, FpmScoreboardProcS: Copy> Copy for FpmScoreboardS<Un, Atomic, Time, FpmScoreboardProcS> {}
impl<Un: Copy, Atomic: Copy, Time: Copy, FpmScoreboardProcS: Copy> Clone for FpmScoreboardS<Un, Atomic, Time, FpmScoreboardProcS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_child_s (shared layout, round 81).
#[repr(C)]
pub struct FpmChildS<Timeval, FpmWorkerPoolS, FpmEventS, Pid, ZlogStream> {
    pub prev: *mut Self,
    pub next: *mut Self,
    pub started: Timeval,
    pub wp: *mut FpmWorkerPoolS,
    pub ev_stdout: FpmEventS,
    pub ev_stderr: FpmEventS,
    pub ev_free: FpmEventS,
    pub shm_slot_i: core::ffi::c_int,
    pub fd_stdout: core::ffi::c_int,
    pub fd_stderr: core::ffi::c_int,
    pub tracer: OptRustFn1<*mut Self, ()>,
    pub slow_logged: Timeval,
    pub idle_kill: bool,
    pub postponed_free: bool,
    pub pid: Pid,
    pub scoreboard_i: core::ffi::c_int,
    pub log_stream: *mut ZlogStream,
}
impl<Timeval: Copy, FpmWorkerPoolS, FpmEventS: Copy, Pid: Copy, ZlogStream> Copy for FpmChildS<Timeval, FpmWorkerPoolS, FpmEventS, Pid, ZlogStream> {}
impl<Timeval: Copy, FpmWorkerPoolS, FpmEventS: Copy, Pid: Copy, ZlogStream> Clone for FpmChildS<Timeval, FpmWorkerPoolS, FpmEventS, Pid, ZlogStream> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_worker_pool_config_s (shared layout, round 81).
#[repr(C)]
pub struct FpmWorkerPoolConfigS<KeyValueS> {
    pub name: *mut core::ffi::c_char,
    pub prefix: *mut core::ffi::c_char,
    pub user: *mut core::ffi::c_char,
    pub group: *mut core::ffi::c_char,
    pub listen_address: *mut core::ffi::c_char,
    pub listen_backlog: core::ffi::c_int,
    pub listen_owner: *mut core::ffi::c_char,
    pub listen_group: *mut core::ffi::c_char,
    pub listen_mode: *mut core::ffi::c_char,
    pub listen_allowed_clients: *mut core::ffi::c_char,
    pub process_priority: core::ffi::c_int,
    pub process_dumpable: core::ffi::c_int,
    pub pm: core::ffi::c_int,
    pub pm_max_children: core::ffi::c_int,
    pub pm_start_servers: core::ffi::c_int,
    pub pm_min_spare_servers: core::ffi::c_int,
    pub pm_max_spare_servers: core::ffi::c_int,
    pub pm_max_spawn_rate: core::ffi::c_int,
    pub pm_process_idle_timeout: core::ffi::c_int,
    pub pm_max_requests: core::ffi::c_int,
    pub pm_status_path: *mut core::ffi::c_char,
    pub pm_status_listen: *mut core::ffi::c_char,
    pub ping_path: *mut core::ffi::c_char,
    pub ping_response: *mut core::ffi::c_char,
    pub access_log: *mut core::ffi::c_char,
    pub access_format: *mut core::ffi::c_char,
    pub access_suppress_paths: *mut KeyValueS,
    pub slowlog: *mut core::ffi::c_char,
    pub request_slowlog_timeout: core::ffi::c_int,
    pub request_slowlog_trace_depth: core::ffi::c_int,
    pub request_terminate_timeout: core::ffi::c_int,
    pub request_terminate_timeout_track_finished: core::ffi::c_int,
    pub rlimit_files: core::ffi::c_int,
    pub rlimit_core: core::ffi::c_int,
    pub chroot: *mut core::ffi::c_char,
    pub chdir: *mut core::ffi::c_char,
    pub catch_workers_output: core::ffi::c_int,
    pub decorate_workers_output: core::ffi::c_int,
    pub clear_env: core::ffi::c_int,
    pub security_limit_extensions: *mut core::ffi::c_char,
    pub env: *mut KeyValueS,
    pub php_admin_values: *mut KeyValueS,
    pub php_values: *mut KeyValueS,
}
impl<KeyValueS> Copy for FpmWorkerPoolConfigS<KeyValueS> {}
impl<KeyValueS> Clone for FpmWorkerPoolConfigS<KeyValueS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_worker_pool_s (shared layout, round 81).
#[repr(C)]
pub struct FpmWorkerPoolS<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {
    pub next: *mut Self,
    pub shared: *mut Self,
    pub config: *mut FpmWorkerPoolConfigS,
    pub user: *mut core::ffi::c_char,
    pub home: *mut core::ffi::c_char,
    pub listen_address_domain: FpmAddressDomain,
    pub listening_socket: core::ffi::c_int,
    pub set_uid: Uid,
    pub set_gid: Gid,
    pub set_user: *mut core::ffi::c_char,
    pub socket_uid: Uid,
    pub socket_gid: Gid,
    pub socket_mode: core::ffi::c_int,
    pub children: *mut FpmChildS,
    pub running_children: core::ffi::c_int,
    pub idle_spawn_rate: core::ffi::c_int,
    pub warn_max_children: core::ffi::c_int,
    pub scoreboard: *mut FpmScoreboardS,
    pub log_fd: core::ffi::c_int,
    pub limit_extensions: *mut *mut core::ffi::c_char,
    pub ondemand_event: *mut FpmEventS,
    pub socket_event_set: core::ffi::c_int,
}
impl<FpmWorkerPoolConfigS, FpmAddressDomain: Copy, Uid: Copy, Gid: Copy, FpmChildS, FpmScoreboardS, FpmEventS> Copy for FpmWorkerPoolS<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {}
impl<FpmWorkerPoolConfigS, FpmAddressDomain: Copy, Uid: Copy, Gid: Copy, FpmChildS, FpmScoreboardS, FpmEventS> Clone for FpmWorkerPoolS<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_globals_s (shared layout, round 81).
#[repr(C)]
pub struct FpmGlobalsS<Pid> {
    pub parent_pid: Pid,
    pub argc: core::ffi::c_int,
    pub argv: *mut *mut core::ffi::c_char,
    pub config: *mut core::ffi::c_char,
    pub prefix: *mut core::ffi::c_char,
    pub pid: *mut core::ffi::c_char,
    pub running_children: core::ffi::c_int,
    pub error_log_fd: core::ffi::c_int,
    pub log_level: core::ffi::c_int,
    pub listening_socket: core::ffi::c_int,
    pub max_requests: core::ffi::c_int,
    pub is_child: core::ffi::c_int,
    pub test_successful: core::ffi::c_int,
    pub heartbeat: core::ffi::c_int,
    pub run_as_root: core::ffi::c_int,
    pub force_stderr: core::ffi::c_int,
    pub send_config_pipe: [core::ffi::c_int; 2],
}
impl<Pid: Copy> Copy for FpmGlobalsS<Pid> {}
impl<Pid: Copy> Clone for FpmGlobalsS<Pid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _ttinfo (shared layout, round 81).
#[repr(C)]
pub struct Ttinfo {
    pub offset: i32,
    pub isdst: core::ffi::c_int,
    pub abbr_idx: core::ffi::c_uint,
    pub isstdcnt: core::ffi::c_uint,
    pub isgmtcnt: core::ffi::c_uint,
}
impl Copy for Ttinfo {}
impl Clone for Ttinfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// _tlinfo (shared layout, round 81).
#[repr(C)]
pub struct Tlinfo {
    pub trans: i64,
    pub offset: i32,
}
impl Copy for Tlinfo {}
impl Clone for Tlinfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// _tlocinfo (shared layout, round 81).
#[repr(C)]
pub struct Tlocinfo {
    pub country_code: [core::ffi::c_char; 3],
    pub latitude: core::ffi::c_double,
    pub longitude: core::ffi::c_double,
    pub comments: *mut core::ffi::c_char,
}
impl Copy for Tlocinfo {}
impl Clone for Tlocinfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_posix_trans_info (shared layout, round 81).
#[repr(C)]
pub struct TimelibPosixTransInfo<Un> {
    pub type_0: core::ffi::c_int,
    pub c2rust_unnamed: Un,
    pub hour: core::ffi::c_int,
}
impl<Un: Copy> Copy for TimelibPosixTransInfo<Un> {}
impl<Un: Copy> Clone for TimelibPosixTransInfo<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_posix_str (shared layout, round 81).
#[repr(C)]
pub struct TimelibPosixStr<TimelibSll, TimelibPosixTransInfo> {
    pub std: *mut core::ffi::c_char,
    pub std_offset: TimelibSll,
    pub dst: *mut core::ffi::c_char,
    pub dst_offset: TimelibSll,
    pub dst_begin: *mut TimelibPosixTransInfo,
    pub dst_end: *mut TimelibPosixTransInfo,
    pub type_index_std_type: core::ffi::c_int,
    pub type_index_dst_type: core::ffi::c_int,
}
impl<TimelibSll: Copy, TimelibPosixTransInfo> Copy for TimelibPosixStr<TimelibSll, TimelibPosixTransInfo> {}
impl<TimelibSll: Copy, TimelibPosixTransInfo> Clone for TimelibPosixStr<TimelibSll, TimelibPosixTransInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_tzinfo (shared layout, round 81).
#[repr(C)]
pub struct TimelibTzinfo<Un1, Un2, Ttinfo, Tlinfo, Tlocinfo, TimelibPosixStr> {
    pub name: *mut core::ffi::c_char,
    pub _bit32: Un1,
    pub bit64: Un2,
    pub trans: *mut i64,
    pub trans_idx: *mut core::ffi::c_uchar,
    pub type_0: *mut Ttinfo,
    pub timezone_abbr: *mut core::ffi::c_char,
    pub leap_times: *mut Tlinfo,
    pub bc: core::ffi::c_uchar,
    pub location: Tlocinfo,
    pub posix_string: *mut core::ffi::c_char,
    pub posix_info: *mut TimelibPosixStr,
}
impl<Un1: Copy, Un2: Copy, Ttinfo, Tlinfo, Tlocinfo: Copy, TimelibPosixStr> Copy for TimelibTzinfo<Un1, Un2, Ttinfo, Tlinfo, Tlocinfo, TimelibPosixStr> {}
impl<Un1: Copy, Un2: Copy, Ttinfo, Tlinfo, Tlocinfo: Copy, TimelibPosixStr> Clone for TimelibTzinfo<Un1, Un2, Ttinfo, Tlinfo, Tlocinfo, TimelibPosixStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_rel_time (shared layout, round 81).
#[repr(C)]
pub struct TimelibRelTime<Un, TimelibSll> {
    pub y: TimelibSll,
    pub m: TimelibSll,
    pub d: TimelibSll,
    pub h: TimelibSll,
    pub i: TimelibSll,
    pub s: TimelibSll,
    pub us: TimelibSll,
    pub weekday: core::ffi::c_int,
    pub weekday_behavior: core::ffi::c_int,
    pub first_last_day_of: core::ffi::c_int,
    pub invert: core::ffi::c_int,
    pub days: TimelibSll,
    pub special: Un,
    pub have_weekday_relative: core::ffi::c_uint,
    pub have_special_relative: core::ffi::c_uint,
}
impl<Un: Copy, TimelibSll: Copy> Copy for TimelibRelTime<Un, TimelibSll> {}
impl<Un: Copy, TimelibSll: Copy> Clone for TimelibRelTime<Un, TimelibSll> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_time (shared layout, round 81).
#[repr(C)]
pub struct TimelibTime<TimelibSll, TimelibTzinfo, TimelibRelTime> {
    pub y: TimelibSll,
    pub m: TimelibSll,
    pub d: TimelibSll,
    pub h: TimelibSll,
    pub i: TimelibSll,
    pub s: TimelibSll,
    pub us: TimelibSll,
    pub z: core::ffi::c_int,
    pub tz_abbr: *mut core::ffi::c_char,
    pub tz_info: *mut TimelibTzinfo,
    pub dst: core::ffi::c_int,
    pub relative: TimelibRelTime,
    pub sse: TimelibSll,
    pub have_time: core::ffi::c_uint,
    pub have_date: core::ffi::c_uint,
    pub have_zone: core::ffi::c_uint,
    pub have_relative: core::ffi::c_uint,
    pub have_weeknr_day: core::ffi::c_uint,
    pub sse_uptodate: core::ffi::c_uint,
    pub tim_uptodate: core::ffi::c_uint,
    pub is_localtime: core::ffi::c_uint,
    pub zone_type: core::ffi::c_uint,
}
impl<TimelibSll: Copy, TimelibTzinfo, TimelibRelTime: Copy> Copy for TimelibTime<TimelibSll, TimelibTzinfo, TimelibRelTime> {}
impl<TimelibSll: Copy, TimelibTzinfo, TimelibRelTime: Copy> Clone for TimelibTime<TimelibSll, TimelibTzinfo, TimelibRelTime> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_range (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaRange {
    pub min: i64,
    pub max: i64,
    pub underflow: bool,
    pub overflow: bool,
}
impl Copy for ZendSsaRange {}
impl Clone for ZendSsaRange {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_range_constraint (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaRangeConstraint<ZendSsaRange, ZendSsaNegativeLat> {
    pub range: ZendSsaRange,
    pub min_var: core::ffi::c_int,
    pub max_var: core::ffi::c_int,
    pub min_ssa_var: core::ffi::c_int,
    pub max_ssa_var: core::ffi::c_int,
    pub negative: ZendSsaNegativeLat,
}
impl<ZendSsaRange: Copy, ZendSsaNegativeLat: Copy> Copy for ZendSsaRangeConstraint<ZendSsaRange, ZendSsaNegativeLat> {}
impl<ZendSsaRange: Copy, ZendSsaNegativeLat: Copy> Clone for ZendSsaRangeConstraint<ZendSsaRange, ZendSsaNegativeLat> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_type_constraint (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaTypeConstraint<ZendClassEntry> {
    pub type_mask: u32,
    pub ce: *mut ZendClassEntry,
}
impl<ZendClassEntry> Copy for ZendSsaTypeConstraint<ZendClassEntry> {}
impl<ZendClassEntry> Clone for ZendSsaTypeConstraint<ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_pi_constraint (shared layout, round 81).
#[repr(C)]
pub union ZendSsaPiConstraint<ZendSsaRangeConstraint: Copy, ZendSsaTypeConstraint: Copy> {
    pub range: ZendSsaRangeConstraint,
    pub type_0: ZendSsaTypeConstraint,
}
impl<ZendSsaRangeConstraint: Copy, ZendSsaTypeConstraint: Copy> Copy for ZendSsaPiConstraint<ZendSsaRangeConstraint, ZendSsaTypeConstraint> {}
impl<ZendSsaRangeConstraint: Copy, ZendSsaTypeConstraint: Copy> Clone for ZendSsaPiConstraint<ZendSsaRangeConstraint, ZendSsaTypeConstraint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_phi (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaPhi<ZendSsaPiConstraint> {
    pub next: *mut Self,
    pub pi: core::ffi::c_int,
    pub constraint: ZendSsaPiConstraint,
    pub var: core::ffi::c_int,
    pub ssa_var: core::ffi::c_int,
    pub block: core::ffi::c_int,
    pub has_range_constraint: bool,
    pub use_chains: *mut *mut Self,
    pub sym_use_chain: *mut Self,
    pub sources: *mut core::ffi::c_int,
}
impl<ZendSsaPiConstraint: Copy> Copy for ZendSsaPhi<ZendSsaPiConstraint> {}
impl<ZendSsaPiConstraint: Copy> Clone for ZendSsaPhi<ZendSsaPiConstraint> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_block (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaBlock<ZendSsaPhi> {
    pub phis: *mut ZendSsaPhi,
}
impl<ZendSsaPhi> Copy for ZendSsaBlock<ZendSsaPhi> {}
impl<ZendSsaPhi> Clone for ZendSsaBlock<ZendSsaPhi> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_op (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaOp {
    pub op1_use: core::ffi::c_int,
    pub op2_use: core::ffi::c_int,
    pub result_use: core::ffi::c_int,
    pub op1_def: core::ffi::c_int,
    pub op2_def: core::ffi::c_int,
    pub result_def: core::ffi::c_int,
    pub op1_use_chain: core::ffi::c_int,
    pub op2_use_chain: core::ffi::c_int,
    pub res_use_chain: core::ffi::c_int,
}
impl Copy for ZendSsaOp {}
impl Clone for ZendSsaOp {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_var (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaVar<ZendSsaPhi> {
    pub var: core::ffi::c_int,
    pub scc: core::ffi::c_int,
    pub definition: core::ffi::c_int,
    pub use_chain: core::ffi::c_int,
    pub definition_phi: *mut ZendSsaPhi,
    pub phi_use_chain: *mut ZendSsaPhi,
    pub sym_use_chain: *mut ZendSsaPhi,
                    pub no_val_scc_entry_alias_escape_state: [u8; 1],
        pub c2rust_padding: [u8; 7],
}
impl<ZendSsaPhi> Copy for ZendSsaVar<ZendSsaPhi> {}
impl<ZendSsaPhi> Clone for ZendSsaVar<ZendSsaPhi> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa_var_info (shared layout, round 81).
#[repr(C)]
pub struct ZendSsaVarInfo<ZendSsaRange, ZendClassEntry> {
    pub type_0: u32,
                                    pub has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference:
        [u8; 1],
        pub c2rust_padding: [u8; 3],
    pub range: ZendSsaRange,
    pub ce: *mut ZendClassEntry,
}
impl<ZendSsaRange: Copy, ZendClassEntry> Copy for ZendSsaVarInfo<ZendSsaRange, ZendClassEntry> {}
impl<ZendSsaRange: Copy, ZendClassEntry> Clone for ZendSsaVarInfo<ZendSsaRange, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ssa (shared layout, round 81).
#[repr(C)]
pub struct ZendSsa<ZendCfg, ZendSsaBlock, ZendSsaOp, ZendSsaVar, ZendSsaVarInfo> {
    pub cfg: ZendCfg,
    pub vars_count: core::ffi::c_int,
    pub sccs: core::ffi::c_int,
    pub blocks: *mut ZendSsaBlock,
    pub ops: *mut ZendSsaOp,
    pub vars: *mut ZendSsaVar,
    pub var_info: *mut ZendSsaVarInfo,
}
impl<ZendCfg: Copy, ZendSsaBlock, ZendSsaOp, ZendSsaVar, ZendSsaVarInfo> Copy for ZendSsa<ZendCfg, ZendSsaBlock, ZendSsaOp, ZendSsaVar, ZendSsaVarInfo> {}
impl<ZendCfg: Copy, ZendSsaBlock, ZendSsaOp, ZendSsaVar, ZendSsaVarInfo> Clone for ZendSsa<ZendCfg, ZendSsaBlock, ZendSsaOp, ZendSsaVar, ZendSsaVarInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ptr_stack (shared layout, round 81).
#[repr(C)]
pub struct ZendPtrStack {
    pub top: core::ffi::c_int,
    pub max: core::ffi::c_int,
    pub elements: *mut *mut core::ffi::c_void,
    pub top_element: *mut *mut core::ffi::c_void,
    pub persistent: bool,
}
impl Copy for ZendPtrStack {}
impl Clone for ZendPtrStack {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_type_list (shared layout, round 81).
#[repr(C)]
pub struct ZendTypeList<ZendType> {
    pub num_types: u32,
    pub types: [ZendType; 1],
}
impl<ZendType: Copy> Copy for ZendTypeList<ZendType> {}
impl<ZendType: Copy> Clone for ZendTypeList<ZendType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_optimizer_ctx (shared layout, round 81).
#[repr(C)]
pub struct ZendOptimizerCtx<Hash, ZendArena, ZendScript> {
    pub arena: *mut ZendArena,
    pub script: *mut ZendScript,
    pub constants: *mut Hash,
    pub optimization_level: i64,
    pub debug_level: i64,
}
impl<Hash: Copy, ZendArena, ZendScript> Copy for ZendOptimizerCtx<Hash, ZendArena, ZendScript> {}
impl<Hash: Copy, ZendArena, ZendScript> Clone for ZendOptimizerCtx<Hash, ZendArena, ZendScript> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_basic_block (shared layout, round 81).
#[repr(C)]
pub struct ZendBasicBlock {
    pub successors: *mut core::ffi::c_int,
    pub flags: u32,
    pub start: u32,
    pub len: u32,
    pub successors_count: core::ffi::c_int,
    pub predecessors_count: core::ffi::c_int,
    pub predecessor_offset: core::ffi::c_int,
    pub idom: core::ffi::c_int,
    pub loop_header: core::ffi::c_int,
    pub level: core::ffi::c_int,
    pub children: core::ffi::c_int,
    pub next_child: core::ffi::c_int,
    pub successors_storage: [core::ffi::c_int; 2],
}
impl Copy for ZendBasicBlock {}
impl Clone for ZendBasicBlock {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_cfg (shared layout, round 81).
#[repr(C)]
pub struct ZendCfg<ZendBasicBlock> {
    pub blocks_count: core::ffi::c_int,
    pub edges_count: core::ffi::c_int,
    pub blocks: *mut ZendBasicBlock,
    pub predecessors: *mut core::ffi::c_int,
    pub map: *mut u32,
    pub flags: u32,
}
impl<ZendBasicBlock> Copy for ZendCfg<ZendBasicBlock> {}
impl<ZendBasicBlock> Clone for ZendCfg<ZendBasicBlock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_mm_heap (shared layout, round 81).
#[repr(C)]
pub struct ZendMmHeap {
    _private: [u8; 0],
}
impl Copy for ZendMmHeap {}
impl Clone for ZendMmHeap {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_serialize_data (shared layout, round 81).
#[repr(C)]
pub struct PhpSerializeData {
    _private: [u8; 0],
}
impl Copy for PhpSerializeData {}
impl Clone for PhpSerializeData {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_unserialize_data (shared layout, round 81).
#[repr(C)]
pub struct PhpUnserializeData {
    _private: [u8; 0],
}
impl Copy for PhpUnserializeData {}
impl Clone for PhpUnserializeData {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_fiber_stack (shared layout, round 81).
#[repr(C)]
pub struct ZendFiberStack {
    _private: [u8; 0],
}
impl Copy for ZendFiberStack {}
impl Clone for ZendFiberStack {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_extension (shared layout, round 81).
#[repr(C)]
pub struct ZendExtension<StartupFunc, ShutdownFunc, ActivateFunc, DeactivateFunc, MessageHandlerFunc, OpArrayHandlerFunc, StatementHandlerFunc, FcallBeginHandlerFunc, FcallEndHandlerFunc, OpArrayCtorFunc, OpArrayDtorFunc, OpArrayPersistCalcFunc, OpArrayPersistFunc> {
    pub name: *const core::ffi::c_char,
    pub version: *const core::ffi::c_char,
    pub author: *const core::ffi::c_char,
    pub URL: *const core::ffi::c_char,
    pub copyright: *const core::ffi::c_char,
    pub startup: StartupFunc,
    pub shutdown: ShutdownFunc,
    pub activate: ActivateFunc,
    pub deactivate: DeactivateFunc,
    pub message_handler: MessageHandlerFunc,
    pub op_array_handler: OpArrayHandlerFunc,
    pub statement_handler: StatementHandlerFunc,
    pub fcall_begin_handler: FcallBeginHandlerFunc,
    pub fcall_end_handler: FcallEndHandlerFunc,
    pub op_array_ctor: OpArrayCtorFunc,
    pub op_array_dtor: OpArrayDtorFunc,
    pub api_no_check: OptRustFn1<core::ffi::c_int, core::ffi::c_int>,
    pub build_id_check: OptRustFn1<*const core::ffi::c_char, core::ffi::c_int>,
    pub op_array_persist_calc: OpArrayPersistCalcFunc,
    pub op_array_persist: OpArrayPersistFunc,
    pub reserved5: *mut core::ffi::c_void,
    pub reserved6: *mut core::ffi::c_void,
    pub reserved7: *mut core::ffi::c_void,
    pub reserved8: *mut core::ffi::c_void,
    pub handle: *mut core::ffi::c_void,
    pub resource_number: core::ffi::c_int,
}
impl<StartupFunc: Copy, ShutdownFunc: Copy, ActivateFunc: Copy, DeactivateFunc: Copy, MessageHandlerFunc: Copy, OpArrayHandlerFunc: Copy, StatementHandlerFunc: Copy, FcallBeginHandlerFunc: Copy, FcallEndHandlerFunc: Copy, OpArrayCtorFunc: Copy, OpArrayDtorFunc: Copy, OpArrayPersistCalcFunc: Copy, OpArrayPersistFunc: Copy> Copy for ZendExtension<StartupFunc, ShutdownFunc, ActivateFunc, DeactivateFunc, MessageHandlerFunc, OpArrayHandlerFunc, StatementHandlerFunc, FcallBeginHandlerFunc, FcallEndHandlerFunc, OpArrayCtorFunc, OpArrayDtorFunc, OpArrayPersistCalcFunc, OpArrayPersistFunc> {}
impl<StartupFunc: Copy, ShutdownFunc: Copy, ActivateFunc: Copy, DeactivateFunc: Copy, MessageHandlerFunc: Copy, OpArrayHandlerFunc: Copy, StatementHandlerFunc: Copy, FcallBeginHandlerFunc: Copy, FcallEndHandlerFunc: Copy, OpArrayCtorFunc: Copy, OpArrayDtorFunc: Copy, OpArrayPersistCalcFunc: Copy, OpArrayPersistFunc: Copy> Clone for ZendExtension<StartupFunc, ShutdownFunc, ActivateFunc, DeactivateFunc, MessageHandlerFunc, OpArrayHandlerFunc, StatementHandlerFunc, FcallBeginHandlerFunc, FcallEndHandlerFunc, OpArrayCtorFunc, OpArrayDtorFunc, OpArrayPersistCalcFunc, OpArrayPersistFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ast_zval (shared layout, round 81).
#[repr(C)]
pub struct ZendAstZval<Zv, ZendAstKind, ZendAstAttr> {
    pub kind: ZendAstKind,
    pub attr: ZendAstAttr,
    pub val: Zv,
}
impl<Zv: Copy, ZendAstKind: Copy, ZendAstAttr: Copy> Copy for ZendAstZval<Zv, ZendAstKind, ZendAstAttr> {}
impl<Zv: Copy, ZendAstKind: Copy, ZendAstAttr: Copy> Clone for ZendAstZval<Zv, ZendAstKind, ZendAstAttr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UConverter (shared layout, round 81).
#[repr(C)]
pub struct Uconverter {
    _private: [u8; 0],
}
impl Copy for Uconverter {}
impl Clone for Uconverter {
    fn clone(&self) -> Self {
        *self
    }
}

/// _uconv_t (shared layout, round 81).
#[repr(C)]
pub struct Uconv<Uconverter, Uchar> {
    pub uconv: *mut Uconverter,
    pub utf8: *mut Uconverter,
    pub pivot_buf: [Uchar; 1024],
    pub pivot_source: *mut Uchar,
    pub pivot_target: *mut Uchar,
}
impl<Uconverter, Uchar: Copy> Copy for Uconv<Uconverter, Uchar> {}
impl<Uconverter, Uchar: Copy> Clone for Uconv<Uconverter, Uchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// magic_set (shared layout, round 81).
#[repr(C)]
pub struct MagicSet<Un, Cont, Out, Mode, Valuetype, Mlist> {
    pub mlist: [*mut Mlist; 2],
    pub c: Cont,
    pub o: Out,
    pub offset: u32,
    pub eoffset: u32,
    pub error: core::ffi::c_int,
    pub flags: core::ffi::c_int,
    pub event_flags: core::ffi::c_int,
    pub file: *const core::ffi::c_char,
    pub line: usize,
    pub mode: Mode,
    pub magwarn: u16,
    pub search: Un,
    pub ms_value: Valuetype,
    pub indir_max: u16,
    pub name_max: u16,
    pub elf_shnum_max: u16,
    pub elf_phnum_max: u16,
    pub elf_notes_max: u16,
    pub regex_max: u16,
    pub magwarn_max: u16,
    pub bytes_max: usize,
    pub encoding_max: usize,
    pub elf_shsize_max: usize,
}
impl<Un: Copy, Cont: Copy, Out: Copy, Mode: Copy, Valuetype: Copy, Mlist> Copy for MagicSet<Un, Cont, Out, Mode, Valuetype, Mlist> {}
impl<Un: Copy, Cont: Copy, Out: Copy, Mode: Copy, Valuetype: Copy, Mlist> Clone for MagicSet<Un, Cont, Out, Mode, Valuetype, Mlist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// magic (shared layout, round 81).
#[repr(C)]
pub struct Magic<Un, Valuetype> {
    pub cont_level: u16,
    pub flag: u8,
    pub factor: u8,
    pub reln: u8,
    pub vallen: u8,
    pub type_0: u8,
    pub in_type: u8,
    pub in_op: u8,
    pub mask_op: u8,
    pub cond: u8,
    pub factor_op: u8,
    pub offset: i32,
    pub in_offset: i32,
    pub lineno: u32,
    pub _u: Un,
    pub value: Valuetype,
    pub desc: [core::ffi::c_char; 64],
    pub mimetype: [core::ffi::c_char; 80],
    pub apple: [core::ffi::c_char; 8],
    pub ext: [core::ffi::c_char; 120],
}
impl<Un: Copy, Valuetype: Copy> Copy for Magic<Un, Valuetype> {}
impl<Un: Copy, Valuetype: Copy> Clone for Magic<Un, Valuetype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// mlist (shared layout, round 81).
#[repr(C)]
pub struct Mlist<Magic> {
    pub magic: *mut Magic,
    pub nmagic: usize,
    pub map: *mut core::ffi::c_void,
    pub next: *mut Self,
    pub prev: *mut Self,
}
impl<Magic> Copy for Mlist<Magic> {}
impl<Magic> Clone for Mlist<Magic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// VALUETYPE (shared layout, round 81).
#[repr(C)]
pub union Valuetype {
    pub b: u8,
    pub h: u16,
    pub l: u32,
    pub q: u64,
    pub hs: [u8; 2],
    pub hl: [u8; 4],
    pub hq: [u8; 8],
    pub s: [core::ffi::c_char; 128],
    pub us: [core::ffi::c_uchar; 128],
    pub guid: [u64; 2],
    pub f: core::ffi::c_float,
    pub d: core::ffi::c_double,
}
impl Copy for Valuetype {}
impl Clone for Valuetype {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_result (shared layout, round 81).
#[repr(C)]
pub struct PhpRandomResult {
    pub result: u64,
    pub size: usize,
}
impl Copy for PhpRandomResult {}
impl Clone for PhpRandomResult {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_algo (shared layout, round 81).
#[repr(C)]
pub struct PhpRandomAlgo<Hash, PhpRandomResult> {
    pub state_size: usize,
    pub generate: OptRustFn1<*mut core::ffi::c_void, PhpRandomResult>,
    pub range: OptRustFn3<*mut core::ffi::c_void, i64, i64, i64>,
    pub serialize: OptRustFn2<*mut core::ffi::c_void, *mut Hash, bool>,
    pub unserialize: OptRustFn2<*mut core::ffi::c_void, *mut Hash, bool>,
}
impl<Hash: Copy, PhpRandomResult> Copy for PhpRandomAlgo<Hash, PhpRandomResult> {}
impl<Hash: Copy, PhpRandomResult> Clone for PhpRandomAlgo<Hash, PhpRandomResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_algo_with_state (shared layout, round 81).
#[repr(C)]
pub struct PhpRandomAlgoWithState<PhpRandomAlgo> {
    pub algo: *const PhpRandomAlgo,
    pub state: *mut core::ffi::c_void,
}
impl<PhpRandomAlgo> Copy for PhpRandomAlgoWithState<PhpRandomAlgo> {}
impl<PhpRandomAlgo> Clone for PhpRandomAlgoWithState<PhpRandomAlgo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_bcmath_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendBcmathGlobals<BcNum> {
    pub _zero_: BcNum,
    pub _one_: BcNum,
    pub _two_: BcNum,
    pub bc_precision: core::ffi::c_int,
    pub arena: *mut core::ffi::c_char,
    pub arena_offset: usize,
}
impl<BcNum: Copy> Copy for ZendBcmathGlobals<BcNum> {}
impl<BcNum: Copy> Clone for ZendBcmathGlobals<BcNum> {
    fn clone(&self) -> Self {
        *self
    }
}

/// dirent (shared layout, round 81).
#[repr(C)]
pub struct Dirent<Ino, Off> {
    pub d_ino: Ino,
    pub d_off: Off,
    pub d_reclen: core::ffi::c_ushort,
    pub d_type: core::ffi::c_uchar,
    pub d_name: [core::ffi::c_char; 256],
}
impl<Ino: Copy, Off: Copy> Copy for Dirent<Ino, Off> {}
impl<Ino: Copy, Off: Copy> Clone for Dirent<Ino, Off> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_un (shared layout, round 81).
#[repr(C)]
pub struct SockaddrUn<SaFamily> {
    pub sun_family: SaFamily,
    pub sun_path: [core::ffi::c_char; 108],
}
impl<SaFamily: Copy> Copy for SockaddrUn<SaFamily> {}
impl<SaFamily: Copy> Clone for SockaddrUn<SaFamily> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_storage (shared layout, round 81).
#[repr(C)]
pub struct SockaddrStorage<SaFamily> {
    pub ss_family: SaFamily,
    pub __ss_padding: [core::ffi::c_char; 118],
    pub __ss_align: core::ffi::c_ulong,
}
impl<SaFamily: Copy> Copy for SockaddrStorage<SaFamily> {}
impl<SaFamily: Copy> Clone for SockaddrStorage<SaFamily> {
    fn clone(&self) -> Self {
        *self
    }
}

/// tms (shared layout, round 81).
#[repr(C)]
pub struct Tms<Clock> {
    pub tms_utime: Clock,
    pub tms_stime: Clock,
    pub tms_cutime: Clock,
    pub tms_cstime: Clock,
}
impl<Clock: Copy> Copy for Tms<Clock> {}
impl<Clock: Copy> Clone for Tms<Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zlog_stream (shared layout, round 81).
#[repr(C)]
pub struct ZlogStream<ZlogStreamBuffer> {
    pub flags: core::ffi::c_int,
    pub use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [u8; 2],
    pub c2rust_padding: [u8; 2],
    pub fd: core::ffi::c_int,
    pub line: core::ffi::c_int,
    pub child_pid: core::ffi::c_int,
    pub function: *const core::ffi::c_char,
    pub buf: ZlogStreamBuffer,
    pub len: usize,
    pub buf_init_size: usize,
    pub prefix_len: usize,
    pub msg_prefix: *mut core::ffi::c_char,
    pub msg_prefix_len: usize,
    pub msg_suffix: *mut core::ffi::c_char,
    pub msg_suffix_len: usize,
    pub msg_final_suffix: *mut core::ffi::c_char,
    pub msg_final_suffix_len: usize,
}
impl<ZlogStreamBuffer: Copy> Copy for ZlogStream<ZlogStreamBuffer> {}
impl<ZlogStreamBuffer: Copy> Clone for ZlogStream<ZlogStreamBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zlog_stream_buffer (shared layout, round 81).
#[repr(C)]
pub struct ZlogStreamBuffer {
    pub data: *mut core::ffi::c_char,
    pub size: usize,
}
impl Copy for ZlogStreamBuffer {}
impl Clone for ZlogStreamBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// dba_lock (shared layout, round 81).
#[repr(C)]
pub struct DbaLock<PhpStream> {
    pub fp: *mut PhpStream,
    pub mode: core::ffi::c_int,
}
impl<PhpStream> Copy for DbaLock<PhpStream> {}
impl<PhpStream> Clone for DbaLock<PhpStream> {
    fn clone(&self) -> Self {
        *self
    }
}

/// dba_info (shared layout, round 81).
#[repr(C)]
pub struct DbaInfo<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    pub dbf: *mut core::ffi::c_void,
    pub path: *mut Str,
    pub mode: DbaMode,
    pub fp: *mut PhpStream,
    pub fd: core::ffi::c_int,
    pub file_permission: core::ffi::c_int,
    pub map_size: i64,
    pub driver_flags: i64,
    pub flags: core::ffi::c_int,
    pub hnd: *const DbaHandler,
    pub lock: DbaLock,
}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Copy for DbaInfo<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Clone for DbaInfo<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// dba_handler (shared layout, round 81).
#[repr(C)]
pub struct DbaHandler<Str, DbaInfo, ZendResult> {
    pub name: *const core::ffi::c_char,
    pub flags: core::ffi::c_int,
    pub open: OptRustFn2<*mut DbaInfo, *mut *const core::ffi::c_char, ZendResult>,
    pub close: OptRustFn1<*mut DbaInfo, ()>,
    pub fetch: OptRustFn3<*mut DbaInfo, *mut Str, core::ffi::c_int, *mut Str>,
    pub update: OptRustFn4<*mut DbaInfo, *mut Str, *mut Str, core::ffi::c_int, ZendResult>,
    pub exists: OptRustFn2<*mut DbaInfo, *mut Str, ZendResult>,
    pub delete: OptRustFn2<*mut DbaInfo, *mut Str, ZendResult>,
    pub firstkey: OptRustFn1<*mut DbaInfo, *mut Str>,
    pub nextkey: OptRustFn1<*mut DbaInfo, *mut Str>,
    pub optimize: OptRustFn1<*mut DbaInfo, ZendResult>,
    pub sync: OptRustFn1<*mut DbaInfo, ZendResult>,
    pub info: OptRustFn2<*const Self, *mut DbaInfo, *mut core::ffi::c_char>,
}
impl<Str, DbaInfo, ZendResult> Copy for DbaHandler<Str, DbaInfo, ZendResult> {}
impl<Str, DbaInfo, ZendResult> Clone for DbaHandler<Str, DbaInfo, ZendResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// RedisBackoff (shared layout, round 81).
#[repr(C)]
pub struct Redisbackoff {
    pub algorithm: core::ffi::c_uint,
    pub base: u64,
    pub cap: u64,
    pub previous_backoff: u64,
}
impl Copy for Redisbackoff {}
impl Clone for Redisbackoff {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_stream_dirent (shared layout, round 81).
#[repr(C)]
pub struct PhpStreamDirent {
    pub d_name: [core::ffi::c_char; 4096],
    pub d_type: core::ffi::c_uchar,
}
impl Copy for PhpStreamDirent {}
impl Clone for PhpStreamDirent {
    fn clone(&self) -> Self {
        *self
    }
}

/// ssa bitfield accessors (shared layout, round 81).
impl<ZendSsaPhi> ZendSsaVar<ZendSsaPhi> {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn scc_entry(&self) -> bool {
        (self.no_val_scc_entry_alias_escape_state[0] >> 1) & 1 != 0
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
    pub fn alias(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 2) & 0b11) as u32
    }
    pub const fn set_escape_state(&mut self, value: u32) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(0b11 << 4)) | (((value as u8) & 0b11) << 4);
    }
    pub const fn set_no_val(&mut self, value: bool) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !1) | (value as u8);
    }
    pub const fn set_scc_entry(&mut self, value: bool) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(1 << 1)) | ((value as u8) << 1);
    }
    pub const fn set_alias(&mut self, value: u32) {
        let b = &mut self.no_val_scc_entry_alias_escape_state[0];
        *b = (*b & !(0b11 << 2)) | (((value as u8) & 0b11) << 2);
    }
}
impl<ZendSsaRange, ZendClassEntry> ZendSsaVarInfo<ZendSsaRange, ZendClassEntry> {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
    }
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
    pub fn use_as_double(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 3) & 1 != 0
    }
    pub const fn set_has_range(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !1) | (value as u8);
    }
    pub const fn set_is_instanceof(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !(1 << 1)) | ((value as u8) << 1);
    }
    pub fn recursive(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 2) & 1 != 0
    }
    pub const fn set_use_as_double(&mut self, value: bool) {
        let b = &mut self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0];
        *b = (*b & !(1 << 3)) | ((value as u8) << 3);
    }
}

/// php_dom_libxml_ns_mapper (shared layout, round 81).
#[repr(C)]
pub struct PhpDomLibxmlNsMapper<Hash, Xmlnsptr> {
    pub html_ns: Xmlnsptr,
    pub prefixless_xmlns_ns: Xmlnsptr,
    pub uri_to_prefix_map: Hash,
}
impl<Hash: Copy, Xmlnsptr: Copy> Copy for PhpDomLibxmlNsMapper<Hash, Xmlnsptr> {}
impl<Hash: Copy, Xmlnsptr: Copy> Clone for PhpDomLibxmlNsMapper<Hash, Xmlnsptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_uri_parser (shared layout, round 81).
#[repr(C)]
pub struct PhpUriParser<Un, Str, Zv, PhpUriRecompositionMode> {
    pub name: *const core::ffi::c_char,
    pub parse: OptRustFn5<*const core::ffi::c_char, usize, *const core::ffi::c_void, *mut Zv, bool, *mut core::ffi::c_void>,
    pub clone: OptRustFn1<*mut core::ffi::c_void, *mut core::ffi::c_void>,
    pub to_string: OptRustFn3<*mut core::ffi::c_void, PhpUriRecompositionMode, bool, *mut Str>,
    pub destroy: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub property_handler: Un,
}
impl<Un: Copy, Str, Zv: Copy, PhpUriRecompositionMode> Copy for PhpUriParser<Un, Str, Zv, PhpUriRecompositionMode> {}
impl<Un: Copy, Str, Zv: Copy, PhpUriRecompositionMode> Clone for PhpUriParser<Un, Str, Zv, PhpUriRecompositionMode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_uri_property_handler (shared layout, round 81).
#[repr(C)]
pub struct PhpUriPropertyHandler<PhpUriPropertyHandlerRead, PhpUriPropertyHandlerWrite> {
    pub read: PhpUriPropertyHandlerRead,
    pub write: PhpUriPropertyHandlerWrite,
}
impl<PhpUriPropertyHandlerRead: Copy, PhpUriPropertyHandlerWrite: Copy> Copy for PhpUriPropertyHandler<PhpUriPropertyHandlerRead, PhpUriPropertyHandlerWrite> {}
impl<PhpUriPropertyHandlerRead: Copy, PhpUriPropertyHandlerWrite: Copy> Clone for PhpUriPropertyHandler<PhpUriPropertyHandlerRead, PhpUriPropertyHandlerWrite> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_ns_magic_token (shared layout, round 81).
#[repr(C)]
pub struct PhpDomNsMagicToken {
    _private: [u8; 0],
}
impl Copy for PhpDomNsMagicToken {}
impl Clone for PhpDomNsMagicToken {
    fn clone(&self) -> Self {
        *self
    }
}

/// dom_nnodemap_object (shared layout, round 81).
#[repr(C)]
pub struct DomNnodemapObject<Un, DomObject, PhpLibxmlCacheTag, Xmldictptr, PhpDomObjMapHandler> {
    pub baseobj: *mut DomObject,
    pub cached_length: i64,
    pub c2rust_unnamed: Un,
    pub cache_tag: PhpLibxmlCacheTag,
    pub cached_obj: *mut DomObject,
    pub cached_obj_index: i64,
    pub dict: Xmldictptr,
    pub handler: *const PhpDomObjMapHandler,
    pub release_local: bool,
    pub release_ns: bool,
    pub release_array: bool,
}
impl<Un: Copy, DomObject, PhpLibxmlCacheTag: Copy, Xmldictptr: Copy, PhpDomObjMapHandler> Copy for DomNnodemapObject<Un, DomObject, PhpLibxmlCacheTag, Xmldictptr, PhpDomObjMapHandler> {}
impl<Un: Copy, DomObject, PhpLibxmlCacheTag: Copy, Xmldictptr: Copy, PhpDomObjMapHandler> Clone for DomNnodemapObject<Un, DomObject, PhpLibxmlCacheTag, Xmldictptr, PhpDomObjMapHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_obj_map_handler (shared layout, round 81).
#[repr(C)]
pub struct PhpDomObjMapHandler<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    pub length: OptRustFn1<*mut DomNnodemapObject, i64>,
    pub get_item: OptRustFn3<*mut DomNnodemapObject, i64, *mut Zv, ()>,
    pub get_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, Xmlnodeptr>,
    pub has_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, bool>,
    pub collection_named_item_iter: OptRustFn2<*mut DomNnodemapObject, *mut PhpDomObjMapCollectionIter, ()>,
    pub use_cache: bool,
    pub nameless: bool,
}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Copy for PhpDomObjMapHandler<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Clone for PhpDomObjMapHandler<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_obj_map_collection_iter (shared layout, round 81).
#[repr(C)]
pub struct PhpDomObjMapCollectionIter<Xmlnodeptr> {
    pub cur: i64,
    pub next: i64,
    pub candidate: Xmlnodeptr,
    pub basep: Xmlnodeptr,
}
impl<Xmlnodeptr: Copy> Copy for PhpDomObjMapCollectionIter<Xmlnodeptr> {}
impl<Xmlnodeptr: Copy> Clone for PhpDomObjMapCollectionIter<Xmlnodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_private_data (shared layout, round 81).
#[repr(C)]
pub struct PhpDomPrivateData<Hash, PhpLibxmlPrivateDataHeader, PhpDomLibxmlNsMapper> {
    pub header: PhpLibxmlPrivateDataHeader,
    pub ns_mapper: PhpDomLibxmlNsMapper,
    pub template_fragments: *mut Hash,
}
impl<Hash: Copy, PhpLibxmlPrivateDataHeader: Copy, PhpDomLibxmlNsMapper: Copy> Copy for PhpDomPrivateData<Hash, PhpLibxmlPrivateDataHeader, PhpDomLibxmlNsMapper> {}
impl<Hash: Copy, PhpLibxmlPrivateDataHeader: Copy, PhpDomLibxmlNsMapper: Copy> Clone for PhpDomPrivateData<Hash, PhpLibxmlPrivateDataHeader, PhpDomLibxmlNsMapper> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_var_runtime_page (shared layout, round 81).
#[repr(C)]
pub struct XdebugVarRuntimePage {
    pub page: core::ffi::c_int,
    pub current_element_nr: core::ffi::c_int,
    pub start_element_nr: core::ffi::c_int,
    pub end_element_nr: core::ffi::c_int,
}
impl Copy for XdebugVarRuntimePage {}
impl Clone for XdebugVarRuntimePage {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_var_export_options (shared layout, round 81).
#[repr(C)]
pub struct XdebugVarExportOptions<XdebugVarRuntimePage> {
    pub max_children: core::ffi::c_int,
    pub max_data: core::ffi::c_int,
    pub max_depth: core::ffi::c_int,
    pub show_hidden: core::ffi::c_int,
    pub extended_properties: core::ffi::c_int,
    pub encode_as_extended_property: core::ffi::c_int,
    pub show_location: core::ffi::c_int,
    pub runtime: *mut XdebugVarRuntimePage,
    pub no_decoration: core::ffi::c_int,
}
impl<XdebugVarRuntimePage> Copy for XdebugVarExportOptions<XdebugVarRuntimePage> {}
impl<XdebugVarRuntimePage> Clone for XdebugVarExportOptions<XdebugVarRuntimePage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _mbfl_language (shared layout, round 81).
#[repr(C)]
pub struct MbflLanguage<MbflNoLanguage, MbflNoEncoding> {
    pub no_language: MbflNoLanguage,
    pub name: *const core::ffi::c_char,
    pub short_name: *const core::ffi::c_char,
    pub aliases: *mut *const core::ffi::c_char,
    pub mail_charset: MbflNoEncoding,
    pub mail_header_encoding: MbflNoEncoding,
    pub mail_body_encoding: MbflNoEncoding,
}
impl<MbflNoLanguage: Copy, MbflNoEncoding: Copy> Copy for MbflLanguage<MbflNoLanguage, MbflNoEncoding> {}
impl<MbflNoLanguage: Copy, MbflNoEncoding: Copy> Clone for MbflLanguage<MbflNoLanguage, MbflNoEncoding> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A, B, C, D, E, F> PhpHashOps<A, B, C, D, E, F> {
    pub fn is_crypto(&self) -> core::ffi::c_uint {
        (self.is_crypto[0] & 1) as core::ffi::c_uint
    }
    pub const fn set_is_crypto(&mut self, v: core::ffi::c_uint) {
        self.is_crypto[0] = (self.is_crypto[0] & !1) | (v as u8 & 1);
    }
}

/// level_info (shared layout, round 81).
#[repr(C)]
pub struct LevelInfo {
    pub off: i32,
    pub got_match: core::ffi::c_int,
    pub last_match: core::ffi::c_int,
    pub last_cond: core::ffi::c_int,
}
impl Copy for LevelInfo {}
impl Clone for LevelInfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// cont (shared layout, round 81).
#[repr(C)]
pub struct Cont<LevelInfo> {
    pub len: usize,
    pub li: *mut LevelInfo,
}
impl<LevelInfo> Copy for Cont<LevelInfo> {}
impl<LevelInfo> Clone for Cont<LevelInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// out (shared layout, round 81).
#[repr(C)]
pub struct Out {
    pub buf: *mut core::ffi::c_char,
    pub blen: usize,
    pub pbuf: *mut core::ffi::c_char,
}
impl Copy for Out {}
impl Clone for Out {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_row (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketRowFull<MysqlndPacketHeader, MysqlndRowBuffer, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {
    pub header: MysqlndPacketHeader,
    pub field_count: u32,
    pub eof: bool,
    pub warning_count: u16,
    pub server_status: u16,
    pub row_buffer: MysqlndRowBuffer,
    pub result_set_memory_pool: *mut MysqlndMemoryPool,
    pub binary_protocol: bool,
    pub fields_metadata: *mut MysqlndField,
    pub error_info: MysqlndErrorInfo,
}
impl<MysqlndPacketHeader: Copy, MysqlndRowBuffer: Copy, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo: Copy> Copy for StMysqlndPacketRowFull<MysqlndPacketHeader, MysqlndRowBuffer, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {}
impl<MysqlndPacketHeader: Copy, MysqlndRowBuffer: Copy, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo: Copy> Clone for StMysqlndPacketRowFull<MysqlndPacketHeader, MysqlndRowBuffer, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_cached_sha2_result (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketCachedSha2ResultFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub response_code: u8,
    pub result: u8,
    pub request: u8,
    pub password: *mut u8,
    pub password_len: usize,
    pub new_auth_protocol: *mut core::ffi::c_char,
    pub new_auth_protocol_len: usize,
    pub new_auth_protocol_data: *mut u8,
    pub new_auth_protocol_data_len: usize,
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketCachedSha2ResultFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketCachedSha2ResultFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_sha256_pk_request_response (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketSha256PkRequestResponseFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub public_key: *mut u8,
    pub public_key_len: usize,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketSha256PkRequestResponseFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketSha256PkRequestResponseFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_sha256_pk_request (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketSha256PkRequestFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketSha256PkRequestFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketSha256PkRequestFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_chg_user_resp (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketChgUserRespFull<MysqlndPacketHeader, MysqlndErrorInfo> {
    pub header: MysqlndPacketHeader,
    pub response_code: u32,
    pub server_capabilities: u16,
    pub error_info: MysqlndErrorInfo,
    pub server_asked_323_auth: bool,
    pub new_auth_protocol: *mut core::ffi::c_char,
    pub new_auth_protocol_len: usize,
    pub new_auth_protocol_data: *mut u8,
    pub new_auth_protocol_data_len: usize,
}
impl<MysqlndPacketHeader: Copy, MysqlndErrorInfo: Copy> Copy for StMysqlndPacketChgUserRespFull<MysqlndPacketHeader, MysqlndErrorInfo> {}
impl<MysqlndPacketHeader: Copy, MysqlndErrorInfo: Copy> Clone for StMysqlndPacketChgUserRespFull<MysqlndPacketHeader, MysqlndErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_prepare_response (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketPrepareResponseFull<MysqlndPacketHeader, MysqlndErrorInfo> {
    pub header: MysqlndPacketHeader,
    pub error_code: core::ffi::c_uchar,
    pub stmt_id: u64,
    pub field_count: core::ffi::c_uint,
    pub param_count: core::ffi::c_uint,
    pub warning_count: core::ffi::c_uint,
    pub error_info: MysqlndErrorInfo,
}
impl<MysqlndPacketHeader: Copy, MysqlndErrorInfo: Copy> Copy for StMysqlndPacketPrepareResponseFull<MysqlndPacketHeader, MysqlndErrorInfo> {}
impl<MysqlndPacketHeader: Copy, MysqlndErrorInfo: Copy> Clone for StMysqlndPacketPrepareResponseFull<MysqlndPacketHeader, MysqlndErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_stats (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketStatsFull<MysqlndPacketHeader, MysqlndString> {
    pub header: MysqlndPacketHeader,
    pub message: MysqlndString,
}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy> Copy for StMysqlndPacketStatsFull<MysqlndPacketHeader, MysqlndString> {}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy> Clone for StMysqlndPacketStatsFull<MysqlndPacketHeader, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_res_field (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketResFieldFull<MysqlndPacketHeader, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {
    pub header: MysqlndPacketHeader,
    pub memory_pool: *mut MysqlndMemoryPool,
    pub metadata: *mut MysqlndField,
    pub skip_parsing: bool,
    pub error_info: MysqlndErrorInfo,
}
impl<MysqlndPacketHeader: Copy, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo: Copy> Copy for StMysqlndPacketResFieldFull<MysqlndPacketHeader, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {}
impl<MysqlndPacketHeader: Copy, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo: Copy> Clone for StMysqlndPacketResFieldFull<MysqlndPacketHeader, MysqlndMemoryPool, MysqlndField, MysqlndErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_rset_header (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketRsetHeaderFull<MysqlndPacketHeader, MysqlndString, MysqlndErrorInfo> {
    pub header: MysqlndPacketHeader,
    pub field_count: u64,
    pub warning_count: u16,
    pub server_status: u16,
    pub affected_rows: u64,
    pub last_insert_id: u64,
    pub info_or_local_file: MysqlndString,
    pub error_info: MysqlndErrorInfo,
}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy, MysqlndErrorInfo: Copy> Copy for StMysqlndPacketRsetHeaderFull<MysqlndPacketHeader, MysqlndString, MysqlndErrorInfo> {}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy, MysqlndErrorInfo: Copy> Clone for StMysqlndPacketRsetHeaderFull<MysqlndPacketHeader, MysqlndString, MysqlndErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_eof (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketEofFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub field_count: u8,
    pub warning_count: u16,
    pub server_status: u16,
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketEofFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketEofFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_command (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketCommandFull<MysqlndPacketHeader, PhpMysqlndServerCommand, MysqlndCstring> {
    pub header: MysqlndPacketHeader,
    pub command: PhpMysqlndServerCommand,
    pub argument: MysqlndCstring,
}
impl<MysqlndPacketHeader: Copy, PhpMysqlndServerCommand: Copy, MysqlndCstring: Copy> Copy for StMysqlndPacketCommandFull<MysqlndPacketHeader, PhpMysqlndServerCommand, MysqlndCstring> {}
impl<MysqlndPacketHeader: Copy, PhpMysqlndServerCommand: Copy, MysqlndCstring: Copy> Clone for StMysqlndPacketCommandFull<MysqlndPacketHeader, PhpMysqlndServerCommand, MysqlndCstring> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_ok (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketOkFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub field_count: u8,
    pub affected_rows: u64,
    pub last_insert_id: u64,
    pub server_status: u16,
    pub warning_count: u16,
    pub message: *mut core::ffi::c_char,
    pub message_len: usize,
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketOkFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketOkFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_change_auth_response (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketChangeAuthResponseFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub auth_data: *const u8,
    pub auth_data_len: usize,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketChangeAuthResponseFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketChangeAuthResponseFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_auth_response (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketAuthResponseFull<MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub response_code: u8,
    pub affected_rows: u64,
    pub last_insert_id: u64,
    pub server_status: u16,
    pub warning_count: u16,
    pub message: *mut core::ffi::c_char,
    pub message_len: usize,
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
    pub new_auth_protocol: *mut core::ffi::c_char,
    pub new_auth_protocol_len: usize,
    pub new_auth_protocol_data: *mut u8,
    pub new_auth_protocol_data_len: usize,
}
impl<MysqlndPacketHeader: Copy> Copy for StMysqlndPacketAuthResponseFull<MysqlndPacketHeader> {}
impl<MysqlndPacketHeader: Copy> Clone for StMysqlndPacketAuthResponseFull<MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_auth (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketAuthFull<Hash, MysqlndPacketHeader> {
    pub header: MysqlndPacketHeader,
    pub user: *const core::ffi::c_char,
    pub auth_data: *const u8,
    pub auth_data_len: usize,
    pub db: *const core::ffi::c_char,
    pub auth_plugin_name: *const core::ffi::c_char,
    pub client_flags: u32,
    pub max_packet_size: u32,
    pub charset_no: u8,
    pub send_auth_data: bool,
    pub is_change_user_packet: bool,
    pub silent: bool,
    pub connect_attr: *mut Hash,
    pub db_len: usize,
}
impl<Hash: Copy, MysqlndPacketHeader: Copy> Copy for StMysqlndPacketAuthFull<Hash, MysqlndPacketHeader> {}
impl<Hash: Copy, MysqlndPacketHeader: Copy> Clone for StMysqlndPacketAuthFull<Hash, MysqlndPacketHeader> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_packet_greet (shared layout, round 80).
#[repr(C)]
pub struct StMysqlndPacketGreetFull<MysqlndPacketHeader, MysqlndString> {
    pub header: MysqlndPacketHeader,
    pub protocol_version: u8,
    pub server_version: *mut core::ffi::c_char,
    pub thread_id: u32,
    pub intern_auth_plugin_data: [core::ffi::c_char; 20],
    pub authentication_plugin_data: MysqlndString,
    pub server_capabilities: u32,
    pub charset_no: u8,
    pub server_status: u16,
    pub pre41: bool,
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
    pub auth_protocol: *mut core::ffi::c_char,
}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy> Copy for StMysqlndPacketGreetFull<MysqlndPacketHeader, MysqlndString> {}
impl<MysqlndPacketHeader: Copy, MysqlndString: Copy> Clone for StMysqlndPacketGreetFull<MysqlndPacketHeader, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_signal_entry_t (shared layout, round 81).
#[repr(C)]
pub struct ZendSignalEntry {
    pub flags: core::ffi::c_int,
    pub handler: *mut core::ffi::c_void,
}
impl Copy for ZendSignalEntry {}
impl Clone for ZendSignalEntry {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_signal_t (shared layout, round 81).
#[repr(C)]
pub struct ZendSignal<Siginfo> {
    pub signo: core::ffi::c_int,
    pub siginfo: *mut Siginfo,
    pub context: *mut core::ffi::c_void,
}
impl<Siginfo> Copy for ZendSignal<Siginfo> {}
impl<Siginfo> Clone for ZendSignal<Siginfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_signal_queue_t (shared layout, round 81).
#[repr(C)]
pub struct ZendSignalQueue<ZendSignal> {
    pub zend_signal: ZendSignal,
    pub next: *mut Self,
}
impl<ZendSignal: Copy> Copy for ZendSignalQueue<ZendSignal> {}
impl<ZendSignal: Copy> Clone for ZendSignalQueue<ZendSignal> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_signal_globals_t (shared layout, round 81).
#[repr(C)]
pub struct ZendSignalGlobals<ZendSignalEntry, ZendSignalQueue> {
    pub depth: core::ffi::c_int,
    pub blocked: core::ffi::c_int,
    pub running: core::ffi::c_int,
    pub active: core::ffi::c_int,
    pub check: bool,
    pub reset: bool,
    pub handlers: [ZendSignalEntry; 65],
    pub pstorage: [ZendSignalQueue; 64],
    pub phead: *mut ZendSignalQueue,
    pub ptail: *mut ZendSignalQueue,
    pub pavail: *mut ZendSignalQueue,
}
impl<ZendSignalEntry: Copy, ZendSignalQueue: Copy> Copy for ZendSignalGlobals<ZendSignalEntry, ZendSignalQueue> {}
impl<ZendSignalEntry: Copy, ZendSignalQueue: Copy> Clone for ZendSignalGlobals<ZendSignalEntry, ZendSignalQueue> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_func_info (shared layout, round 81).
#[repr(C)]
pub struct ZendFuncInfo<ZendSsa, ZendCallInfo, ZendSsaVarInfo> {
    pub num: core::ffi::c_int,
    pub flags: u32,
    pub ssa: ZendSsa,
    pub caller_info: *mut ZendCallInfo,
    pub callee_info: *mut ZendCallInfo,
    pub call_map: *mut *mut ZendCallInfo,
    pub return_info: ZendSsaVarInfo,
}
impl<ZendSsa: Copy, ZendCallInfo, ZendSsaVarInfo: Copy> Copy for ZendFuncInfo<ZendSsa, ZendCallInfo, ZendSsaVarInfo> {}
impl<ZendSsa: Copy, ZendCallInfo, ZendSsaVarInfo: Copy> Clone for ZendFuncInfo<ZendSsa, ZendCallInfo, ZendSsaVarInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_call_info (shared layout, round 81).
#[repr(C)]
pub struct ZendCallInfo<OpArray, ZendOp, ZendFunction, ZendSendArgInfo> {
    pub caller_op_array: *mut OpArray,
    pub caller_init_opline: *mut ZendOp,
    pub caller_call_opline: *mut ZendOp,
    pub callee_func: *mut ZendFunction,
    pub next_caller: *mut Self,
    pub next_callee: *mut Self,
    pub recursive: bool,
    pub send_unpack: bool,
    pub named_args: bool,
    pub is_prototype: bool,
    pub is_frameless: bool,
    pub num_args: core::ffi::c_int,
    pub arg_info: [ZendSendArgInfo; 1],
}
impl<OpArray, ZendOp, ZendFunction, ZendSendArgInfo: Copy> Copy for ZendCallInfo<OpArray, ZendOp, ZendFunction, ZendSendArgInfo> {}
impl<OpArray, ZendOp, ZendFunction, ZendSendArgInfo: Copy> Clone for ZendCallInfo<OpArray, ZendOp, ZendFunction, ZendSendArgInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_send_arg_info (shared layout, round 81).
#[repr(C)]
pub struct ZendSendArgInfo<ZendOp> {
    pub opline: *mut ZendOp,
}
impl<ZendOp> Copy for ZendSendArgInfo<ZendOp> {}
impl<ZendOp> Clone for ZendSendArgInfo<ZendOp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_error_handling (shared layout, round 81).
#[repr(C)]
pub struct ZendErrorHandling<Handling, ZendClassEntry> {
    pub handling: Handling,
    pub exception: *mut ZendClassEntry,
}
impl<Handling: Copy, ZendClassEntry> Copy for ZendErrorHandling<Handling, ZendClassEntry> {}
impl<Handling: Copy, ZendClassEntry> Clone for ZendErrorHandling<Handling, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// RedisCmd (shared layout, round 81).
#[repr(C)]
pub struct Rediscmd<Redissock, SmartString, Rediscmdctx> {
    pub redis_sock: *mut Redissock,
    pub slot: core::ffi::c_short,
    pub s: SmartString,
    pub ctx: Rediscmdctx,
    pub argc: u32,
    pub head: *mut core::ffi::c_char,
}
impl<Redissock, SmartString: Copy, Rediscmdctx: Copy> Copy for Rediscmd<Redissock, SmartString, Rediscmdctx> {}
impl<Redissock, SmartString: Copy, Rediscmdctx: Copy> Clone for Rediscmd<Redissock, SmartString, Rediscmdctx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// ps_module_struct (shared layout, round 81).
#[repr(C)]
pub struct PsModuleStruct<Str, ZendResult> {
    pub s_name: *const core::ffi::c_char,
    pub s_open: OptRustFn3<*mut *mut core::ffi::c_void, *const core::ffi::c_char, *const core::ffi::c_char, ZendResult>,
    pub s_close: OptRustFn1<*mut *mut core::ffi::c_void, ZendResult>,
    pub s_read: OptRustFn4<*mut *mut core::ffi::c_void, *mut Str, *mut *mut Str, i64, ZendResult>,
    pub s_write: OptRustFn4<*mut *mut core::ffi::c_void, *mut Str, *mut Str, i64, ZendResult>,
    pub s_destroy: OptRustFn2<*mut *mut core::ffi::c_void, *mut Str, ZendResult>,
    pub s_gc: OptRustFn3<*mut *mut core::ffi::c_void, i64, *mut i64, i64>,
    pub s_create_sid: OptRustFn1<*mut *mut core::ffi::c_void, *mut Str>,
    pub s_validate_sid: OptRustFn2<*mut *mut core::ffi::c_void, *mut Str, ZendResult>,
    pub s_update_timestamp: OptRustFn4<*mut *mut core::ffi::c_void, *mut Str, *mut Str, i64, ZendResult>,
}
impl<Str, ZendResult> Copy for PsModuleStruct<Str, ZendResult> {}
impl<Str, ZendResult> Clone for PsModuleStruct<Str, ZendResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_stream_filter_factory (shared layout, round 81).
#[repr(C)]
pub struct PhpStreamFilterFactory<Zv, PhpStreamFilter> {
    pub create_filter: OptRustFn3<*const core::ffi::c_char, *mut Zv, u8, *mut PhpStreamFilter>,
}
impl<Zv: Copy, PhpStreamFilter> Copy for PhpStreamFilterFactory<Zv, PhpStreamFilter> {}
impl<Zv: Copy, PhpStreamFilter> Clone for PhpStreamFilterFactory<Zv, PhpStreamFilter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// ssl_ctx_st (shared layout, round 81).
#[repr(C)]
pub struct SslCtxSt {
    _private: [u8; 0],
}
impl Copy for SslCtxSt {}
impl Clone for SslCtxSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_entry_fp (shared layout, round 81).
#[repr(C)]
pub struct PharEntryFp<PhpStream, PharEntryFpInfo> {
    pub fp: *mut PhpStream,
    pub ufp: *mut PhpStream,
    pub manifest: *mut PharEntryFpInfo,
}
impl<PhpStream, PharEntryFpInfo> Copy for PharEntryFp<PhpStream, PharEntryFpInfo> {}
impl<PhpStream, PharEntryFpInfo> Clone for PharEntryFp<PhpStream, PharEntryFpInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_entry_fp_info (shared layout, round 81).
#[repr(C)]
pub struct PharEntryFpInfo<PharFpType> {
    pub fp_type: PharFpType,
    pub offset: i64,
}
impl<PharFpType: Copy> Copy for PharEntryFpInfo<PharFpType> {}
impl<PharFpType: Copy> Clone for PharEntryFpInfo<PharFpType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_archive_data (shared layout, round 81).
#[repr(C)]
pub struct PharArchiveData<Hash, PhpStream, PharMetadataTracker> {
    pub fname: *mut core::ffi::c_char,
    pub fname_len: u32,
    pub ext: *mut core::ffi::c_char,
    pub ext_len: u32,
    pub alias: *mut core::ffi::c_char,
    pub alias_len: u32,
    pub version: [core::ffi::c_char; 12],
    pub halt_offset: usize,
    pub manifest: Hash,
    pub virtual_dirs: Hash,
    pub mounted_dirs: Hash,
    pub flags: u32,
    pub min_timestamp: u32,
    pub max_timestamp: u32,
    pub fp: *mut PhpStream,
    pub ufp: *mut PhpStream,
    pub fp_refs: *mut Hash,
    pub refcount: core::ffi::c_int,
    pub sig_flags: u32,
    pub sig_len: u32,
    pub signature: *mut core::ffi::c_char,
    pub metadata_tracker: PharMetadataTracker,
    pub phar_pos: u32,
    pub is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
impl<Hash: Copy, PhpStream, PharMetadataTracker: Copy> Copy for PharArchiveData<Hash, PhpStream, PharMetadataTracker> {}
impl<Hash: Copy, PhpStream, PharMetadataTracker: Copy> Clone for PharArchiveData<Hash, PhpStream, PharMetadataTracker> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_metadata_tracker (shared layout, round 81).
#[repr(C)]
pub struct PharMetadataTracker<Str, Zv> {
    pub val: Zv,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy> Copy for PharMetadataTracker<Str, Zv> {}
impl<Str, Zv: Copy> Clone for PharMetadataTracker<Str, Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_phar_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendPharGlobals<Str, Hash, PharEntryFp, ZifHandler, PharArchiveData> {
    pub phar_persist_map: Hash,
    pub phar_fname_map: Hash,
    pub cached_fp: *mut PharEntryFp,
    pub phar_alias_map: Hash,
    pub phar_SERVER_mung_list: core::ffi::c_int,
    pub cache_list: *mut core::ffi::c_char,
    pub readonly: bool,
    pub manifest_cached: bool,
    pub persist: bool,
    pub has_zlib: bool,
    pub has_bz2: bool,
    pub readonly_orig: bool,
    pub require_hash_orig: bool,
    pub intercepted: bool,
    pub request_init: bool,
    pub require_hash: bool,
    pub request_done: bool,
    pub request_ends: bool,
    pub orig_fopen: ZifHandler,
    pub orig_file_get_contents: ZifHandler,
    pub orig_is_file: ZifHandler,
    pub orig_is_link: ZifHandler,
    pub orig_is_dir: ZifHandler,
    pub orig_opendir: ZifHandler,
    pub orig_file_exists: ZifHandler,
    pub orig_fileperms: ZifHandler,
    pub orig_fileinode: ZifHandler,
    pub orig_filesize: ZifHandler,
    pub orig_fileowner: ZifHandler,
    pub orig_filegroup: ZifHandler,
    pub orig_fileatime: ZifHandler,
    pub orig_filemtime: ZifHandler,
    pub orig_filectime: ZifHandler,
    pub orig_filetype: ZifHandler,
    pub orig_is_writable: ZifHandler,
    pub orig_is_readable: ZifHandler,
    pub orig_is_executable: ZifHandler,
    pub orig_lstat: ZifHandler,
    pub orig_readfile: ZifHandler,
    pub orig_stat: ZifHandler,
    pub cwd: *mut core::ffi::c_char,
    pub cwd_len: u32,
    pub cwd_init: bool,
    pub openssl_privatekey: *mut Str,
    pub last_phar_name: *mut core::ffi::c_char,
    pub last_phar_name_len: u32,
    pub last_alias: *mut core::ffi::c_char,
    pub last_alias_len: u32,
    pub last_phar: *mut PharArchiveData,
    pub mime_types: Hash,
}
impl<Str, Hash: Copy, PharEntryFp, ZifHandler: Copy, PharArchiveData> Copy for ZendPharGlobals<Str, Hash, PharEntryFp, ZifHandler, PharArchiveData> {}
impl<Str, Hash: Copy, PharEntryFp, ZifHandler: Copy, PharArchiveData> Clone for ZendPharGlobals<Str, Hash, PharEntryFp, ZifHandler, PharArchiveData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_entry_info (shared layout, round 81).
#[repr(C)]
pub struct PharEntryInfo<Str, PharMetadataTracker, PharFpType, PhpStream, PharArchiveData> {
    pub uncompressed_filesize: u32,
    pub timestamp: u32,
    pub compressed_filesize: u32,
    pub crc32: u32,
    pub flags: u32,
    pub old_flags: u32,
    pub metadata_tracker: PharMetadataTracker,
    pub filename: *mut Str,
    pub fp_type: PharFpType,
    pub offset_abs: i64,
    pub offset: i64,
    pub header_offset: i64,
    pub fp: *mut PhpStream,
    pub cfp: *mut PhpStream,
    pub fp_refcount: core::ffi::c_int,
    pub fileinfo_lock_count: core::ffi::c_uint,
    pub tmp: *mut core::ffi::c_char,
    pub phar: *mut PharArchiveData,
    pub link: *mut core::ffi::c_char,
    pub tar_type: core::ffi::c_char,
    pub manifest_pos: u32,
    pub inode: core::ffi::c_ushort,
    pub is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 4],
}
impl<Str, PharMetadataTracker: Copy, PharFpType: Copy, PhpStream, PharArchiveData> Copy for PharEntryInfo<Str, PharMetadataTracker, PharFpType, PhpStream, PharArchiveData> {}
impl<Str, PharMetadataTracker: Copy, PharFpType: Copy, PhpStream, PharArchiveData> Clone for PharEntryInfo<Str, PharMetadataTracker, PharFpType, PhpStream, PharArchiveData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_mysqlnd_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendMysqlndGlobals<MysqlndDebug> {
    pub debug: *mut core::ffi::c_char,
    pub trace_alloc_settings: *mut core::ffi::c_char,
    pub dbg: *mut MysqlndDebug,
    pub trace_alloc: *mut MysqlndDebug,
    pub net_cmd_buffer_size: i64,
    pub net_read_buffer_size: i64,
    pub log_mask: i64,
    pub net_read_timeout: i64,
    pub mempool_default_size: i64,
    pub sha256_server_public_key: *mut core::ffi::c_char,
    pub collect_statistics: bool,
    pub collect_memory_statistics: bool,
}
impl<MysqlndDebug> Copy for ZendMysqlndGlobals<MysqlndDebug> {}
impl<MysqlndDebug> Clone for ZendMysqlndGlobals<MysqlndDebug> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_base_t (shared layout, round 81).
#[repr(C)]
pub struct PhpEventBase<Hash, EventBase, ZendObject> {
    pub base: *mut EventBase,
    pub deferred: *mut EventBase,
    pub bound_events: core::ffi::c_uint,
    pub internal: bool,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, EventBase, ZendObject: Copy> Copy for PhpEventBase<Hash, EventBase, ZendObject> {}
impl<Hash: Copy, EventBase, ZendObject: Copy> Clone for PhpEventBase<Hash, EventBase, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// PHP_MD5_CTX (shared layout, round 81).
#[repr(C)]
pub struct PhpMd5Ctx {
    pub lo: u32,
    pub hi: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub buffer: [core::ffi::c_uchar; 64],
    pub block: [u32; 16],
}
impl Copy for PhpMd5Ctx {}
impl Clone for PhpMd5Ctx {
    fn clone(&self) -> Self {
        *self
    }
}

/// _cwd_state (shared layout, round 81).
#[repr(C)]
pub struct CwdState {
    pub cwd: *mut core::ffi::c_char,
    pub cwd_length: usize,
}
impl Copy for CwdState {}
impl Clone for CwdState {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_php_scanner_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendPhpScannerGlobals<ZendFileHandle, ZendStack, ZendPtrStack, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent> {
    pub yy_in: *mut ZendFileHandle,
    pub yy_out: *mut ZendFileHandle,
    pub yy_leng: core::ffi::c_uint,
    pub yy_start: *mut core::ffi::c_uchar,
    pub yy_text: *mut core::ffi::c_uchar,
    pub yy_cursor: *mut core::ffi::c_uchar,
    pub yy_marker: *mut core::ffi::c_uchar,
    pub yy_limit: *mut core::ffi::c_uchar,
    pub yy_state: core::ffi::c_int,
    pub state_stack: ZendStack,
    pub heredoc_label_stack: ZendPtrStack,
    pub nest_location_stack: ZendStack,
    pub heredoc_scan_ahead: bool,
    pub heredoc_indentation: core::ffi::c_int,
    pub heredoc_indentation_uses_spaces: bool,
    pub script_org: *mut core::ffi::c_uchar,
    pub script_org_size: usize,
    pub script_filtered: *mut core::ffi::c_uchar,
    pub script_filtered_size: usize,
    pub input_filter: ZendEncodingFilter,
    pub output_filter: ZendEncodingFilter,
    pub script_encoding: *const ZendEncoding,
    pub scanned_string_len: core::ffi::c_int,
    pub on_event: OptRustFn6<ZendPhpScannerEvent, core::ffi::c_int, core::ffi::c_int, *const core::ffi::c_char, usize, *mut core::ffi::c_void, ()>,
    pub on_event_context: *mut core::ffi::c_void,
}
impl<ZendFileHandle, ZendStack: Copy, ZendPtrStack: Copy, ZendEncodingFilter: Copy, ZendEncoding, ZendPhpScannerEvent> Copy for ZendPhpScannerGlobals<ZendFileHandle, ZendStack, ZendPtrStack, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent> {}
impl<ZendFileHandle, ZendStack: Copy, ZendPtrStack: Copy, ZendEncodingFilter: Copy, ZendEncoding, ZendPhpScannerEvent> Clone for ZendPhpScannerGlobals<ZendFileHandle, ZendStack, ZendPtrStack, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ast_list (shared layout, round 81).
#[repr(C)]
pub struct ZendAstList<ZendAstKind, ZendAstAttr, ZendAst> {
    pub kind: ZendAstKind,
    pub attr: ZendAstAttr,
    pub lineno: u32,
    pub children: u32,
    pub child: [*mut ZendAst; 1],
}
impl<ZendAstKind: Copy, ZendAstAttr: Copy, ZendAst> Copy for ZendAstList<ZendAstKind, ZendAstAttr, ZendAst> {}
impl<ZendAstKind: Copy, ZendAstAttr: Copy, ZendAst> Clone for ZendAstList<ZendAstKind, ZendAstAttr, ZendAst> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_netstream_data_t (shared layout, round 81).
#[repr(C)]
pub struct PhpNetstreamData<PhpSocket, Timeval> {
    pub socket: PhpSocket,
    pub is_blocked: bool,
    pub timeout_event: bool,
    pub timeout: Timeval,
    pub ownsize: usize,
}
impl<PhpSocket: Copy, Timeval: Copy> Copy for PhpNetstreamData<PhpSocket, Timeval> {}
impl<PhpSocket: Copy, Timeval: Copy> Clone for PhpNetstreamData<PhpSocket, Timeval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// sapi_header_line (shared layout, round 81).
#[repr(C)]
pub struct SapiHeaderLine<Un> {
    pub line: *const core::ffi::c_char,
    pub line_len: usize,
    pub c2rust_unnamed: Un,
}
impl<Un: Copy> Copy for SapiHeaderLine<Un> {}
impl<Un: Copy> Clone for SapiHeaderLine<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// passwd (shared layout, round 81).
#[repr(C)]
pub struct Passwd<Uid, Gid> {
    pub pw_name: *mut core::ffi::c_char,
    pub pw_passwd: *mut core::ffi::c_char,
    pub pw_uid: Uid,
    pub pw_gid: Gid,
    pub pw_gecos: *mut core::ffi::c_char,
    pub pw_dir: *mut core::ffi::c_char,
    pub pw_shell: *mut core::ffi::c_char,
}
impl<Uid: Copy, Gid: Copy> Copy for Passwd<Uid, Gid> {}
impl<Uid: Copy, Gid: Copy> Clone for Passwd<Uid, Gid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_uri (shared layout, round 81).
#[repr(C)]
pub struct PhpUri<Str> {
    pub scheme: *mut Str,
    pub user: *mut Str,
    pub password: *mut Str,
    pub host: *mut Str,
    pub port: i64,
    pub path: *mut Str,
    pub query: *mut Str,
    pub fragment: *mut Str,
}
impl<Str> Copy for PhpUri<Str> {}
impl<Str> Clone for PhpUri<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_socket (shared layout, round 81).
#[repr(C)]
pub struct PhpSocket<Zv, BsdSocket, ZendObject> {
    pub bsd_socket: BsdSocket,
    pub type_0: core::ffi::c_int,
    pub error: core::ffi::c_int,
    pub blocking: core::ffi::c_int,
    pub zstream: Zv,
    pub std: ZendObject,
}
impl<Zv: Copy, BsdSocket: Copy, ZendObject: Copy> Copy for PhpSocket<Zv, BsdSocket, ZendObject> {}
impl<Zv: Copy, BsdSocket: Copy, ZendObject: Copy> Clone for PhpSocket<Zv, BsdSocket, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _mysqli_object (shared layout, round 81).
#[repr(C)]
pub struct MysqliObject<Hash, ZendObject> {
    pub ptr: *mut core::ffi::c_void,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, ZendObject: Copy> Copy for MysqliObject<Hash, ZendObject> {}
impl<Hash: Copy, ZendObject: Copy> Clone for MysqliObject<Hash, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_mysqli_globals (shared layout, round 81).
#[repr(C)]
pub struct ZendMysqliGlobals {
    pub num_links: i64,
    pub max_links: i64,
    pub num_active_persistent: i64,
    pub num_inactive_persistent: i64,
    pub max_persistent: i64,
    pub allow_persistent: bool,
    pub default_port: u64,
    pub default_host: *mut core::ffi::c_char,
    pub default_user: *mut core::ffi::c_char,
    pub default_pw: *mut core::ffi::c_char,
    pub default_socket: *mut core::ffi::c_char,
    pub allow_local_infile: bool,
    pub local_infile_directory: *mut core::ffi::c_char,
    pub error_no: i64,
    pub error_msg: *mut core::ffi::c_char,
    pub report_mode: i64,
    pub rollback_on_cached_plink: bool,
}
impl Copy for ZendMysqliGlobals {}
impl Clone for ZendMysqliGlobals {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_dbh_object_t (shared layout, round 81).
#[repr(C)]
pub struct PdoDbhObject<PdoDbh, ZendObject> {
    pub inner: *mut PdoDbh,
    pub std: ZendObject,
}
impl<PdoDbh, ZendObject: Copy> Copy for PdoDbhObject<PdoDbh, ZendObject> {}
impl<PdoDbh, ZendObject: Copy> Clone for PdoDbhObject<PdoDbh, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H, S, M> PharArchiveData<H, S, M> {
    pub fn is_temporary_alias(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 0) & 1) as u32
    }
    pub const fn set_is_temporary_alias(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 1) & 1) as u32
    }
    pub const fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_writeable(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 2) & 1) as u32
    }
    pub const fn set_is_writeable(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_brandnew(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 3) & 1) as u32
    }
    pub const fn set_is_brandnew(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn donotflush(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 4) & 1) as u32
    }
    pub const fn set_donotflush(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 5) & 1) as u32
    }
    pub const fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 6) & 1) as u32
    }
    pub const fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_data(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 7) & 1) as u32
    }
    pub const fn set_is_data(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 8) & 1) as u32
    }
    pub const fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
}

impl<A, B, C, D, E> PharEntryInfo<A, B, C, D, E> {
    pub fn is_crc_checked(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 0) & 1) as u32
    }
    pub const fn set_is_crc_checked(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 1) & 1) as u32
    }
    pub const fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_deleted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 2) & 1) as u32
    }
    pub const fn set_is_deleted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 3) & 1) as u32
    }
    pub const fn set_is_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_mounted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 4) & 1) as u32
    }
    pub const fn set_is_mounted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_temp_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 5) & 1) as u32
    }
    pub const fn set_is_temp_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 6) & 1) as u32
    }
    pub const fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 7) & 1) as u32
    }
    pub const fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 8) & 1) as u32
    }
    pub const fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
}

/// RedisHello (shared layout, round 83).
#[repr(C)]
pub struct Redishello<Str> {
    pub server: *mut Str,
    pub version: *mut Str,
}
impl<Str> Copy for Redishello<Str> {}
impl<Str> Clone for Redishello<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// RedisSock (shared layout, round 83).
#[repr(C)]
pub struct Redissock<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {
    pub type_0: Redissocktype,
    pub stream: *mut PhpStream,
    pub host: *mut Str,
    pub port: core::ffi::c_int,
    pub user: *mut Str,
    pub pass: *mut Str,
    pub context: *mut Hash,
    pub timeout: core::ffi::c_double,
    pub read_timeout: core::ffi::c_double,
    pub retry_interval: core::ffi::c_long,
    pub max_retries: core::ffi::c_int,
    pub backoff: Redisbackoff,
    pub status: RedisSockStatus,
    pub persistent: bool,
    pub watching: bool,
    pub persistent_id: *mut Str,
    pub subs: [*mut Hash; 3],
    pub serializer: RedisSerializer,
    pub pack_ignore_numbers: bool,
    pub compression: core::ffi::c_int,
    pub compression_level: core::ffi::c_int,
    pub dbNumber: core::ffi::c_long,
    pub prefix: *mut Str,
    pub hello: Redishello,
    pub mode: core::ffi::c_short,
    pub reply_callback: *mut FoldItem,
    pub reply_callback_count: usize,
    pub reply_callback_capacity: usize,
    pub pipeline_cmd: SmartString,
    pub err: *mut Str,
    pub scan: core::ffi::c_int,
    pub readonly: bool,
    pub reply_literal: bool,
    pub null_mbulk_as_null: bool,
    pub tcp_keepalive: bool,
    pub txBytes: usize,
    pub rxBytes: usize,
    pub flags: u8,
}
impl<Str, Hash: Copy, Redissocktype: Copy, PhpStream, Redisbackoff: Copy, RedisSockStatus: Copy, RedisSerializer: Copy, Redishello: Copy, FoldItem, SmartString: Copy> Copy for Redissock<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {}
impl<Str, Hash: Copy, Redissocktype: Copy, PhpStream, Redisbackoff: Copy, RedisSockStatus: Copy, RedisSerializer: Copy, Redishello: Copy, FoldItem, SmartString: Copy> Clone for Redissock<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fold_item (shared layout, round 83).
#[repr(C)]
pub struct FoldItem<Failableresultcallback, Rediscmdctx> {
    pub fun: Failableresultcallback,
    pub ctx: Rediscmdctx,
    pub flags: u8,
}
impl<Failableresultcallback: Copy, Rediscmdctx: Copy> Copy for FoldItem<Failableresultcallback, Rediscmdctx> {}
impl<Failableresultcallback: Copy, Rediscmdctx: Copy> Clone for FoldItem<Failableresultcallback, Rediscmdctx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// RedisCmdCtx (shared layout, round 83).
#[repr(C)]
pub struct Rediscmdctx<Un, Rediscmdctxdtor> {
    pub c2rust_unnamed: Un,
    pub dtor: Option<Rediscmdctxdtor>,
}
impl<Un: Copy, Rediscmdctxdtor: Copy> Copy for Rediscmdctx<Un, Rediscmdctxdtor> {}
impl<Un: Copy, Rediscmdctxdtor: Copy> Clone for Rediscmdctx<Un, Rediscmdctxdtor> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pollfd (shared layout, round 83).
#[repr(C)]
pub struct Pollfd {
    pub fd: core::ffi::c_int,
    pub events: core::ffi::c_short,
    pub revents: core::ffi::c_short,
}
impl Copy for Pollfd {}
impl Clone for Pollfd {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_scoreboard_proc_s (shared layout, round 83).
#[repr(C)]
pub struct FpmScoreboardProcS<Un, Time, Pid, FpmRequestStageE, Timeval, Tms> {
    pub c2rust_unnamed: Un,
    pub used: core::ffi::c_int,
    pub start_epoch: Time,
    pub pid: Pid,
    pub requests: core::ffi::c_ulong,
    pub request_stage: FpmRequestStageE,
    pub accepted: Timeval,
    pub duration: Timeval,
    pub accepted_epoch: Time,
    pub tv: Timeval,
    pub request_uri: [core::ffi::c_char; 512],
    pub query_string: [core::ffi::c_char; 2048],
    pub request_method: [core::ffi::c_char; 16],
    pub content_length: usize,
    pub script_filename: [core::ffi::c_char; 512],
    pub auth_user: [core::ffi::c_char; 32],
    pub cpu_accepted: Tms,
    pub cpu_duration: Timeval,
    pub last_request_cpu: Tms,
    pub last_request_cpu_duration: Timeval,
    pub memory: usize,
}
impl<Un: Copy, Time: Copy, Pid: Copy, FpmRequestStageE: Copy, Timeval: Copy, Tms: Copy> Copy for FpmScoreboardProcS<Un, Time, Pid, FpmRequestStageE, Timeval, Tms> {}
impl<Un: Copy, Time: Copy, Pid: Copy, FpmRequestStageE: Copy, Timeval: Copy, Tms: Copy> Clone for FpmScoreboardProcS<Un, Time, Pid, FpmRequestStageE, Timeval, Tms> {
    fn clone(&self) -> Self {
        *self
    }
}

/// buffer (shared layout, round 83).
#[repr(C)]
pub struct Buffer<ZendStat, ZendOff> {
    pub fd: core::ffi::c_int,
    pub st: ZendStat,
    pub fbuf: *const core::ffi::c_void,
    pub flen: usize,
    pub eoff: ZendOff,
    pub ebuf: *mut core::ffi::c_void,
    pub elen: usize,
}
impl<ZendStat: Copy, ZendOff: Copy> Copy for Buffer<ZendStat, ZendOff> {}
impl<ZendStat: Copy, ZendOff: Copy> Clone for Buffer<ZendStat, ZendOff> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_accel_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendAccelGlobals<Str, Hash, ZendAccelDirectives, Time, ZendPersistentScript, ZendOp> {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: ZendAccelDirectives,
    pub cwd: *mut Str,
    pub include_path: *mut Str,
    pub include_path_key: [core::ffi::c_char; 32],
    pub cwd_key: [core::ffi::c_char; 32],
    pub include_path_key_len: core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: core::ffi::c_int,
    pub request_time: Time,
    pub last_restart_time: Time,
    pub xlat_table: Hash,
    pub root_hash: u64,
    pub preloaded_internal_run_time_cache: *mut core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: usize,
    pub preloading: bool,
    pub mem: *mut core::ffi::c_void,
    pub current_persistent_script: *mut ZendPersistentScript,
    pub cache_opline: *const ZendOp,
    pub cache_persistent_script: *mut ZendPersistentScript,
    pub key: *mut Str,
    pub pending_ce_cache: *mut Hash,
}
impl<Str, Hash: Copy, ZendAccelDirectives: Copy, Time: Copy, ZendPersistentScript, ZendOp> Copy for ZendAccelGlobals<Str, Hash, ZendAccelDirectives, Time, ZendPersistentScript, ZendOp> {}
impl<Str, Hash: Copy, ZendAccelDirectives: Copy, Time: Copy, ZendPersistentScript, ZendOp> Clone for ZendAccelGlobals<Str, Hash, ZendAccelDirectives, Time, ZendPersistentScript, ZendOp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_persistent_script (shared layout, round 83).
#[repr(C)]
pub struct ZendPersistentScript<ZendScript, AccelTime, ZendErrorInfo, ZendEarlyBinding, ZendPersistentScriptDynamicMembers> {
    pub script: ZendScript,
    pub compiler_halt_offset: i64,
    pub ping_auto_globals_mask: core::ffi::c_int,
    pub timestamp: AccelTime,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: u32,
    pub num_early_bindings: u32,
    pub warnings: *mut *mut ZendErrorInfo,
    pub early_bindings: *mut ZendEarlyBinding,
    pub mem: *mut core::ffi::c_void,
    pub size: usize,
    pub dynamic_members: ZendPersistentScriptDynamicMembers,
}
impl<ZendScript: Copy, AccelTime: Copy, ZendErrorInfo, ZendEarlyBinding, ZendPersistentScriptDynamicMembers: Copy> Copy for ZendPersistentScript<ZendScript, AccelTime, ZendErrorInfo, ZendEarlyBinding, ZendPersistentScriptDynamicMembers> {}
impl<ZendScript: Copy, AccelTime: Copy, ZendErrorInfo, ZendEarlyBinding, ZendPersistentScriptDynamicMembers: Copy> Clone for ZendPersistentScript<ZendScript, AccelTime, ZendErrorInfo, ZendEarlyBinding, ZendPersistentScriptDynamicMembers> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_persistent_script_dynamic_members (shared layout, round 83).
#[repr(C)]
pub struct ZendPersistentScriptDynamicMembers<Time> {
    pub last_used: Time,
    pub hits: u64,
    pub memory_consumption: core::ffi::c_uint,
    pub revalidate: Time,
}
impl<Time: Copy> Copy for ZendPersistentScriptDynamicMembers<Time> {}
impl<Time: Copy> Clone for ZendPersistentScriptDynamicMembers<Time> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_early_binding (shared layout, round 83).
#[repr(C)]
pub struct ZendEarlyBinding<Str> {
    pub lcname: *mut Str,
    pub rtd_key: *mut Str,
    pub lc_parent_name: *mut Str,
    pub cache_slot: u32,
}
impl<Str> Copy for ZendEarlyBinding<Str> {}
impl<Str> Clone for ZendEarlyBinding<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_accel_directives (shared layout, round 83).
#[repr(C)]
pub struct ZendAccelDirectives {
    pub memory_consumption: i64,
    pub max_accelerated_files: i64,
    pub max_wasted_percentage: core::ffi::c_double,
    pub user_blacklist_filename: *mut core::ffi::c_char,
    pub force_restart_timeout: i64,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: u64,
    pub file_update_protection: u64,
    pub error_log: *mut core::ffi::c_char,
    pub memory_model: *mut core::ffi::c_char,
    pub log_verbosity_level: i64,
    pub optimization_level: i64,
    pub opt_debug_level: i64,
    pub max_file_size: i64,
    pub interned_strings_buffer: i64,
    pub restrict_api: *mut core::ffi::c_char,
    pub lockfile_path: *mut core::ffi::c_char,
    pub file_cache: *mut core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut core::ffi::c_char,
    pub preload_user: *mut core::ffi::c_char,
}
impl Copy for ZendAccelDirectives {}
impl Clone for ZendAccelDirectives {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_arg (shared layout, round 83).
#[repr(C)]
pub struct XdebugArg {
    pub c: core::ffi::c_int,
    pub args: *mut *mut core::ffi::c_char,
}
impl Copy for XdebugArg {}
impl Clone for XdebugArg {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_x25 (shared layout, round 83).
#[repr(C)]
pub struct SockaddrX25 {
    _private: [u8; 0],
}
impl Copy for SockaddrX25 {}
impl Clone for SockaddrX25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_ns (shared layout, round 83).
#[repr(C)]
pub struct SockaddrNs {
    _private: [u8; 0],
}
impl Copy for SockaddrNs {}
impl Clone for SockaddrNs {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_iso (shared layout, round 83).
#[repr(C)]
pub struct SockaddrIso {
    _private: [u8; 0],
}
impl Copy for SockaddrIso {}
impl Clone for SockaddrIso {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_ipx (shared layout, round 83).
#[repr(C)]
pub struct SockaddrIpx {
    _private: [u8; 0],
}
impl Copy for SockaddrIpx {}
impl Clone for SockaddrIpx {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_inarp (shared layout, round 83).
#[repr(C)]
pub struct SockaddrInarp {
    _private: [u8; 0],
}
impl Copy for SockaddrInarp {}
impl Clone for SockaddrInarp {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_eon (shared layout, round 83).
#[repr(C)]
pub struct SockaddrEon {
    _private: [u8; 0],
}
impl Copy for SockaddrEon {}
impl Clone for SockaddrEon {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_dl (shared layout, round 83).
#[repr(C)]
pub struct SockaddrDl {
    _private: [u8; 0],
}
impl Copy for SockaddrDl {}
impl Clone for SockaddrDl {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_ax25 (shared layout, round 83).
#[repr(C)]
pub struct SockaddrAx25 {
    _private: [u8; 0],
}
impl Copy for SockaddrAx25 {}
impl Clone for SockaddrAx25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// sockaddr_at (shared layout, round 83).
#[repr(C)]
pub struct SockaddrAt {
    _private: [u8; 0],
}
impl Copy for SockaddrAt {}
impl Clone for SockaddrAt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_command_t (shared layout, round 83).
#[repr(C)]
pub struct PhpdbgCommand<PhpdbgCommandHandler> {
    pub name: *const core::ffi::c_char,
    pub name_len: usize,
    pub tip: *const core::ffi::c_char,
    pub tip_len: usize,
    pub alias: core::ffi::c_char,
    pub handler: PhpdbgCommandHandler,
    pub subs: *const Self,
    pub args: *mut core::ffi::c_char,
    pub parent: *const Self,
    pub flags: bool,
}
impl<PhpdbgCommandHandler: Copy> Copy for PhpdbgCommand<PhpdbgCommandHandler> {}
impl<PhpdbgCommandHandler: Copy> Clone for PhpdbgCommand<PhpdbgCommandHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// ssl_st (shared layout, round 83).
#[repr(C)]
pub struct SslSt {
    _private: [u8; 0],
}
impl Copy for SslSt {}
impl Clone for SslSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_debug (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndDebug<Hash, PhpStream, ZendStack, StMysqlndDebugMethods> {
    pub stream: *mut PhpStream,
    pub flags: core::ffi::c_uint,
    pub nest_level_limit: core::ffi::c_uint,
    pub pid: core::ffi::c_int,
    pub file_name: *mut core::ffi::c_char,
    pub call_stack: ZendStack,
    pub call_time_stack: ZendStack,
    pub not_filtered_functions: Hash,
    pub function_profiles: Hash,
    pub m: *mut StMysqlndDebugMethods,
    pub skip_functions: *mut *const core::ffi::c_char,
}
impl<Hash: Copy, PhpStream, ZendStack: Copy, StMysqlndDebugMethods> Copy for StMysqlndDebug<Hash, PhpStream, ZendStack, StMysqlndDebugMethods> {}
impl<Hash: Copy, PhpStream, ZendStack: Copy, StMysqlndDebugMethods> Clone for StMysqlndDebug<Hash, PhpStream, ZendStack, StMysqlndDebugMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_debug_methods (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndDebugMethods<MysqlndDebug, EnumFuncStatus> {
    pub open: OptRustFn2<*mut MysqlndDebug, bool, EnumFuncStatus>,
    pub set_mode:
        OptRustFn2<*mut MysqlndDebug, *const core::ffi::c_char, ()>,
    pub log: OptRustFn6<*mut MysqlndDebug, core::ffi::c_uint, *const core::ffi::c_char, core::ffi::c_uint, *const core::ffi::c_char, *const core::ffi::c_char, EnumFuncStatus>,
    pub log_va: Option<
        unsafe extern "C" fn(
            *mut MysqlndDebug,
            core::ffi::c_uint,
            *const core::ffi::c_char,
            core::ffi::c_uint,
            *const core::ffi::c_char,
            *const core::ffi::c_char,
            ...
        ) -> EnumFuncStatus,
    >,
    pub func_enter: OptRustFn5<*mut MysqlndDebug, core::ffi::c_uint, *const core::ffi::c_char, *const core::ffi::c_char, core::ffi::c_uint, bool>,
    pub func_leave: OptRustFn4<*mut MysqlndDebug, core::ffi::c_uint, *const core::ffi::c_char, u64, EnumFuncStatus>,
    pub close: OptRustFn1<*mut MysqlndDebug, EnumFuncStatus>,
    pub free_handle: OptRustFn1<*mut MysqlndDebug, EnumFuncStatus>,
}
impl<MysqlndDebug, EnumFuncStatus> Copy for StMysqlndDebugMethods<MysqlndDebug, EnumFuncStatus> {}
impl<MysqlndDebug, EnumFuncStatus> Clone for StMysqlndDebugMethods<MysqlndDebug, EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_callback_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventCallback<Zv, ZendFcallInfoCache> {
    pub func_name: Zv,
    pub fci_cache: ZendFcallInfoCache,
}
impl<Zv: Copy, ZendFcallInfoCache: Copy> Copy for PhpEventCallback<Zv, ZendFcallInfoCache> {}
impl<Zv: Copy, ZendFcallInfoCache: Copy> Clone for PhpEventCallback<Zv, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// event_base (shared layout, round 83).
#[repr(C)]
pub struct EventBase {
    _private: [u8; 0],
}
impl Copy for EventBase {}
impl Clone for EventBase {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_glob_t (shared layout, round 83).
#[repr(C)]
pub struct PhpGlob<ZendStat, Dirent> {
    pub gl_pathc: usize,
    pub gl_matchc: usize,
    pub gl_offs: usize,
    pub gl_flags: core::ffi::c_int,
    pub gl_pathv: *mut *mut core::ffi::c_char,
    pub gl_statv: *mut *mut ZendStat,
    pub gl_errfunc: OptRustFn2<*const core::ffi::c_char, core::ffi::c_int, core::ffi::c_int>,
    pub gl_closedir: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub gl_readdir: OptRustFn1<*mut core::ffi::c_void, *mut Dirent>,
    pub gl_opendir: OptRustFn1<*const core::ffi::c_char, *mut core::ffi::c_void>,
    pub gl_lstat: OptRustFn2<*const core::ffi::c_char, *mut ZendStat, core::ffi::c_int>,
    pub gl_stat: OptRustFn2<*const core::ffi::c_char, *mut ZendStat, core::ffi::c_int>,
}
impl<ZendStat, Dirent> Copy for PhpGlob<ZendStat, Dirent> {}
impl<ZendStat, Dirent> Clone for PhpGlob<ZendStat, Dirent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pcre2_real_match_context_8 (shared layout, round 83).
#[repr(C)]
pub struct Pcre2RealMatchContext8 {
    _private: [u8; 0],
}
impl Copy for Pcre2RealMatchContext8 {}
impl Clone for Pcre2RealMatchContext8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// pcre2_real_code_8 (shared layout, round 83).
#[repr(C)]
pub struct Pcre2RealCode8 {
    _private: [u8; 0],
}
impl Copy for Pcre2RealCode8 {}
impl Clone for Pcre2RealCode8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// pcre2_real_match_data_8 (shared layout, round 83).
#[repr(C)]
pub struct Pcre2RealMatchData8 {
    _private: [u8; 0],
}
impl Copy for Pcre2RealMatchData8 {}
impl Clone for Pcre2RealMatchData8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_shared_segment (shared layout, round 83).
#[repr(C)]
pub struct ZendSharedSegment {
    pub size: usize,
    pub end: usize,
    pub pos: usize,
    pub p: *mut core::ffi::c_void,
}
impl Copy for ZendSharedSegment {}
impl Clone for ZendSharedSegment {
    fn clone(&self) -> Self {
        *self
    }
}

/// utimbuf (shared layout, round 83).
#[repr(C)]
pub struct Utimbuf<Time> {
    pub actime: Time,
    pub modtime: Time,
}
impl<Time: Copy> Copy for Utimbuf<Time> {}
impl<Time: Copy> Clone for Utimbuf<Time> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_error_message (shared layout, round 83).
#[repr(C)]
pub struct TimelibErrorMessage {
    pub error_code: core::ffi::c_int,
    pub position: core::ffi::c_int,
    pub character: core::ffi::c_char,
    pub message: *mut core::ffi::c_char,
}
impl Copy for TimelibErrorMessage {}
impl Clone for TimelibErrorMessage {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_error_container (shared layout, round 83).
#[repr(C)]
pub struct TimelibErrorContainer<TimelibErrorMessage> {
    pub error_messages: *mut TimelibErrorMessage,
    pub warning_messages: *mut TimelibErrorMessage,
    pub error_count: core::ffi::c_int,
    pub warning_count: core::ffi::c_int,
}
impl<TimelibErrorMessage> Copy for TimelibErrorContainer<TimelibErrorMessage> {}
impl<TimelibErrorMessage> Clone for TimelibErrorContainer<TimelibErrorMessage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// intl_error (shared layout, round 83).
#[repr(C)]
pub struct IntlError<Str, Uerrorcode> {
    pub custom_error_message: *mut Str,
    pub code: Uerrorcode,
}
impl<Str, Uerrorcode: Copy> Copy for IntlError<Str, Uerrorcode> {}
impl<Str, Uerrorcode: Copy> Clone for IntlError<Str, Uerrorcode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_url (shared layout, round 83).
#[repr(C)]
pub struct PhpUrl<Str> {
    pub scheme: *mut Str,
    pub user: *mut Str,
    pub pass: *mut Str,
    pub host: *mut Str,
    pub port: core::ffi::c_ushort,
    pub path: *mut Str,
    pub query: *mut Str,
    pub fragment: *mut Str,
}
impl<Str> Copy for PhpUrl<Str> {}
impl<Str> Clone for PhpUrl<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fd_set (shared layout, round 83).
#[repr(C)]
pub struct FdSet<FdMask> {
    pub fds_bits: [FdMask; 16],
}
impl<FdMask: Copy> Copy for FdSet<FdMask> {}
impl<FdMask: Copy> Clone for FdSet<FdMask> {
    fn clone(&self) -> Self {
        *self
    }
}

/// ipc_perm (shared layout, round 83).
#[repr(C)]
pub struct IpcPerm<Key, Uid, Gid, Mode, SyscallUlong> {
    pub __key: Key,
    pub uid: Uid,
    pub gid: Gid,
    pub cuid: Uid,
    pub cgid: Gid,
    pub mode: Mode,
    pub __seq: core::ffi::c_ushort,
    pub __pad2: core::ffi::c_ushort,
    pub __glibc_reserved1: SyscallUlong,
    pub __glibc_reserved2: SyscallUlong,
}
impl<Key: Copy, Uid: Copy, Gid: Copy, Mode: Copy, SyscallUlong: Copy> Copy for IpcPerm<Key, Uid, Gid, Mode, SyscallUlong> {}
impl<Key: Copy, Uid: Copy, Gid: Copy, Mode: Copy, SyscallUlong: Copy> Clone for IpcPerm<Key, Uid, Gid, Mode, SyscallUlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _apc_sma_t (shared layout, round 83).
#[repr(C)]
pub struct ApcSma<ApcSmaExpungeF> {
    pub initialized: bool,
    pub expunge: ApcSmaExpungeF,
    pub data: *mut *mut core::ffi::c_void,
    pub size: usize,
    pub max_alloc_size: usize,
    pub shmaddr: *mut core::ffi::c_void,
}
impl<ApcSmaExpungeF: Copy> Copy for ApcSma<ApcSmaExpungeF> {}
impl<ApcSmaExpungeF: Copy> Clone for ApcSma<ApcSmaExpungeF> {
    fn clone(&self) -> Self {
        *self
    }
}

/// apc_serializer_t (shared layout, round 83).
#[repr(C)]
pub struct ApcSerializer<ApcSerialize, ApcUnserialize> {
    pub name: *const core::ffi::c_char,
    pub serialize: ApcSerialize,
    pub unserialize: ApcUnserialize,
    pub config: *mut core::ffi::c_void,
}
impl<ApcSerialize: Copy, ApcUnserialize: Copy> Copy for ApcSerializer<ApcSerialize, ApcUnserialize> {}
impl<ApcSerialize: Copy, ApcUnserialize: Copy> Clone for ApcSerializer<ApcSerialize, ApcUnserialize> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pcre_cache_entry (shared layout, round 83).
#[repr(C)]
pub struct PcreCacheEntry {
    _private: [u8; 0],
}
impl Copy for PcreCacheEntry {}
impl Clone for PcreCacheEntry {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_event_queue_s (shared layout, round 83).
#[repr(C)]
pub struct FpmEventQueueS<FpmEventS> {
    pub prev: *mut Self,
    pub next: *mut Self,
    pub ev: *mut FpmEventS,
}
impl<FpmEventS> Copy for FpmEventQueueS<FpmEventS> {}
impl<FpmEventS> Clone for FpmEventQueueS<FpmEventS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_event_module_s (shared layout, round 83).
#[repr(C)]
pub struct FpmEventModuleS<FpmEventQueueS, FpmEventS> {
    pub name: *const core::ffi::c_char,
    pub support_edge_trigger: core::ffi::c_int,
    pub init: OptRustFn1<core::ffi::c_int, core::ffi::c_int>,
    pub clean: OptRustFn0<core::ffi::c_int>,
    pub wait: OptRustFn2<*mut FpmEventQueueS, core::ffi::c_ulong, core::ffi::c_int>,
    pub add: OptRustFn1<*mut FpmEventS, core::ffi::c_int>,
    pub remove: OptRustFn1<*mut FpmEventS, core::ffi::c_int>,
}
impl<FpmEventQueueS, FpmEventS> Copy for FpmEventModuleS<FpmEventQueueS, FpmEventS> {}
impl<FpmEventQueueS, FpmEventS> Clone for FpmEventModuleS<FpmEventQueueS, FpmEventS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _PixelWand (shared layout, round 83).
#[repr(C)]
pub struct Pixelwand {
    _private: [u8; 0],
}
impl Copy for Pixelwand {}
impl Clone for Pixelwand {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_imagickpixel_object (shared layout, round 83).
#[repr(C)]
pub struct PhpImagickpixelObject<Pixelwand, ZendObject> {
    pub pixel_wand: *mut Pixelwand,
    pub initialized_via_iterator: bool,
    pub zo: ZendObject,
}
impl<Pixelwand, ZendObject: Copy> Copy for PhpImagickpixelObject<Pixelwand, ZendObject> {}
impl<Pixelwand, ZendObject: Copy> Clone for PhpImagickpixelObject<Pixelwand, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _MagickWand (shared layout, round 83).
#[repr(C)]
pub struct Magickwand {
    _private: [u8; 0],
}
impl Copy for Magickwand {}
impl Clone for Magickwand {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_imagick_object (shared layout, round 83).
#[repr(C)]
pub struct PhpImagickObject<Magickwand, ZendObject> {
    pub magick_wand: *mut Magickwand,
    pub progress_monitor_name: *mut core::ffi::c_char,
    pub next_out_of_bound: bool,
    pub zo: ZendObject,
}
impl<Magickwand, ZendObject: Copy> Copy for PhpImagickObject<Magickwand, ZendObject> {}
impl<Magickwand, ZendObject: Copy> Clone for PhpImagickObject<Magickwand, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_output_buffer (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputBuffer {
    pub data: *mut core::ffi::c_char,
    pub size: usize,
    pub used: usize,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
impl Copy for PhpOutputBuffer {}
impl Clone for PhpOutputBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_output_context (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputContext<PhpOutputBuffer> {
    pub op: core::ffi::c_int,
    pub in_0: PhpOutputBuffer,
    pub out: PhpOutputBuffer,
}
impl<PhpOutputBuffer: Copy> Copy for PhpOutputContext<PhpOutputBuffer> {}
impl<PhpOutputBuffer: Copy> Clone for PhpOutputContext<PhpOutputBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_output_handler (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputHandler<Un, Str, PhpOutputBuffer> {
    pub name: *mut Str,
    pub flags: core::ffi::c_int,
    pub level: core::ffi::c_int,
    pub size: usize,
    pub buffer: PhpOutputBuffer,
    pub opaq: *mut core::ffi::c_void,
    pub dtor: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub func: Un,
}
impl<Un: Copy, Str, PhpOutputBuffer: Copy> Copy for PhpOutputHandler<Un, Str, PhpOutputBuffer> {}
impl<Un: Copy, Str, PhpOutputBuffer: Copy> Clone for PhpOutputHandler<Un, Str, PhpOutputBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_output_handler_user_func_t (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputHandlerUserFunc<Zv, ZendFcallInfo, ZendFcallInfoCache> {
    pub fci: ZendFcallInfo,
    pub fcc: ZendFcallInfoCache,
    pub zoh: Zv,
}
impl<Zv: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Copy for PhpOutputHandlerUserFunc<Zv, ZendFcallInfo, ZendFcallInfoCache> {}
impl<Zv: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Clone for PhpOutputHandlerUserFunc<Zv, ZendFcallInfo, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_status_state_pcgoneseq128xslrr64 (shared layout, round 83).
#[repr(C)]
pub struct PhpRandomStatusStatePcgoneseq128xslrr64<PhpRandomUint128> {
    pub state: PhpRandomUint128,
}
impl<PhpRandomUint128: Copy> Copy for PhpRandomStatusStatePcgoneseq128xslrr64<PhpRandomUint128> {}
impl<PhpRandomUint128: Copy> Clone for PhpRandomStatusStatePcgoneseq128xslrr64<PhpRandomUint128> {
    fn clone(&self) -> Self {
        *self
    }
}

/// MYSQLI_RESOURCE (shared layout, round 83).
#[repr(C)]
pub struct MysqliResource<MysqliStatus> {
    pub ptr: *mut core::ffi::c_void,
    pub info: *mut core::ffi::c_void,
    pub status: MysqliStatus,
}
impl<MysqliStatus: Copy> Copy for MysqliResource<MysqliStatus> {}
impl<MysqliStatus: Copy> Clone for MysqliResource<MysqliStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_string_table (shared layout, round 83).
#[repr(C)]
pub struct ZendStringTable<Str> {
    pub nTableMask: u32,
    pub nNumOfElements: u32,
    pub start: *mut Str,
    pub top: *mut Str,
    pub end: *mut Str,
    pub saved_top: *mut Str,
}
impl<Str> Copy for ZendStringTable<Str> {}
impl<Str> Clone for ZendStringTable<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_accel_shared_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendAccelSharedGlobals<ZendAccelHash, Time, ZendAccelRestartReason, ZendPersistentScript, ZendStringTable> {
    pub hits: u64,
    pub misses: u64,
    pub blacklist_misses: u64,
    pub oom_restarts: u64,
    pub hash_restarts: u64,
    pub manual_restarts: u64,
    pub hash: ZendAccelHash,
    pub map_ptr_last: usize,
    pub map_ptr_static_last: usize,
    pub start_time: Time,
    pub last_restart_time: Time,
    pub force_restart_time: Time,
    pub accelerator_enabled: bool,
    pub restart_pending: bool,
    pub restart_reason: ZendAccelRestartReason,
    pub cache_status_before_restart: bool,
    pub restart_in_progress: bool,
    pub jit_counters_stopped: bool,
    pub preload_script: *mut ZendPersistentScript,
    pub saved_scripts: *mut *mut ZendPersistentScript,
    pub uninitialized_bucket: [u32; 2],
    pub jit_dirty_func_infos: *mut core::ffi::c_void,
    pub jit_traces: *mut core::ffi::c_void,
    pub jit_exit_groups: *mut *const core::ffi::c_void,
    pub interned_strings: ZendStringTable,
}
impl<ZendAccelHash: Copy, Time: Copy, ZendAccelRestartReason: Copy, ZendPersistentScript, ZendStringTable: Copy> Copy for ZendAccelSharedGlobals<ZendAccelHash, Time, ZendAccelRestartReason, ZendPersistentScript, ZendStringTable> {}
impl<ZendAccelHash: Copy, Time: Copy, ZendAccelRestartReason: Copy, ZendPersistentScript, ZendStringTable: Copy> Clone for ZendAccelSharedGlobals<ZendAccelHash, Time, ZendAccelRestartReason, ZendPersistentScript, ZendStringTable> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_hash_key (shared layout, round 83).
#[repr(C)]
pub struct XdebugHashKey<Un> {
    pub value: Un,
    pub type_0: core::ffi::c_int,
}
impl<Un: Copy> Copy for XdebugHashKey<Un> {}
impl<Un: Copy> Clone for XdebugHashKey<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_hash_element (shared layout, round 83).
#[repr(C)]
pub struct XdebugHashElement<XdebugHashKey> {
    pub ptr: *mut core::ffi::c_void,
    pub key: XdebugHashKey,
}
impl<XdebugHashKey: Copy> Copy for XdebugHashElement<XdebugHashKey> {}
impl<XdebugHashKey: Copy> Clone for XdebugHashElement<XdebugHashKey> {
    fn clone(&self) -> Self {
        *self
    }
}

/// bufferevent (shared layout, round 83).
#[repr(C)]
pub struct Bufferevent {
    _private: [u8; 0],
}
impl Copy for Bufferevent {}
impl Clone for Bufferevent {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_ssl_context_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventSslContext<Hash, SslCtx, ZendObject> {
    pub ctx: *mut SslCtx,
    pub ht: *mut Hash,
    pub allow_self_signed: bool,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, SslCtx, ZendObject: Copy> Copy for PhpEventSslContext<Hash, SslCtx, ZendObject> {}
impl<Hash: Copy, SslCtx, ZendObject: Copy> Clone for PhpEventSslContext<Hash, SslCtx, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed0<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed0<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15<File: Copy, ZendStream: Copy> {
    pub fp: *mut File,
    pub stream: ZendStream,
}
impl<File: Copy, ZendStream: Copy> Copy for C2rustunnamed15<File, ZendStream> {}
impl<File: Copy, ZendStream: Copy> Clone for C2rustunnamed15<File, ZendStream> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed16 {}
impl Clone for C2rustunnamed16 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17<MysqlndStats, MysqlndString> {
    pub values: *mut MysqlndStats,
    pub names: *const MysqlndString,
}
impl<MysqlndStats, MysqlndString> Copy for C2rustunnamed17<MysqlndStats, MysqlndString> {}
impl<MysqlndStats, MysqlndString> Clone for C2rustunnamed17<MysqlndStats, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18 {
    pub si_band: core::ffi::c_long,
    pub si_fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed18 {}
impl Clone for C2rustunnamed18 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed19<Generator> {}
impl<Generator> Clone for C2rustunnamed19<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20<Hash, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed20<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed20<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21 {
    pub _lower: *mut core::ffi::c_void,
    pub _upper: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed21 {}
impl Clone for C2rustunnamed21 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22<Pid, Uid, Clock> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_status: core::ffi::c_int,
    pub si_utime: Clock,
    pub si_stime: Clock,
}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Copy for C2rustunnamed22<Pid, Uid, Clock> {}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Clone for C2rustunnamed22<Pid, Uid, Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisClusterNode (shared layout, round 83).
#[repr(C)]
pub struct Redisclusternode<Hash, Redissock, ZendLlist> {
    pub sock: *mut Redissock,
    pub slot: core::ffi::c_short,
    pub slots: ZendLlist,
    pub slave: core::ffi::c_ushort,
    pub slaves: *mut Hash,
}
impl<Hash: Copy, Redissock, ZendLlist: Copy> Copy for Redisclusternode<Hash, Redissock, ZendLlist> {}
impl<Hash: Copy, Redissock, ZendLlist: Copy> Clone for Redisclusternode<Hash, Redissock, ZendLlist> {
    fn clone(&self) -> Self {
        *self
    }
}

/// clusterFoldItem (shared layout, round 83).
#[repr(C)]
pub struct Clusterfolditem<ClusterCb, Rediscmdctx> {
    pub callback: ClusterCb,
    pub slot: core::ffi::c_ushort,
    pub ctx: Rediscmdctx,
    pub next: *mut Self,
    pub flags: u8,
}
impl<ClusterCb: Copy, Rediscmdctx: Copy> Copy for Clusterfolditem<ClusterCb, Rediscmdctx> {}
impl<ClusterCb: Copy, Rediscmdctx: Copy> Clone for Clusterfolditem<ClusterCb, Rediscmdctx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisCluster (shared layout, round 83).
#[repr(C)]
pub struct Rediscluster<Str, Zv, Hash, Redissock, Redisclusternode, Clusterfolditem, RedisReplyType, ClusterRedirType, ZendObject> {
    pub flags: *mut Redissock,
    pub waitms: core::ffi::c_long,
    pub readonly: core::ffi::c_short,
    pub failover: core::ffi::c_short,
    pub session_key_missing: bool,
    pub seeds: *mut Hash,
    pub master: [*mut Redisclusternode; 16384],
    pub nodes: *mut Hash,
    pub multi_head: *mut Clusterfolditem,
    pub multi_curr: *mut Clusterfolditem,
    pub multi_len: [core::ffi::c_schar; 16384],
    pub multi_resp: Zv,
    pub clusterdown: core::ffi::c_short,
    pub cache_key: *mut Str,
    pub redirections: u64,
    pub err: *mut Str,
    pub cmd_slot: core::ffi::c_ushort,
    pub cmd_sock: *mut Redissock,
    pub subscribed_slot: core::ffi::c_short,
    pub line_reply: [core::ffi::c_char; 1024],
    pub reply_type: RedisReplyType,
    pub reply_len: core::ffi::c_longlong,
    pub redir_type: ClusterRedirType,
    pub redir_host: [core::ffi::c_char; 255],
    pub redir_host_len: core::ffi::c_int,
    pub redir_slot: core::ffi::c_ushort,
    pub redir_port: core::ffi::c_ushort,
    pub std: ZendObject,
}
impl<Str, Zv: Copy, Hash: Copy, Redissock, Redisclusternode, Clusterfolditem, RedisReplyType: Copy, ClusterRedirType: Copy, ZendObject: Copy> Copy for Rediscluster<Str, Zv, Hash, Redissock, Redisclusternode, Clusterfolditem, RedisReplyType, ClusterRedirType, ZendObject> {}
impl<Str, Zv: Copy, Hash: Copy, Redissock, Redisclusternode, Clusterfolditem, RedisReplyType: Copy, ClusterRedirType: Copy, ZendObject: Copy> Clone for Rediscluster<Str, Zv, Hash, Redissock, Redisclusternode, Clusterfolditem, RedisReplyType, ClusterRedirType, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_apcu_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendApcuGlobals<Time> {
    pub enabled: bool,
    pub shm_size: i64,
    pub entries_hint: i64,
    pub gc_ttl: i64,
    pub ttl: i64,
    pub expunge_threshold: core::ffi::c_double,
    pub mmap_file_mask: *mut core::ffi::c_char,
    pub mmap_hugepage_size: i64,
    pub initialized: bool,
    pub enable_cli: bool,
    pub slam_defense: bool,
    pub preload_path: *mut core::ffi::c_char,
    pub coredump_unmap: bool,
    pub use_request_time: bool,
    pub request_time: Time,
    pub serializer_name: *mut core::ffi::c_char,
    pub entry_level: core::ffi::c_uint,
}
impl<Time: Copy> Copy for ZendApcuGlobals<Time> {}
impl<Time: Copy> Clone for ZendApcuGlobals<Time> {
    fn clone(&self) -> Self {
        *self
    }
}

/// __pthread_rwlock_arch_t (shared layout, round 83).
#[repr(C)]
pub struct PthreadRwlockArch {
    pub __readers: core::ffi::c_uint,
    pub __writers: core::ffi::c_uint,
    pub __wrphase_futex: core::ffi::c_uint,
    pub __writers_futex: core::ffi::c_uint,
    pub __pad3: core::ffi::c_uint,
    pub __pad4: core::ffi::c_uint,
    pub __cur_writer: core::ffi::c_int,
    pub __shared: core::ffi::c_int,
    pub __rwelision: core::ffi::c_schar,
    pub __pad1: [core::ffi::c_uchar; 7],
    pub __pad2: core::ffi::c_ulong,
    pub __flags: core::ffi::c_uint,
}
impl Copy for PthreadRwlockArch {}
impl Clone for PthreadRwlockArch {
    fn clone(&self) -> Self {
        *self
    }
}

/// pthread_rwlock_t (shared layout, round 83).
#[repr(C)]
pub union PthreadRwlock<PthreadRwlockArch: Copy> {
    pub __data: PthreadRwlockArch,
    pub __size: [core::ffi::c_char; 56],
    pub __align: core::ffi::c_long,
}
impl<PthreadRwlockArch: Copy> Copy for PthreadRwlock<PthreadRwlockArch> {}
impl<PthreadRwlockArch: Copy> Clone for PthreadRwlock<PthreadRwlockArch> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_global_config_s (shared layout, round 83).
#[repr(C)]
pub struct FpmGlobalConfigS {
    pub pid_file: *mut core::ffi::c_char,
    pub error_log: *mut core::ffi::c_char,
    pub syslog_ident: *mut core::ffi::c_char,
    pub syslog_facility: core::ffi::c_int,
    pub log_level: core::ffi::c_int,
    pub log_limit: core::ffi::c_int,
    pub log_buffering: core::ffi::c_int,
    pub emergency_restart_threshold: core::ffi::c_int,
    pub emergency_restart_interval: core::ffi::c_int,
    pub process_control_timeout: core::ffi::c_int,
    pub process_max: core::ffi::c_int,
    pub process_priority: core::ffi::c_int,
    pub daemonize: core::ffi::c_int,
    pub rlimit_files: core::ffi::c_int,
    pub rlimit_core: core::ffi::c_int,
    pub events_mechanism: *mut core::ffi::c_char,
}
impl Copy for FpmGlobalConfigS {}
impl Clone for FpmGlobalConfigS {
    fn clone(&self) -> Self {
        *self
    }
}

/// addrinfo (shared layout, round 83).
#[repr(C)]
pub struct Addrinfo<Socklen, Sockaddr> {
    pub ai_flags: core::ffi::c_int,
    pub ai_family: core::ffi::c_int,
    pub ai_socktype: core::ffi::c_int,
    pub ai_protocol: core::ffi::c_int,
    pub ai_addrlen: Socklen,
    pub ai_addr: *mut Sockaddr,
    pub ai_canonname: *mut core::ffi::c_char,
    pub ai_next: *mut Self,
}
impl<Socklen: Copy, Sockaddr> Copy for Addrinfo<Socklen, Sockaddr> {}
impl<Socklen: Copy, Sockaddr> Clone for Addrinfo<Socklen, Sockaddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// iovec (shared layout, round 83).
#[repr(C)]
pub struct Iovec {
    pub iov_base: *mut core::ffi::c_void,
    pub iov_len: usize,
}
impl Copy for Iovec {}
impl Clone for Iovec {
    fn clone(&self) -> Self {
        *self
    }
}

/// bio_st (shared layout, round 83).
#[repr(C)]
pub struct BioSt {
    _private: [u8; 0],
}
impl Copy for BioSt {}
impl Clone for BioSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// evp_pkey_st (shared layout, round 83).
#[repr(C)]
pub struct EvpPkeySt {
    _private: [u8; 0],
}
impl Copy for EvpPkeySt {}
impl Clone for EvpPkeySt {
    fn clone(&self) -> Self {
        *self
    }
}

/// x509_st (shared layout, round 83).
#[repr(C)]
pub struct X509St {
    _private: [u8; 0],
}
impl Copy for X509St {}
impl Clone for X509St {
    fn clone(&self) -> Self {
        *self
    }
}

/// _encodeType (shared layout, round 83).
#[repr(C)]
pub struct Encodetype<Str, Sdltypeptr, Soapmappingptr> {
    pub type_0: core::ffi::c_int,
    pub type_str: *mut core::ffi::c_char,
    pub ns: *mut core::ffi::c_char,
    pub clark_notation: *mut Str,
    pub sdl_type: Sdltypeptr,
    pub map: Soapmappingptr,
}
impl<Str, Sdltypeptr: Copy, Soapmappingptr: Copy> Copy for Encodetype<Str, Sdltypeptr, Soapmappingptr> {}
impl<Str, Sdltypeptr: Copy, Soapmappingptr: Copy> Clone for Encodetype<Str, Sdltypeptr, Soapmappingptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _soapMapping (shared layout, round 83).
#[repr(C)]
pub struct Soapmapping<Zv> {
    pub to_xml: Zv,
    pub to_zval: Zv,
}
impl<Zv: Copy> Copy for Soapmapping<Zv> {}
impl<Zv: Copy> Clone for Soapmapping<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlType (shared layout, round 83).
#[repr(C)]
pub struct Sdltype<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {
    pub kind: Sdltypekind,
    pub nillable: core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
    pub namens: *mut core::ffi::c_char,
    pub elements: *mut Hash,
    pub attributes: *mut Hash,
    pub restrictions: Sdlrestrictionsptr,
    pub encode: Encodeptr,
    pub model: Sdlcontentmodelptr,
    pub def: *mut core::ffi::c_char,
    pub fixed: *mut core::ffi::c_char,
    pub ref_0: *mut core::ffi::c_char,
    pub form: Sdlform,
}
impl<Hash: Copy, Sdltypekind: Copy, Sdlrestrictionsptr: Copy, Encodeptr: Copy, Sdlcontentmodelptr: Copy, Sdlform: Copy> Copy for Sdltype<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {}
impl<Hash: Copy, Sdltypekind: Copy, Sdlrestrictionsptr: Copy, Encodeptr: Copy, Sdlcontentmodelptr: Copy, Sdlform: Copy> Clone for Sdltype<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlContentModel (shared layout, round 83).
#[repr(C)]
pub struct Sdlcontentmodel<Un, Sdlcontentkind> {
    pub kind: Sdlcontentkind,
    pub min_occurs: core::ffi::c_int,
    pub max_occurs: core::ffi::c_int,
    pub u: Un,
}
impl<Un: Copy, Sdlcontentkind: Copy> Copy for Sdlcontentmodel<Un, Sdlcontentkind> {}
impl<Un: Copy, Sdlcontentkind: Copy> Clone for Sdlcontentmodel<Un, Sdlcontentkind> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _encode (shared layout, round 83).
#[repr(C)]
pub struct Encode<Zv, Encodetype, Encodetypeptr, Xmlnodeptr> {
    pub details: Encodetype,
    pub to_zval: OptRustFn3<*mut Zv, Encodetypeptr, Xmlnodeptr, *mut Zv>,
    pub to_xml: OptRustFn4<Encodetypeptr, *mut Zv, core::ffi::c_int, Xmlnodeptr, Xmlnodeptr>,
}
impl<Zv: Copy, Encodetype: Copy, Encodetypeptr, Xmlnodeptr> Copy for Encode<Zv, Encodetype, Encodetypeptr, Xmlnodeptr> {}
impl<Zv: Copy, Encodetype: Copy, Encodetypeptr, Xmlnodeptr> Clone for Encode<Zv, Encodetype, Encodetypeptr, Xmlnodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlRestrictions (shared layout, round 83).
#[repr(C)]
pub struct Sdlrestrictions<Hash, Sdlrestrictionintptr, Sdlrestrictioncharptr> {
    pub enumeration: *mut Hash,
    pub minExclusive: Sdlrestrictionintptr,
    pub minInclusive: Sdlrestrictionintptr,
    pub maxExclusive: Sdlrestrictionintptr,
    pub maxInclusive: Sdlrestrictionintptr,
    pub totalDigits: Sdlrestrictionintptr,
    pub fractionDigits: Sdlrestrictionintptr,
    pub length: Sdlrestrictionintptr,
    pub minLength: Sdlrestrictionintptr,
    pub maxLength: Sdlrestrictionintptr,
    pub whiteSpace: Sdlrestrictioncharptr,
    pub pattern: Sdlrestrictioncharptr,
}
impl<Hash: Copy, Sdlrestrictionintptr: Copy, Sdlrestrictioncharptr: Copy> Copy for Sdlrestrictions<Hash, Sdlrestrictionintptr, Sdlrestrictioncharptr> {}
impl<Hash: Copy, Sdlrestrictionintptr: Copy, Sdlrestrictioncharptr: Copy> Clone for Sdlrestrictions<Hash, Sdlrestrictionintptr, Sdlrestrictioncharptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlRestrictionChar (shared layout, round 83).
#[repr(C)]
pub struct Sdlrestrictionchar {
    pub value: *mut core::ffi::c_char,
    pub fixed: core::ffi::c_char,
}
impl Copy for Sdlrestrictionchar {}
impl Clone for Sdlrestrictionchar {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlRestrictionInt (shared layout, round 83).
#[repr(C)]
pub struct Sdlrestrictionint {
    pub value: core::ffi::c_int,
    pub fixed: core::ffi::c_char,
}
impl Copy for Sdlrestrictionint {}
impl Clone for Sdlrestrictionint {
    fn clone(&self) -> Self {
        *self
    }
}

/// PHP_SHA1_CTX (shared layout, round 83).
#[repr(C)]
pub struct PhpSha1Ctx {
    pub state: [u32; 5],
    pub count: [u32; 2],
    pub buffer: [core::ffi::c_uchar; 64],
}
impl Copy for PhpSha1Ctx {}
impl Clone for PhpSha1Ctx {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_session_rfc1867_progress (shared layout, round 83).
#[repr(C)]
pub struct PhpSessionRfc1867Progress<Zv, SmartStr> {
    pub sid: Zv,
    pub key: SmartStr,
    pub update_step: i64,
    pub next_update: i64,
    pub next_update_time: core::ffi::c_double,
    pub cancel_upload: bool,
    pub apply_trans_sid: bool,
    pub content_length: usize,
    pub data: Zv,
    pub files: Zv,
    pub post_bytes_processed: *mut Zv,
    pub current_file_bytes_processed: *mut Zv,
    pub current_file: Zv,
}
impl<Zv: Copy, SmartStr: Copy> Copy for PhpSessionRfc1867Progress<Zv, SmartStr> {}
impl<Zv: Copy, SmartStr: Copy> Clone for PhpSessionRfc1867Progress<Zv, SmartStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_ps_globals (shared layout, round 83).
#[repr(C)]
pub struct PhpPsGlobals<Un, Str, Zv, PsModule, PhpSessionStatus, PhpRandomStatusStatePcgoneseq128xslrr64, PhpRandomAlgoWithState, PsSerializerStruct, PhpSessionRfc1867Progress> {
    pub save_path: *mut Str,
    pub session_name: *mut Str,
    pub id: *mut Str,
    pub extern_referer_chk: *mut core::ffi::c_char,
    pub cache_limiter: *mut Str,
    pub cookie_lifetime: i64,
    pub cookie_path: *mut Str,
    pub cookie_domain: *mut Str,
    pub cookie_samesite: *mut Str,
    pub cookie_secure: bool,
    pub cookie_httponly: bool,
    pub cookie_partitioned: bool,
    pub mod_0: *const PsModule,
    pub default_mod: *const PsModule,
    pub mod_data: *mut core::ffi::c_void,
    pub session_status: PhpSessionStatus,
    pub session_started_filename: *mut Str,
    pub session_started_lineno: u32,
    pub module_number: core::ffi::c_int,
    pub random_state: PhpRandomStatusStatePcgoneseq128xslrr64,
    pub random: PhpRandomAlgoWithState,
    pub gc_probability: i64,
    pub gc_divisor: i64,
    pub gc_maxlifetime: i64,
    pub cache_expire: i64,
    pub mod_user_names: Un,
    pub mod_user_class_name: *mut Str,
    pub mod_user_implemented: bool,
    pub mod_user_is_open: bool,
    pub auto_start: bool,
    pub use_cookies: bool,
    pub use_only_cookies: bool,
    pub use_trans_sid: bool,
    pub send_cookie: bool,
    pub define_sid: bool,
    pub serializer: *const PsSerializerStruct,
    pub http_session_vars: Zv,
    pub sid_length: i64,
    pub sid_bits_per_character: i64,
    pub rfc1867_progress: *mut PhpSessionRfc1867Progress,
    pub rfc1867_prefix: *mut Str,
    pub rfc1867_name: *mut Str,
    pub rfc1867_freq: i64,
    pub rfc1867_min_freq: core::ffi::c_double,
    pub rfc1867_enabled: bool,
    pub rfc1867_cleanup: bool,
    pub use_strict_mode: bool,
    pub lazy_write: bool,
    pub in_save_handler: bool,
    pub set_handler: bool,
    pub random_seeded: bool,
    pub session_vars: *mut Str,
    pub in_rfc1867_update: bool,
}
impl<Un: Copy, Str, Zv: Copy, PsModule, PhpSessionStatus: Copy, PhpRandomStatusStatePcgoneseq128xslrr64: Copy, PhpRandomAlgoWithState: Copy, PsSerializerStruct, PhpSessionRfc1867Progress> Copy for PhpPsGlobals<Un, Str, Zv, PsModule, PhpSessionStatus, PhpRandomStatusStatePcgoneseq128xslrr64, PhpRandomAlgoWithState, PsSerializerStruct, PhpSessionRfc1867Progress> {}
impl<Un: Copy, Str, Zv: Copy, PsModule, PhpSessionStatus: Copy, PhpRandomStatusStatePcgoneseq128xslrr64: Copy, PhpRandomAlgoWithState: Copy, PsSerializerStruct, PhpSessionRfc1867Progress> Clone for PhpPsGlobals<Un, Str, Zv, PsModule, PhpSessionStatus, PhpRandomStatusStatePcgoneseq128xslrr64, PhpRandomAlgoWithState, PsSerializerStruct, PhpSessionRfc1867Progress> {
    fn clone(&self) -> Self {
        *self
    }
}

/// ps_serializer_struct (shared layout, round 83).
#[repr(C)]
pub struct PsSerializerStruct<Str, ZendResult> {
    pub name: *const core::ffi::c_char,
    pub encode: OptRustFn0<*mut Str>,
    pub decode: OptRustFn2<*const core::ffi::c_char, usize, ZendResult>,
}
impl<Str, ZendResult> Copy for PsSerializerStruct<Str, ZendResult> {}
impl<Str, ZendResult> Clone for PsSerializerStruct<Str, ZendResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UCollator (shared layout, round 83).
#[repr(C)]
pub struct Ucollator {
    _private: [u8; 0],
}
impl Copy for Ucollator {}
impl Clone for Ucollator {
    fn clone(&self) -> Self {
        *self
    }
}

/// UBreakIterator (shared layout, round 83).
#[repr(C)]
pub struct Ubreakiterator {
    _private: [u8; 0],
}
impl Copy for Ubreakiterator {}
impl Clone for Ubreakiterator {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_time_offset (shared layout, round 83).
#[repr(C)]
pub struct TimelibTimeOffset<TimelibSll> {
    pub offset: i32,
    pub leap_secs: core::ffi::c_uint,
    pub is_dst: core::ffi::c_uint,
    pub abbr: *mut core::ffi::c_char,
    pub transition_time: TimelibSll,
}
impl<TimelibSll: Copy> Copy for TimelibTimeOffset<TimelibSll> {}
impl<TimelibSll: Copy> Clone for TimelibTimeOffset<TimelibSll> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_tzdb_index_entry (shared layout, round 83).
#[repr(C)]
pub struct TimelibTzdbIndexEntry {
    pub id: *mut core::ffi::c_char,
    pub pos: core::ffi::c_uint,
}
impl Copy for TimelibTzdbIndexEntry {}
impl Clone for TimelibTzdbIndexEntry {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_tzdb (shared layout, round 83).
#[repr(C)]
pub struct TimelibTzdb<TimelibTzdbIndexEntry> {
    pub version: *const core::ffi::c_char,
    pub index_size: core::ffi::c_int,
    pub index: *const TimelibTzdbIndexEntry,
    pub data: *const core::ffi::c_uchar,
}
impl<TimelibTzdbIndexEntry> Copy for TimelibTzdb<TimelibTzdbIndexEntry> {}
impl<TimelibTzdbIndexEntry> Clone for TimelibTzdb<TimelibTzdbIndexEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_parser_stack_elem (shared layout, round 83).
#[repr(C)]
pub union ZendParserStackElem<Str, ZendAst> {
    pub ast: *mut ZendAst,
    pub str_0: *mut Str,
    pub num: u64,
    pub ptr: *mut core::ffi::c_uchar,
    pub ident: *mut core::ffi::c_uchar,
}
impl<Str, ZendAst> Copy for ZendParserStackElem<Str, ZendAst> {}
impl<Str, ZendAst> Clone for ZendParserStackElem<Str, ZendAst> {
    fn clone(&self) -> Self {
        *self
    }
}

/// __CONST_SOCKADDR_ARG (shared layout, round 83).
#[repr(C)]
pub union ConstSockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {
    pub __sockaddr__: *const Sockaddr,
    pub __sockaddr_at__: *const SockaddrAt,
    pub __sockaddr_ax25__: *const SockaddrAx25,
    pub __sockaddr_dl__: *const SockaddrDl,
    pub __sockaddr_eon__: *const SockaddrEon,
    pub __sockaddr_in__: *const SockaddrIn,
    pub __sockaddr_in6__: *const SockaddrIn6,
    pub __sockaddr_inarp__: *const SockaddrInarp,
    pub __sockaddr_ipx__: *const SockaddrIpx,
    pub __sockaddr_iso__: *const SockaddrIso,
    pub __sockaddr_ns__: *const SockaddrNs,
    pub __sockaddr_un__: *const SockaddrUn,
    pub __sockaddr_x25__: *const SockaddrX25,
}
impl<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> Copy for ConstSockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {}
impl<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> Clone for ConstSockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {
    fn clone(&self) -> Self {
        *self
    }
}

/// __SOCKADDR_ARG (shared layout, round 83).
#[repr(C)]
pub union SockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {
    pub __sockaddr__: *mut Sockaddr,
    pub __sockaddr_at__: *mut SockaddrAt,
    pub __sockaddr_ax25__: *mut SockaddrAx25,
    pub __sockaddr_dl__: *mut SockaddrDl,
    pub __sockaddr_eon__: *mut SockaddrEon,
    pub __sockaddr_in__: *mut SockaddrIn,
    pub __sockaddr_in6__: *mut SockaddrIn6,
    pub __sockaddr_inarp__: *mut SockaddrInarp,
    pub __sockaddr_ipx__: *mut SockaddrIpx,
    pub __sockaddr_iso__: *mut SockaddrIso,
    pub __sockaddr_ns__: *mut SockaddrNs,
    pub __sockaddr_un__: *mut SockaddrUn,
    pub __sockaddr_x25__: *mut SockaddrX25,
}
impl<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> Copy for SockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {}
impl<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> Clone for SockaddrArg<Sockaddr, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23<Pid, Uid, Sigval> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_sigval: Sigval,
}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Copy for C2rustunnamed23<Pid, Uid, Sigval> {}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Clone for C2rustunnamed23<Pid, Uid, Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24<Sigval> {
    pub si_tid: core::ffi::c_int,
    pub si_overrun: core::ffi::c_int,
    pub si_sigval: Sigval,
}
impl<Sigval: Copy> Copy for C2rustunnamed24<Sigval> {}
impl<Sigval: Copy> Clone for C2rustunnamed24<Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25<Pid, Uid> {
    pub si_pid: Pid,
    pub si_uid: Uid,
}
impl<Pid: Copy, Uid: Copy> Copy for C2rustunnamed25<Pid, Uid> {}
impl<Pid: Copy, Uid: Copy> Clone for C2rustunnamed25<Pid, Uid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed26<Sighandler: Copy, Siginfo> {
    pub sa_handler: Sighandler,
    pub sa_sigaction: OptRustFn3<core::ffi::c_int, *mut Siginfo, *mut core::ffi::c_void, ()>,
}
impl<Sighandler: Copy, Siginfo> Copy for C2rustunnamed26<Sighandler, Siginfo> {}
impl<Sighandler: Copy, Siginfo> Clone for C2rustunnamed26<Sighandler, Siginfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1 {
    pub ttisgmtcnt: u64,
    pub ttisstdcnt: u64,
    pub leapcnt: u64,
    pub timecnt: u64,
    pub typecnt: u64,
    pub charcnt: u64,
}
impl Copy for C2rustunnamed1 {}
impl Clone for C2rustunnamed1 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed2 {
    pub ttisgmtcnt: u32,
    pub ttisstdcnt: u32,
    pub leapcnt: u32,
    pub timecnt: u32,
    pub typecnt: u32,
    pub charcnt: u32,
}
impl Copy for C2rustunnamed2 {}
impl Clone for C2rustunnamed2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed3<TimelibSll> {
    pub type_0: core::ffi::c_uint,
    pub amount: TimelibSll,
}
impl<TimelibSll: Copy> Copy for C2rustunnamed3<TimelibSll> {}
impl<TimelibSll: Copy> Clone for C2rustunnamed3<TimelibSll> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V2<Str> {
    pub lineno: core::ffi::c_int,
    pub filename: *mut Str,
    pub function: *mut Str,
}
impl<Str> Copy for C2rustunnamed15V2<Str> {}
impl<Str> Clone for C2rustunnamed15V2<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V2<EnumFuncStatus> {
    pub plugin_shutdown: OptRustFn1<*mut core::ffi::c_void, EnumFuncStatus>,
}
impl<EnumFuncStatus> Copy for C2rustunnamed16V2<EnumFuncStatus> {}
impl<EnumFuncStatus> Clone for C2rustunnamed16V2<EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V2<Hash, ZendClassEntry> {
    pub ctor_args: *mut Hash,
    pub ce: *mut ZendClassEntry,
}
impl<Hash: Copy, ZendClassEntry> Copy for C2rustunnamed17V2<Hash, ZendClassEntry> {}
impl<Hash: Copy, ZendClassEntry> Clone for C2rustunnamed17V2<Hash, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V2<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed18V2<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed18V2<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V2<Un> {
    pub si_addr: *mut core::ffi::c_void,
    pub si_addr_lsb: core::ffi::c_short,
    pub _bounds: Un,
}
impl<Un: Copy> Copy for C2rustunnamed19V2<Un> {}
impl<Un: Copy> Clone for C2rustunnamed19V2<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V2<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    pub cb: *const LxbCssSyntaxCbBase,
    pub list_rules: *const LxbCssSyntaxCbListRules,
    pub at_rule: *const LxbCssSyntaxCbAtRule,
    pub qualified_rule: *const LxbCssSyntaxCbQualifiedRule,
    pub components: *const LxbCssSyntaxCbComponents,
    pub declarations: *const LxbCssSyntaxCbDeclarations,
    pub func: *const LxbCssSyntaxCbFunction,
    pub block: *const LxbCssSyntaxCbBlock,
    pub pipe: *const LxbCssSyntaxCbPipe,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Copy for C2rustunnamed0V2<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Clone for C2rustunnamed0V2<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V2<Un: Copy, Uint32: Copy> {
    pub _addr_bnd: Un,
    pub _pkey: Uint32,
}
impl<Un: Copy, Uint32: Copy> Copy for C2rustunnamed20V2<Un, Uint32> {}
impl<Un: Copy, Uint32: Copy> Clone for C2rustunnamed20V2<Un, Uint32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed21V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed21V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed22V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed22V2<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV2<Un: Copy> {
    pub days: core::ffi::c_int,
    pub mwd: Un,
}
impl<Un: Copy> Copy for C2rustunnamedV2<Un> {}
impl<Un: Copy> Clone for C2rustunnamedV2<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V2 {
    pub s: *const core::ffi::c_char,
    pub s_len: usize,
    pub offset: usize,
    pub rm_len: usize,
}
impl Copy for C2rustunnamed1V2 {}
impl Clone for C2rustunnamed1V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed2V2 {
    pub s: *const core::ffi::c_char,
    pub s_len: usize,
    pub offset: usize,
    pub rm_len: usize,
}
impl Copy for C2rustunnamed2V2 {}
impl Clone for C2rustunnamed2V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V2<Sigval> {
    pub si_tid: core::ffi::c_int,
    pub si_overrun: core::ffi::c_int,
    pub si_sigval: Sigval,
}
impl<Sigval: Copy> Copy for C2rustunnamed23V2<Sigval> {}
impl<Sigval: Copy> Clone for C2rustunnamed23V2<Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V2<Pid, Uid> {
    pub si_pid: Pid,
    pub si_uid: Uid,
}
impl<Pid: Copy, Uid: Copy> Copy for C2rustunnamed24V2<Pid, Uid> {}
impl<Pid: Copy, Uid: Copy> Clone for C2rustunnamed24V2<Pid, Uid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V2<Sigval> {
    pub si_tid: core::ffi::c_int,
    pub si_overrun: core::ffi::c_int,
    pub si_sigval: Sigval,
}
impl<Sigval: Copy> Copy for C2rustunnamed25V2<Sigval> {}
impl<Sigval: Copy> Clone for C2rustunnamed25V2<Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed26V2<Pid, Uid> {
    pub si_pid: Pid,
    pub si_uid: Uid,
}
impl<Pid: Copy, Uid: Copy> Copy for C2rustunnamed26V2<Pid, Uid> {}
impl<Pid: Copy, Uid: Copy> Clone for C2rustunnamed26V2<Pid, Uid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ini_parser_param (shared layout, round 83).
#[repr(C)]
pub struct ZendIniParserParamV2 {
    _private: [u8; 0],
}
impl Copy for ZendIniParserParamV2 {}
impl Clone for ZendIniParserParamV2 {
    fn clone(&self) -> Self {
        *self
    }
}




/// fpm_worker_pool_s (shared layout, round 83).
#[repr(C)]
pub struct FpmWorkerPoolSV2<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {
    pub next: *mut Self,
    pub shared: *mut Self,
    pub config: *mut FpmWorkerPoolConfigS,
    pub user: *mut core::ffi::c_char,
    pub home: *mut core::ffi::c_char,
    pub listen_address_domain: FpmAddressDomain,
    pub listening_socket: core::ffi::c_int,
    pub set_uid: Uid,
    pub set_gid: Gid,
    pub set_user: *mut core::ffi::c_char,
    pub socket_uid: Uid,
    pub socket_gid: Gid,
    pub socket_mode: core::ffi::c_int,
    pub children: *mut FpmChildS,
    pub running_children: core::ffi::c_int,
    pub idle_spawn_rate: core::ffi::c_int,
    pub warn_max_children: core::ffi::c_int,
    pub scoreboard: *mut FpmScoreboardS,
    pub log_fd: core::ffi::c_int,
    pub limit_extensions: *mut *mut core::ffi::c_char,
    pub ondemand_event: *mut FpmEventS,
    pub socket_event_set: core::ffi::c_int,
}
impl<FpmWorkerPoolConfigS, FpmAddressDomain: Copy, Uid: Copy, Gid: Copy, FpmChildS, FpmScoreboardS, FpmEventS> Copy for FpmWorkerPoolSV2<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {}
impl<FpmWorkerPoolConfigS, FpmAddressDomain: Copy, Uid: Copy, Gid: Copy, FpmChildS, FpmScoreboardS, FpmEventS> Clone for FpmWorkerPoolSV2<FpmWorkerPoolConfigS, FpmAddressDomain, Uid, Gid, FpmChildS, FpmScoreboardS, FpmEventS> {
    fn clone(&self) -> Self {
        *self
    }
}





/// _zend_vm_stack (shared layout, round 83).
#[repr(C)]
pub struct ZendVmStackV2 {
    _private: [u8; 0],
}
impl Copy for ZendVmStackV2 {}
impl Clone for ZendVmStackV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed27<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed27<Generator> {}
impl<Generator> Clone for C2rustunnamed27<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_28 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed28<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed28<Generator> {}
impl<Generator> Clone for C2rustunnamed28<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_29 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed29<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed29<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed29<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed30 {
    pub class: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
}
impl Copy for C2rustunnamed30 {}
impl Clone for C2rustunnamed30 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed31 {
    pub name: *mut core::ffi::c_char,
    pub line: u64,
}
impl Copy for C2rustunnamed31 {}
impl Clone for C2rustunnamed31 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed32<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed32<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed32<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed33<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed33<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed33<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed34<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed34<Zv, Hash, ZendRefcounted> {}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed34<Zv, Hash, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed35 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed35 {}
impl Clone for C2rustunnamed35 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed36 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed36 {}
impl Clone for C2rustunnamed36 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_37 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed37<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed37<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed37<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V2<Un: Copy, Uint32: Copy> {
    pub _addr_bnd: Un,
    pub _pkey: Uint32,
}
impl<Un: Copy, Uint32: Copy> Copy for C2rustunnamed3V2<Un, Uint32> {}
impl<Un: Copy, Uint32: Copy> Clone for C2rustunnamed3V2<Un, Uint32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed4 {
    pub _lower: *mut core::ffi::c_void,
    pub _upper: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed4 {}
impl Clone for C2rustunnamed4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_5 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed5<Pid, Uid, Clock> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_status: core::ffi::c_int,
    pub si_utime: Clock,
    pub si_stime: Clock,
}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Copy for C2rustunnamed5<Pid, Uid, Clock> {}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Clone for C2rustunnamed5<Pid, Uid, Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_6 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed6<Pid, Uid, Sigval> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_sigval: Sigval,
}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Copy for C2rustunnamed6<Pid, Uid, Sigval> {}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Clone for C2rustunnamed6<Pid, Uid, Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_7 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed7<Sigval> {
    pub si_tid: core::ffi::c_int,
    pub si_overrun: core::ffi::c_int,
    pub si_sigval: Sigval,
}
impl<Sigval: Copy> Copy for C2rustunnamed7<Sigval> {}
impl<Sigval: Copy> Clone for C2rustunnamed7<Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_8 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed8<Pid, Uid> {
    pub si_pid: Pid,
    pub si_uid: Uid,
}
impl<Pid: Copy, Uid: Copy> Copy for C2rustunnamed8<Pid, Uid> {}
impl<Pid: Copy, Uid: Copy> Clone for C2rustunnamed8<Pid, Uid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_9 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed9<Sighandler: Copy, Siginfo> {
    pub sa_handler: Sighandler,
    pub sa_sigaction: OptRustFn3<core::ffi::c_int, *mut Siginfo, *mut core::ffi::c_void, ()>,
}
impl<Sighandler: Copy, Siginfo> Copy for C2rustunnamed9<Sighandler, Siginfo> {}
impl<Sighandler: Copy, Siginfo> Clone for C2rustunnamed9<Sighandler, Siginfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V3<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    pub get_auth_data: FuncAuthPluginGetAuthData,
    pub handle_server_response: FuncAuthPluginHandleServerResponse,
}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Copy for C2rustunnamed15V3<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Clone for C2rustunnamed15V3<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V3<ZendFcallInfoCache> {
    pub fcc: ZendFcallInfoCache,
}
impl<ZendFcallInfoCache: Copy> Copy for C2rustunnamed16V3<ZendFcallInfoCache> {}
impl<ZendFcallInfoCache: Copy> Clone for C2rustunnamed16V3<ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V3<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed17V3<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed17V3<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V3<Un> {
    pub si_addr: *mut core::ffi::c_void,
    pub si_addr_lsb: core::ffi::c_short,
    pub _bounds: Un,
}
impl<Un: Copy> Copy for C2rustunnamed18V3<Un> {}
impl<Un: Copy> Clone for C2rustunnamed18V3<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V3<Un: Copy, Uint32: Copy> {
    pub _addr_bnd: Un,
    pub _pkey: Uint32,
}
impl<Un: Copy, Uint32: Copy> Copy for C2rustunnamed19V3<Un, Uint32> {}
impl<Un: Copy, Uint32: Copy> Clone for C2rustunnamed19V3<Un, Uint32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V3 {
    pub month: core::ffi::c_int,
    pub week: core::ffi::c_int,
    pub dow: core::ffi::c_int,
}
impl Copy for C2rustunnamed0V3 {}
impl Clone for C2rustunnamed0V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V3<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed20V3<Generator> {}
impl<Generator> Clone for C2rustunnamed20V3<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V3<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed21V3<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed21V3<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V3<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed22V3<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed22V3<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V3<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed1V3<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed1V3<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV3<Un: Copy> {
    pub _mask: u64,
    pub _s: Un,
}
impl<Un: Copy> Copy for C2rustunnamedV3<Un> {}
impl<Un: Copy> Clone for C2rustunnamedV3<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V3<Pid, Uid, Clock> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_status: core::ffi::c_int,
    pub si_utime: Clock,
    pub si_stime: Clock,
}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Copy for C2rustunnamed23V3<Pid, Uid, Clock> {}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Clone for C2rustunnamed23V3<Pid, Uid, Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed2V3<Un> {
    pub si_addr: *mut core::ffi::c_void,
    pub si_addr_lsb: core::ffi::c_short,
    pub _bounds: Un,
}
impl<Un: Copy> Copy for C2rustunnamed2V3<Un> {}
impl<Un: Copy> Clone for C2rustunnamed2V3<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed35V2<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed35V2<Zv, Hash, ZendRefcounted> {}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed35V2<Zv, Hash, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed30V2<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed30V2<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed30V2<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed31V2 {
    pub class: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
}
impl Copy for C2rustunnamed31V2 {}
impl Clone for C2rustunnamed31V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed32V2 {
    pub name: *mut core::ffi::c_char,
    pub line: u64,
}
impl Copy for C2rustunnamed32V2 {}
impl Clone for C2rustunnamed32V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed34V2 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed34V2 {}
impl Clone for C2rustunnamed34V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed4V2<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> {
    pub number: LxbCssValueNumber,
    pub angle: LxbCssValueAngle,
}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Copy for C2rustunnamed4V2<LxbCssValueNumber, LxbCssValueAngle> {}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Clone for C2rustunnamed4V2<LxbCssValueNumber, LxbCssValueAngle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed25V3<Sighandler: Copy, Siginfo> {
    pub sa_handler: Sighandler,
    pub sa_sigaction: OptRustFn3<core::ffi::c_int, *mut Siginfo, *mut core::ffi::c_void, ()>,
}
impl<Sighandler: Copy, Siginfo> Copy for C2rustunnamed25V3<Sighandler, Siginfo> {}
impl<Sighandler: Copy, Siginfo> Clone for C2rustunnamed25V3<Sighandler, Siginfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_29 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed29V2<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed29V2<Generator> {}
impl<Generator> Clone for C2rustunnamed29V2<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed33V2<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed33V2<Zv, Hash, ZendRefcounted> {}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed33V2<Zv, Hash, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed36V2 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed36V2 {}
impl Clone for C2rustunnamed36V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V4<Un1: Copy, Un2: Copy, ZendObject> {
    pub column: core::ffi::c_int,
    pub cls: Un1,
    pub func: Un2,
    pub into: *mut ZendObject,
}
impl<Un1: Copy, Un2: Copy, ZendObject> Copy for C2rustunnamed15V4<Un1, Un2, ZendObject> {}
impl<Un1: Copy, Un2: Copy, ZendObject> Clone for C2rustunnamed15V4<Un1, Un2, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V4<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> {
    pub _pad: [core::ffi::c_int; 28],
    pub _kill: Un1,
    pub _timer: Un2,
    pub _rt: Un3,
    pub _sigchld: Un4,
    pub _sigfault: Un5,
    pub _sigpoll: Un6,
    pub _sigsys: Un7,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Copy for C2rustunnamed16V4<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Clone for C2rustunnamed16V4<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V4 {
    pub _call_addr: *mut core::ffi::c_void,
    pub _syscall: core::ffi::c_int,
    pub _arch: core::ffi::c_uint,
}
impl Copy for C2rustunnamed17V4 {}
impl Clone for C2rustunnamed17V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed18V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed18V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V4<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed19V4<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed19V4<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V4 {
    pub _count: u32,
    pub _flags: u32,
}
impl Copy for C2rustunnamed0V4 {}
impl Clone for C2rustunnamed0V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V4 {
    pub _lower: *mut core::ffi::c_void,
    pub _upper: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed20V4 {}
impl Clone for C2rustunnamed20V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V4<Pid, Uid, Clock> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_status: core::ffi::c_int,
    pub si_utime: Clock,
    pub si_stime: Clock,
}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Copy for C2rustunnamed21V4<Pid, Uid, Clock> {}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Clone for C2rustunnamed21V4<Pid, Uid, Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V4<Pid, Uid, Sigval> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_sigval: Sigval,
}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Copy for C2rustunnamed22V4<Pid, Uid, Sigval> {}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Clone for C2rustunnamed22V4<Pid, Uid, Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V5 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed15V5 {}
impl Clone for C2rustunnamed15V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V5<Str, Xmlchar> {
    pub local: *mut Xmlchar,
    pub local_lower: *mut Str,
    pub ns: *mut Xmlchar,
}
impl<Str, Xmlchar> Copy for C2rustunnamed16V5<Str, Xmlchar> {}
impl<Str, Xmlchar> Clone for C2rustunnamed16V5<Str, Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V5 {
    pub si_band: core::ffi::c_long,
    pub si_fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed17V5 {}
impl Clone for C2rustunnamed17V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V5 {
    pub s: *const core::ffi::c_char,
    pub s_len: usize,
    pub offset: usize,
    pub rm_len: usize,
}
impl Copy for C2rustunnamed18V5 {}
impl Clone for C2rustunnamed18V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V5 {
    pub si_band: core::ffi::c_long,
    pub si_fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed19V5 {}
impl Clone for C2rustunnamed19V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V5<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed0V5<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed0V5<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V5<Un> {
    pub si_addr: *mut core::ffi::c_void,
    pub si_addr_lsb: core::ffi::c_short,
    pub _bounds: Un,
}
impl<Un: Copy> Copy for C2rustunnamed20V5<Un> {}
impl<Un: Copy> Clone for C2rustunnamed20V5<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V5<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed21V5<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed21V5<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V5 {
    pub _lower: *mut core::ffi::c_void,
    pub _upper: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed22V5 {}
impl Clone for C2rustunnamed22V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV4<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamedV4<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamedV4<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V4 {
    pub _count: u32,
    pub _flags: u32,
}
impl Copy for C2rustunnamed1V4 {}
impl Clone for C2rustunnamed1V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V4<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> {
    pub hex: LxbCssValueColorHex,
    pub rgb: LxbCssValueColorRgba,
    pub hsl: LxbCssValueColorHsla,
    pub hwb: LxbCssValueColorHsla,
    pub lab: LxbCssValueColorLab,
    pub lch: LxbCssValueColorLch,
}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Copy for C2rustunnamed2V4<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Clone for C2rustunnamed2V4<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V3<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed3V3<LxbCssValueNumber, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed3V3<LxbCssValueNumber, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed23V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed23V4<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V3<Pid, Uid, Sigval> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_sigval: Sigval,
}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Copy for C2rustunnamed24V3<Pid, Uid, Sigval> {}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Clone for C2rustunnamed24V3<Pid, Uid, Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed4V3<Un: Copy, Uint32: Copy> {
    pub _addr_bnd: Un,
    pub _pkey: Uint32,
}
impl<Un: Copy, Uint32: Copy> Copy for C2rustunnamed4V3<Un, Uint32> {}
impl<Un: Copy, Uint32: Copy> Clone for C2rustunnamed4V3<Un, Uint32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_5 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed5V2<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed5V2<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed5V2<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_6 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed6V2<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed6V2<LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed6V2<LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_7 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed7V2<LxbCssFontFamilyType: Copy, LexborStr: Copy> {
    pub type_0: LxbCssFontFamilyType,
    pub str_0: LexborStr,
}
impl<LxbCssFontFamilyType: Copy, LexborStr: Copy> Copy for C2rustunnamed7V2<LxbCssFontFamilyType, LexborStr> {}
impl<LxbCssFontFamilyType: Copy, LexborStr: Copy> Clone for C2rustunnamed7V2<LxbCssFontFamilyType, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V6<Un: Copy, Hash: Copy, Xmlhashtable> {
    pub ht: *mut Xmlhashtable,
    pub array: *mut Hash,
    pub c2rust_unnamed: Un,
}
impl<Un: Copy, Hash: Copy, Xmlhashtable> Copy for C2rustunnamed15V6<Un, Hash, Xmlhashtable> {}
impl<Un: Copy, Hash: Copy, Xmlhashtable> Clone for C2rustunnamed15V6<Un, Hash, Xmlhashtable> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V6 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed16V6 {}
impl Clone for C2rustunnamed16V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V6<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed17V6<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed17V6<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V6 {
    pub _call_addr: *mut core::ffi::c_void,
    pub _syscall: core::ffi::c_int,
    pub _arch: core::ffi::c_uint,
}
impl Copy for C2rustunnamed18V6 {}
impl Clone for C2rustunnamed18V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V6<EnumFuncStatus> {
    pub plugin_shutdown: OptRustFn1<*mut core::ffi::c_void, EnumFuncStatus>,
}
impl<EnumFuncStatus> Copy for C2rustunnamed19V6<EnumFuncStatus> {}
impl<EnumFuncStatus> Clone for C2rustunnamed19V6<EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V6<Un: Copy> {
    pub _mask: u64,
    pub _s: Un,
}
impl<Un: Copy> Copy for C2rustunnamed0V6<Un> {}
impl<Un: Copy> Clone for C2rustunnamed0V6<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V6<MysqlndStats, MysqlndString> {
    pub values: *mut MysqlndStats,
    pub names: *const MysqlndString,
}
impl<MysqlndStats, MysqlndString> Copy for C2rustunnamed20V6<MysqlndStats, MysqlndString> {}
impl<MysqlndStats, MysqlndString> Clone for C2rustunnamed20V6<MysqlndStats, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V6<Un: Copy, Uint32: Copy> {
    pub _addr_bnd: Un,
    pub _pkey: Uint32,
}
impl<Un: Copy, Uint32: Copy> Copy for C2rustunnamed21V6<Un, Uint32> {}
impl<Un: Copy, Uint32: Copy> Clone for C2rustunnamed21V6<Un, Uint32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V6<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed22V6<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed22V6<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V7 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamed15V7 {}
impl Clone for C2rustunnamed15V7 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V7<File, ZendStream: Copy> {
    pub fp: *mut File,
    pub stream: ZendStream,
}
impl<File, ZendStream: Copy> Copy for C2rustunnamed16V7<File, ZendStream> {}
impl<File, ZendStream: Copy> Clone for C2rustunnamed16V7<File, ZendStream> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V7 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed17V7 {}
impl Clone for C2rustunnamed17V7 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V7<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    pub get_auth_data: FuncAuthPluginGetAuthData,
    pub handle_server_response: FuncAuthPluginHandleServerResponse,
}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Copy for C2rustunnamed18V7<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Clone for C2rustunnamed18V7<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed19V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed19V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V7 {
    pub _call_addr: *mut core::ffi::c_void,
    pub _syscall: core::ffi::c_int,
    pub _arch: core::ffi::c_uint,
}
impl Copy for C2rustunnamed0V7 {}
impl Clone for C2rustunnamed0V7 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V7<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed20V7<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed20V7<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed21V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed21V7<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V7<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed22V7<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed22V7<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V5<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed1V5<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed1V5<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed2V5 {
    pub si_band: core::ffi::c_long,
    pub si_fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed2V5 {}
impl Clone for C2rustunnamed2V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed3V4<Un> {
    pub si_addr: *mut core::ffi::c_void,
    pub si_addr_lsb: core::ffi::c_short,
    pub _bounds: Un,
}
impl<Un: Copy> Copy for C2rustunnamed3V4<Un> {}
impl<Un: Copy> Clone for C2rustunnamed3V4<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV5<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> {
    pub _pad: [core::ffi::c_int; 28],
    pub _kill: Un1,
    pub _timer: Un2,
    pub _rt: Un3,
    pub _sigchld: Un4,
    pub _sigfault: Un5,
    pub _sigpoll: Un6,
    pub _sigsys: Un7,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Copy for C2rustunnamedV5<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Clone for C2rustunnamedV5<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V5<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed23V5<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed23V5<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V4 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed24V4 {}
impl Clone for C2rustunnamed24V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V4<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed25V4<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed25V4<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed26V3<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed26V3<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed26V3<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed27V2 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed27V2 {}
impl Clone for C2rustunnamed27V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_28 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed28V2<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed28V2<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed28V2<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V8<Redisctxmode: Copy> {
    pub ptr: *mut core::ffi::c_void,
    pub mode: Redisctxmode,
}
impl<Redisctxmode: Copy> Copy for C2rustunnamed15V8<Redisctxmode> {}
impl<Redisctxmode: Copy> Clone for C2rustunnamed15V8<Redisctxmode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V8<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed16V8<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed16V8<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V8 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed17V8 {}
impl Clone for C2rustunnamed17V8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V8<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed18V8<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed18V8<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V8<Timeval, Sockaddr, Socklen> {
    pub name: *mut core::ffi::c_char,
    pub namelen: usize,
    pub timeout: *mut Timeval,
    pub addr: *mut Sockaddr,
    pub buf: *mut core::ffi::c_char,
    pub buflen: usize,
    pub addrlen: Socklen,
    pub backlog: core::ffi::c_int,
    pub flags: core::ffi::c_int,
}
impl<Timeval, Sockaddr, Socklen: Copy> Copy for C2rustunnamed19V8<Timeval, Sockaddr, Socklen> {}
impl<Timeval, Sockaddr, Socklen: Copy> Clone for C2rustunnamed19V8<Timeval, Sockaddr, Socklen> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V8<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> {
    pub _pad: [core::ffi::c_int; 28],
    pub _kill: Un1,
    pub _timer: Un2,
    pub _rt: Un3,
    pub _sigchld: Un4,
    pub _sigfault: Un5,
    pub _sigpoll: Un6,
    pub _sigsys: Un7,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Copy for C2rustunnamed0V8<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Clone for C2rustunnamed0V8<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V8<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed20V8<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed20V8<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V8<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed21V8<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed21V8<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V8<DbTxn> {
    pub tqe_next: *mut DbTxn,
    pub tqe_prev: *mut *mut DbTxn,
}
impl<DbTxn> Copy for C2rustunnamed22V8<DbTxn> {}
impl<DbTxn> Clone for C2rustunnamed22V8<DbTxn> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V9<PhpUriPropertyHandler> {
    pub scheme: PhpUriPropertyHandler,
    pub username: PhpUriPropertyHandler,
    pub password: PhpUriPropertyHandler,
    pub host: PhpUriPropertyHandler,
    pub port: PhpUriPropertyHandler,
    pub path: PhpUriPropertyHandler,
    pub query: PhpUriPropertyHandler,
    pub fragment: PhpUriPropertyHandler,
}
impl<PhpUriPropertyHandler: Copy> Copy for C2rustunnamed15V9<PhpUriPropertyHandler> {}
impl<PhpUriPropertyHandler: Copy> Clone for C2rustunnamed15V9<PhpUriPropertyHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V9 {
    pub _call_addr: *mut core::ffi::c_void,
    pub _syscall: core::ffi::c_int,
    pub _arch: core::ffi::c_uint,
}
impl Copy for C2rustunnamed16V9 {}
impl Clone for C2rustunnamed16V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V9<Str> {
    pub lineno: core::ffi::c_int,
    pub filename: *mut Str,
    pub function: *mut Str,
}
impl<Str> Copy for C2rustunnamed17V9<Str> {}
impl<Str> Clone for C2rustunnamed17V9<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V9 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed18V9 {}
impl Clone for C2rustunnamed18V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V9<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed19V9<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed19V9<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V9 {
    pub val: *mut core::ffi::c_char,
    pub len: core::ffi::c_uint,
}
impl Copy for C2rustunnamed0V9 {}
impl Clone for C2rustunnamed0V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V9<TimelibTzinfo, TimelibSll: Copy, TimelibAbbrInfo: Copy> {
    pub tz: *mut TimelibTzinfo,
    pub utc_offset: TimelibSll,
    pub z: TimelibAbbrInfo,
}
impl<TimelibTzinfo, TimelibSll: Copy, TimelibAbbrInfo: Copy> Copy for C2rustunnamed20V9<TimelibTzinfo, TimelibSll, TimelibAbbrInfo> {}
impl<TimelibTzinfo, TimelibSll: Copy, TimelibAbbrInfo: Copy> Clone for C2rustunnamed20V9<TimelibTzinfo, TimelibSll, TimelibAbbrInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V9<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed21V9<Generator> {}
impl<Generator> Clone for C2rustunnamed21V9<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V9 {
    pub addr: *mut core::ffi::c_void,
    pub value: i64,
}
impl Copy for C2rustunnamed22V9 {}
impl Clone for C2rustunnamed22V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV6 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamedV6 {}
impl Clone for C2rustunnamedV6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V6 {
    pub si_band: core::ffi::c_long,
    pub si_fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed1V6 {}
impl Clone for C2rustunnamed1V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V6<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed2V6<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed2V6<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V5<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V5<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V5<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V6<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed23V6<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed23V6<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V5<DbForeignInfo> {
    pub lh_first: *mut DbForeignInfo,
}
impl<DbForeignInfo> Copy for C2rustunnamed24V5<DbForeignInfo> {}
impl<DbForeignInfo> Clone for C2rustunnamed24V5<DbForeignInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed4V4<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed4V4<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed4V4<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_5 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed5V3 {
    pub _lower: *mut core::ffi::c_void,
    pub _upper: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed5V3 {}
impl Clone for C2rustunnamed5V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_6 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed6V3<Pid, Uid, Clock> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_status: core::ffi::c_int,
    pub si_utime: Clock,
    pub si_stime: Clock,
}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Copy for C2rustunnamed6V3<Pid, Uid, Clock> {}
impl<Pid: Copy, Uid: Copy, Clock: Copy> Clone for C2rustunnamed6V3<Pid, Uid, Clock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_7 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed7V3<Pid, Uid, Sigval> {
    pub si_pid: Pid,
    pub si_uid: Uid,
    pub si_sigval: Sigval,
}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Copy for C2rustunnamed7V3<Pid, Uid, Sigval> {}
impl<Pid: Copy, Uid: Copy, Sigval: Copy> Clone for C2rustunnamed7V3<Pid, Uid, Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V10<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed15V10<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed15V10<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V10<PhpUriPropertyHandler> {
    pub scheme: PhpUriPropertyHandler,
    pub username: PhpUriPropertyHandler,
    pub password: PhpUriPropertyHandler,
    pub host: PhpUriPropertyHandler,
    pub port: PhpUriPropertyHandler,
    pub path: PhpUriPropertyHandler,
    pub query: PhpUriPropertyHandler,
    pub fragment: PhpUriPropertyHandler,
}
impl<PhpUriPropertyHandler: Copy> Copy for C2rustunnamed16V10<PhpUriPropertyHandler> {}
impl<PhpUriPropertyHandler: Copy> Clone for C2rustunnamed16V10<PhpUriPropertyHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V10 {
    pub _count: u32,
    pub _flags: u32,
}
impl Copy for C2rustunnamed17V10 {}
impl Clone for C2rustunnamed17V10 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V10<Str, PhpStream, Sockaddr, Socklen> {
    pub client: *mut PhpStream,
    pub addr: *mut Sockaddr,
    pub addrlen: Socklen,
    pub textaddr: *mut Str,
    pub error_text: *mut Str,
    pub returncode: core::ffi::c_int,
    pub error_code: core::ffi::c_int,
}
impl<Str, PhpStream, Sockaddr, Socklen: Copy> Copy for C2rustunnamed18V10<Str, PhpStream, Sockaddr, Socklen> {}
impl<Str, PhpStream, Sockaddr, Socklen: Copy> Clone for C2rustunnamed18V10<Str, PhpStream, Sockaddr, Socklen> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V10<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed19V10<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed19V10<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V10 {
    pub s_len: u32,
    pub s_buf: *const core::ffi::c_char,
}
impl Copy for C2rustunnamed0V10 {}
impl Clone for C2rustunnamed0V10 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V10<TxnEvent> {
    pub tqh_first: *mut TxnEvent,
    pub tqh_last: *mut *mut TxnEvent,
}
impl<TxnEvent> Copy for C2rustunnamed20V10<TxnEvent> {}
impl<TxnEvent> Clone for C2rustunnamed20V10<TxnEvent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V10<DbSsize> {
    pub stqe_next: DbSsize,
    pub stqe_prev: DbSsize,
}
impl<DbSsize: Copy> Copy for C2rustunnamed21V10<DbSsize> {}
impl<DbSsize: Copy> Clone for C2rustunnamed21V10<DbSsize> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V10 {
    pub d: core::ffi::c_double,
    pub u: u64,
}
impl Copy for C2rustunnamed22V10 {}
impl Clone for C2rustunnamed22V10 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V11<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> {
    pub _pad: [core::ffi::c_int; 28],
    pub _kill: Un1,
    pub _timer: Un2,
    pub _rt: Un3,
    pub _sigchld: Un4,
    pub _sigfault: Un5,
    pub _sigpoll: Un6,
    pub _sigsys: Un7,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Copy for C2rustunnamed15V11<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Clone for C2rustunnamed15V11<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V11<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed16V11<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed16V11<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V11<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed17V11<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed17V11<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V11<MysqlndStats, MysqlndString> {
    pub values: *mut MysqlndStats,
    pub names: *const MysqlndString,
}
impl<MysqlndStats, MysqlndString> Copy for C2rustunnamed18V11<MysqlndStats, MysqlndString> {}
impl<MysqlndStats, MysqlndString> Clone for C2rustunnamed18V11<MysqlndStats, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V11<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed19V11<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed19V11<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V11<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {
    pub undef: *mut LxbCssPropertyUndef,
    pub custom: *mut LxbCssPropertyCustom,
    pub display: *mut LxbCssPropertyDisplay,
    pub order: *mut LxbCssPropertyOrder,
    pub visibility: *mut LxbCssPropertyVisibility,
    pub width: *mut LxbCssPropertyWidth,
    pub height: *mut LxbCssPropertyHeight,
    pub box_sizing: *mut LxbCssPropertyBoxSizing,
    pub margin: *mut LxbCssPropertyMargin,
    pub margin_top: *mut LxbCssPropertyMarginTop,
    pub margin_right: *mut LxbCssPropertyMarginRight,
    pub margin_bottom: *mut LxbCssPropertyMarginBottom,
    pub margin_left: *mut LxbCssPropertyMarginLeft,
    pub padding: *mut LxbCssPropertyPadding,
    pub padding_top: *mut LxbCssPropertyPaddingTop,
    pub padding_right: *mut LxbCssPropertyPaddingRight,
    pub padding_bottom: *mut LxbCssPropertyPaddingBottom,
    pub padding_left: *mut LxbCssPropertyPaddingLeft,
    pub border: *mut LxbCssPropertyBorder,
    pub border_top: *mut LxbCssPropertyBorderTop,
    pub border_right: *mut LxbCssPropertyBorderRight,
    pub border_bottom: *mut LxbCssPropertyBorderBottom,
    pub border_left: *mut LxbCssPropertyBorderLeft,
    pub border_top_color: *mut LxbCssPropertyBorderTopColor,
    pub border_right_color: *mut LxbCssPropertyBorderRightColor,
    pub border_bottom_color: *mut LxbCssPropertyBorderBottomColor,
    pub border_left_color: *mut LxbCssPropertyBorderLeftColor,
    pub background_color: *mut LxbCssPropertyBackgroundColor,
    pub color: *mut LxbCssPropertyColor,
    pub opacity: *mut LxbCssPropertyOpacity,
    pub position: *mut LxbCssPropertyPosition,
    pub top: *mut LxbCssPropertyTop,
    pub right: *mut LxbCssPropertyRight,
    pub bottom: *mut LxbCssPropertyBottom,
    pub left: *mut LxbCssPropertyLeft,
    pub inset_block_start: *mut LxbCssPropertyInsetBlockStart,
    pub inset_inline_start: *mut LxbCssPropertyInsetInlineStart,
    pub inset_block_end: *mut LxbCssPropertyInsetBlockEnd,
    pub inset_inline_end: *mut LxbCssPropertyInsetInlineEnd,
    pub text_transform: *mut LxbCssPropertyTextTransform,
    pub text_align: *mut LxbCssPropertyTextAlign,
    pub text_align_all: *mut LxbCssPropertyTextAlignAll,
    pub text_align_last: *mut LxbCssPropertyTextAlignLast,
    pub text_justify: *mut LxbCssPropertyTextJustify,
    pub text_indent: *mut LxbCssPropertyTextIndent,
    pub white_space: *mut LxbCssPropertyWhiteSpace,
    pub tab_size: *mut LxbCssPropertyTabSize,
    pub word_break: *mut LxbCssPropertyWordBreak,
    pub line_break: *mut LxbCssPropertyLineBreak,
    pub hyphens: *mut LxbCssPropertyHyphens,
    pub overflow_wrap: *mut LxbCssPropertyOverflowWrap,
    pub word_wrap: *mut LxbCssPropertyWordWrap,
    pub word_spacing: *mut LxbCssPropertyWordSpacing,
    pub letter_spacing: *mut LxbCssPropertyLetterSpacing,
    pub hanging_punctuation: *mut LxbCssPropertyHangingPunctuation,
    pub font_family: *mut LxbCssPropertyFontFamily,
    pub font_weight: *mut LxbCssPropertyFontWeight,
    pub font_stretch: *mut LxbCssPropertyFontStretch,
    pub font_style: *mut LxbCssPropertyFontStyle,
    pub font_size: *mut LxbCssPropertyFontSize,
    pub float_reference: *mut LxbCssPropertyFloatReference,
    pub floatp: *mut LxbCssPropertyFloat,
    pub clear: *mut LxbCssPropertyClear,
    pub float_defer: *mut LxbCssPropertyFloatDefer,
    pub float_offset: *mut LxbCssPropertyFloatOffset,
    pub wrap_flow: *mut LxbCssPropertyWrapFlow,
    pub wrap_through: *mut LxbCssPropertyWrapThrough,
    pub flex_direction: *mut LxbCssPropertyFlexDirection,
    pub flex_wrap: *mut LxbCssPropertyFlexWrap,
    pub flex_flow: *mut LxbCssPropertyFlexFlow,
    pub flex: *mut LxbCssPropertyFlex,
    pub flex_grow: *mut LxbCssPropertyFlexGrow,
    pub flex_shrink: *mut LxbCssPropertyFlexShrink,
    pub flex_basis: *mut LxbCssPropertyFlexBasis,
    pub justify_content: *mut LxbCssPropertyJustifyContent,
    pub align_items: *mut LxbCssPropertyAlignItems,
    pub align_self: *mut LxbCssPropertyAlignSelf,
    pub align_content: *mut LxbCssPropertyAlignContent,
    pub dominant_baseline: *mut LxbCssPropertyDominantBaseline,
    pub vertical_align: *mut LxbCssPropertyVerticalAlign,
    pub baseline_source: *mut LxbCssPropertyBaselineSource,
    pub alignment_baseline: *mut LxbCssPropertyAlignmentBaseline,
    pub baseline_shift: *mut LxbCssPropertyBaselineShift,
    pub line_height: *mut LxbCssPropertyLineHeight,
    pub z_index: *mut LxbCssPropertyZIndex,
    pub direction: *mut LxbCssPropertyDirection,
    pub unicode_bidi: *mut LxbCssPropertyUnicodeBidi,
    pub writing_mode: *mut LxbCssPropertyWritingMode,
    pub text_orientation: *mut LxbCssPropertyTextOrientation,
    pub text_combine_upright: *mut LxbCssPropertyTextCombineUpright,
    pub overflow_x: *mut LxbCssPropertyOverflowX,
    pub overflow_y: *mut LxbCssPropertyOverflowY,
    pub overflow_block: *mut LxbCssPropertyOverflowBlock,
    pub overflow_inline: *mut LxbCssPropertyOverflowInline,
    pub text_overflow: *mut LxbCssPropertyTextOverflow,
    pub text_decoration_line: *mut LxbCssPropertyTextDecorationLine,
    pub text_decoration_style: *mut LxbCssPropertyTextDecorationStyle,
    pub text_decoration_color: *mut LxbCssPropertyTextDecorationColor,
    pub text_decoration: *mut LxbCssPropertyTextDecoration,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> Copy for C2rustunnamed0V11<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {}
impl<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> Clone for C2rustunnamed0V11<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V11 {
    pub val: [core::ffi::c_char; 37],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed20V11 {}
impl Clone for C2rustunnamed20V11 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V11<ZendFfiType> {
    pub name: *const core::ffi::c_char,
    pub type_0: *const ZendFfiType,
}
impl<ZendFfiType> Copy for C2rustunnamed21V11<ZendFfiType> {}
impl<ZendFfiType> Clone for C2rustunnamed21V11<ZendFfiType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V11 {
    pub returncode: core::ffi::c_int,
}
impl Copy for C2rustunnamed22V11 {}
impl Clone for C2rustunnamed22V11 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV7 {
    pub d: core::ffi::c_double,
    pub u64_0: u64,
}
impl Copy for C2rustunnamedV7 {}
impl Clone for C2rustunnamedV7 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V7<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {
    pub undef: *mut LxbCssPropertyUndef,
    pub custom: *mut LxbCssPropertyCustom,
    pub display: *mut LxbCssPropertyDisplay,
    pub order: *mut LxbCssPropertyOrder,
    pub visibility: *mut LxbCssPropertyVisibility,
    pub width: *mut LxbCssPropertyWidth,
    pub height: *mut LxbCssPropertyHeight,
    pub box_sizing: *mut LxbCssPropertyBoxSizing,
    pub margin: *mut LxbCssPropertyMargin,
    pub margin_top: *mut LxbCssPropertyMarginTop,
    pub margin_right: *mut LxbCssPropertyMarginRight,
    pub margin_bottom: *mut LxbCssPropertyMarginBottom,
    pub margin_left: *mut LxbCssPropertyMarginLeft,
    pub padding: *mut LxbCssPropertyPadding,
    pub padding_top: *mut LxbCssPropertyPaddingTop,
    pub padding_right: *mut LxbCssPropertyPaddingRight,
    pub padding_bottom: *mut LxbCssPropertyPaddingBottom,
    pub padding_left: *mut LxbCssPropertyPaddingLeft,
    pub border: *mut LxbCssPropertyBorder,
    pub border_top: *mut LxbCssPropertyBorderTop,
    pub border_right: *mut LxbCssPropertyBorderRight,
    pub border_bottom: *mut LxbCssPropertyBorderBottom,
    pub border_left: *mut LxbCssPropertyBorderLeft,
    pub border_top_color: *mut LxbCssPropertyBorderTopColor,
    pub border_right_color: *mut LxbCssPropertyBorderRightColor,
    pub border_bottom_color: *mut LxbCssPropertyBorderBottomColor,
    pub border_left_color: *mut LxbCssPropertyBorderLeftColor,
    pub background_color: *mut LxbCssPropertyBackgroundColor,
    pub color: *mut LxbCssPropertyColor,
    pub opacity: *mut LxbCssPropertyOpacity,
    pub position: *mut LxbCssPropertyPosition,
    pub top: *mut LxbCssPropertyTop,
    pub right: *mut LxbCssPropertyRight,
    pub bottom: *mut LxbCssPropertyBottom,
    pub left: *mut LxbCssPropertyLeft,
    pub inset_block_start: *mut LxbCssPropertyInsetBlockStart,
    pub inset_inline_start: *mut LxbCssPropertyInsetInlineStart,
    pub inset_block_end: *mut LxbCssPropertyInsetBlockEnd,
    pub inset_inline_end: *mut LxbCssPropertyInsetInlineEnd,
    pub text_transform: *mut LxbCssPropertyTextTransform,
    pub text_align: *mut LxbCssPropertyTextAlign,
    pub text_align_all: *mut LxbCssPropertyTextAlignAll,
    pub text_align_last: *mut LxbCssPropertyTextAlignLast,
    pub text_justify: *mut LxbCssPropertyTextJustify,
    pub text_indent: *mut LxbCssPropertyTextIndent,
    pub white_space: *mut LxbCssPropertyWhiteSpace,
    pub tab_size: *mut LxbCssPropertyTabSize,
    pub word_break: *mut LxbCssPropertyWordBreak,
    pub line_break: *mut LxbCssPropertyLineBreak,
    pub hyphens: *mut LxbCssPropertyHyphens,
    pub overflow_wrap: *mut LxbCssPropertyOverflowWrap,
    pub word_wrap: *mut LxbCssPropertyWordWrap,
    pub word_spacing: *mut LxbCssPropertyWordSpacing,
    pub letter_spacing: *mut LxbCssPropertyLetterSpacing,
    pub hanging_punctuation: *mut LxbCssPropertyHangingPunctuation,
    pub font_family: *mut LxbCssPropertyFontFamily,
    pub font_weight: *mut LxbCssPropertyFontWeight,
    pub font_stretch: *mut LxbCssPropertyFontStretch,
    pub font_style: *mut LxbCssPropertyFontStyle,
    pub font_size: *mut LxbCssPropertyFontSize,
    pub float_reference: *mut LxbCssPropertyFloatReference,
    pub floatp: *mut LxbCssPropertyFloat,
    pub clear: *mut LxbCssPropertyClear,
    pub float_defer: *mut LxbCssPropertyFloatDefer,
    pub float_offset: *mut LxbCssPropertyFloatOffset,
    pub wrap_flow: *mut LxbCssPropertyWrapFlow,
    pub wrap_through: *mut LxbCssPropertyWrapThrough,
    pub flex_direction: *mut LxbCssPropertyFlexDirection,
    pub flex_wrap: *mut LxbCssPropertyFlexWrap,
    pub flex_flow: *mut LxbCssPropertyFlexFlow,
    pub flex: *mut LxbCssPropertyFlex,
    pub flex_grow: *mut LxbCssPropertyFlexGrow,
    pub flex_shrink: *mut LxbCssPropertyFlexShrink,
    pub flex_basis: *mut LxbCssPropertyFlexBasis,
    pub justify_content: *mut LxbCssPropertyJustifyContent,
    pub align_items: *mut LxbCssPropertyAlignItems,
    pub align_self: *mut LxbCssPropertyAlignSelf,
    pub align_content: *mut LxbCssPropertyAlignContent,
    pub dominant_baseline: *mut LxbCssPropertyDominantBaseline,
    pub vertical_align: *mut LxbCssPropertyVerticalAlign,
    pub baseline_source: *mut LxbCssPropertyBaselineSource,
    pub alignment_baseline: *mut LxbCssPropertyAlignmentBaseline,
    pub baseline_shift: *mut LxbCssPropertyBaselineShift,
    pub line_height: *mut LxbCssPropertyLineHeight,
    pub z_index: *mut LxbCssPropertyZIndex,
    pub direction: *mut LxbCssPropertyDirection,
    pub unicode_bidi: *mut LxbCssPropertyUnicodeBidi,
    pub writing_mode: *mut LxbCssPropertyWritingMode,
    pub text_orientation: *mut LxbCssPropertyTextOrientation,
    pub text_combine_upright: *mut LxbCssPropertyTextCombineUpright,
    pub overflow_x: *mut LxbCssPropertyOverflowX,
    pub overflow_y: *mut LxbCssPropertyOverflowY,
    pub overflow_block: *mut LxbCssPropertyOverflowBlock,
    pub overflow_inline: *mut LxbCssPropertyOverflowInline,
    pub text_overflow: *mut LxbCssPropertyTextOverflow,
    pub text_decoration_line: *mut LxbCssPropertyTextDecorationLine,
    pub text_decoration_style: *mut LxbCssPropertyTextDecorationStyle,
    pub text_decoration_color: *mut LxbCssPropertyTextDecorationColor,
    pub text_decoration: *mut LxbCssPropertyTextDecoration,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> Copy for C2rustunnamed1V7<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {}
impl<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> Clone for C2rustunnamed1V7<LxbCssPropertyUndef, LxbCssPropertyCustom, LxbCssPropertyDisplay, LxbCssPropertyOrder, LxbCssPropertyVisibility, LxbCssPropertyWidth, LxbCssPropertyHeight, LxbCssPropertyBoxSizing, LxbCssPropertyMargin, LxbCssPropertyMarginTop, LxbCssPropertyMarginRight, LxbCssPropertyMarginBottom, LxbCssPropertyMarginLeft, LxbCssPropertyPadding, LxbCssPropertyPaddingTop, LxbCssPropertyPaddingRight, LxbCssPropertyPaddingBottom, LxbCssPropertyPaddingLeft, LxbCssPropertyBorder, LxbCssPropertyBorderTop, LxbCssPropertyBorderRight, LxbCssPropertyBorderBottom, LxbCssPropertyBorderLeft, LxbCssPropertyBorderTopColor, LxbCssPropertyBorderRightColor, LxbCssPropertyBorderBottomColor, LxbCssPropertyBorderLeftColor, LxbCssPropertyBackgroundColor, LxbCssPropertyColor, LxbCssPropertyOpacity, LxbCssPropertyPosition, LxbCssPropertyTop, LxbCssPropertyRight, LxbCssPropertyBottom, LxbCssPropertyLeft, LxbCssPropertyInsetBlockStart, LxbCssPropertyInsetInlineStart, LxbCssPropertyInsetBlockEnd, LxbCssPropertyInsetInlineEnd, LxbCssPropertyTextTransform, LxbCssPropertyTextAlign, LxbCssPropertyTextAlignAll, LxbCssPropertyTextAlignLast, LxbCssPropertyTextJustify, LxbCssPropertyTextIndent, LxbCssPropertyWhiteSpace, LxbCssPropertyTabSize, LxbCssPropertyWordBreak, LxbCssPropertyLineBreak, LxbCssPropertyHyphens, LxbCssPropertyOverflowWrap, LxbCssPropertyWordWrap, LxbCssPropertyWordSpacing, LxbCssPropertyLetterSpacing, LxbCssPropertyHangingPunctuation, LxbCssPropertyFontFamily, LxbCssPropertyFontWeight, LxbCssPropertyFontStretch, LxbCssPropertyFontStyle, LxbCssPropertyFontSize, LxbCssPropertyFloatReference, LxbCssPropertyFloat, LxbCssPropertyClear, LxbCssPropertyFloatDefer, LxbCssPropertyFloatOffset, LxbCssPropertyWrapFlow, LxbCssPropertyWrapThrough, LxbCssPropertyFlexDirection, LxbCssPropertyFlexWrap, LxbCssPropertyFlexFlow, LxbCssPropertyFlex, LxbCssPropertyFlexGrow, LxbCssPropertyFlexShrink, LxbCssPropertyFlexBasis, LxbCssPropertyJustifyContent, LxbCssPropertyAlignItems, LxbCssPropertyAlignSelf, LxbCssPropertyAlignContent, LxbCssPropertyDominantBaseline, LxbCssPropertyVerticalAlign, LxbCssPropertyBaselineSource, LxbCssPropertyAlignmentBaseline, LxbCssPropertyBaselineShift, LxbCssPropertyLineHeight, LxbCssPropertyZIndex, LxbCssPropertyDirection, LxbCssPropertyUnicodeBidi, LxbCssPropertyWritingMode, LxbCssPropertyTextOrientation, LxbCssPropertyTextCombineUpright, LxbCssPropertyOverflowX, LxbCssPropertyOverflowY, LxbCssPropertyOverflowBlock, LxbCssPropertyOverflowInline, LxbCssPropertyTextOverflow, LxbCssPropertyTextDecorationLine, LxbCssPropertyTextDecorationStyle, LxbCssPropertyTextDecorationColor, LxbCssPropertyTextDecoration> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V7<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed2V7<LxbCssValueNumber, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed2V7<LxbCssValueNumber, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V6<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> {
    pub number: LxbCssValueNumber,
    pub angle: LxbCssValueAngle,
}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Copy for C2rustunnamed3V6<LxbCssValueNumber, LxbCssValueAngle> {}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Clone for C2rustunnamed3V6<LxbCssValueNumber, LxbCssValueAngle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V7 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed23V7 {}
impl Clone for C2rustunnamed23V7 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed24V6<Un: Copy, ZendFfiDouble: Copy> {
    pub u64_0: u64,
    pub i64_0: i64,
    pub d: ZendFfiDouble,
    pub ch: core::ffi::c_schar,
    pub c2rust_unnamed: Un,
}
impl<Un: Copy, ZendFfiDouble: Copy> Copy for C2rustunnamed24V6<Un, ZendFfiDouble> {}
impl<Un: Copy, ZendFfiDouble: Copy> Clone for C2rustunnamed24V6<Un, ZendFfiDouble> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed4V5 {
    pub s_len: u32,
    pub s_buf: *const core::ffi::c_char,
}
impl Copy for C2rustunnamed4V5 {}
impl Clone for C2rustunnamed4V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_5 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed5V4<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed5V4<LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed5V4<LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_6 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed6V4<LxbCssFontFamilyType: Copy, LexborStr: Copy> {
    pub type_0: LxbCssFontFamilyType,
    pub str_0: LexborStr,
}
impl<LxbCssFontFamilyType: Copy, LexborStr: Copy> Copy for C2rustunnamed6V4<LxbCssFontFamilyType, LexborStr> {}
impl<LxbCssFontFamilyType: Copy, LexborStr: Copy> Clone for C2rustunnamed6V4<LxbCssFontFamilyType, LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_7 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed7V4<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Copy for C2rustunnamed7V4<LxbCssValueNumber, LxbCssValueLength> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Clone for C2rustunnamed7V4<LxbCssValueNumber, LxbCssValueLength> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V12<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> {
    pub user: *mut PhpOutputHandlerUserFunc,
    pub internal: PhpOutputHandlerContextFunc,
}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Copy for C2rustunnamed15V12<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Clone for C2rustunnamed15V12<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V12<Str> {
    pub lineno: core::ffi::c_int,
    pub filename: *mut Str,
    pub function: *mut Str,
}
impl<Str> Copy for C2rustunnamed16V12<Str> {}
impl<Str> Clone for C2rustunnamed16V12<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V12<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> {
    pub _pad: [core::ffi::c_int; 28],
    pub _kill: Un1,
    pub _timer: Un2,
    pub _rt: Un3,
    pub _sigchld: Un4,
    pub _sigfault: Un5,
    pub _sigpoll: Un6,
    pub _sigsys: Un7,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Copy for C2rustunnamed17V12<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy, Un6: Copy, Un7: Copy> Clone for C2rustunnamed17V12<Un1, Un2, Un3, Un4, Un5, Un6, Un7> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V12<Hash, ZendClassEntry> {
    pub ctor_args: *mut Hash,
    pub ce: *mut ZendClassEntry,
}
impl<Hash: Copy, ZendClassEntry> Copy for C2rustunnamed18V12<Hash, ZendClassEntry> {}
impl<Hash: Copy, ZendClassEntry> Clone for C2rustunnamed18V12<Hash, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V12<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed19V12<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed19V12<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V12<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> {
    pub hex: LxbCssValueColorHex,
    pub rgb: LxbCssValueColorRgba,
    pub hsl: LxbCssValueColorHsla,
    pub hwb: LxbCssValueColorHsla,
    pub lab: LxbCssValueColorLab,
    pub lch: LxbCssValueColorLch,
}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Copy for C2rustunnamed0V12<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Clone for C2rustunnamed0V12<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V12<Str, ZendFfiTypeKind> {
    pub tag_name: *mut Str,
    pub kind: ZendFfiTypeKind,
}
impl<Str, ZendFfiTypeKind: Copy> Copy for C2rustunnamed20V12<Str, ZendFfiTypeKind> {}
impl<Str, ZendFfiTypeKind: Copy> Clone for C2rustunnamed20V12<Str, ZendFfiTypeKind> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V12 {
    pub d: core::ffi::c_double,
    pub u: u64,
}
impl Copy for C2rustunnamed21V12 {}
impl Clone for C2rustunnamed21V12 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V12 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed22V12 {}
impl Clone for C2rustunnamed22V12 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V13 {
    pub var_hash: *mut core::ffi::c_void,
    pub level: core::ffi::c_uint,
}
impl Copy for C2rustunnamed15V13 {}
impl Clone for C2rustunnamed15V13 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V13 {
    pub val: *mut core::ffi::c_char,
    pub len: core::ffi::c_uint,
}
impl Copy for C2rustunnamed16V13 {}
impl Clone for C2rustunnamed16V13 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V13<Str> {
    pub lval: i64,
    pub str_0: *mut Str,
}
impl<Str> Copy for C2rustunnamed17V13<Str> {}
impl<Str> Clone for C2rustunnamed17V13<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V13<Str, PhpStream, ZendFunction, PhpStreamDirent> {
    pub dirp: *mut PhpStream,
    pub sub_path: *mut Str,
    pub index: core::ffi::c_int,
    pub func_rewind: *mut ZendFunction,
    pub func_next: *mut ZendFunction,
    pub func_valid: *mut ZendFunction,
    pub entry: PhpStreamDirent,
}
impl<Str, PhpStream, ZendFunction, PhpStreamDirent: Copy> Copy for C2rustunnamed18V13<Str, PhpStream, ZendFunction, PhpStreamDirent> {}
impl<Str, PhpStream, ZendFunction, PhpStreamDirent: Copy> Clone for C2rustunnamed18V13<Str, PhpStream, ZendFunction, PhpStreamDirent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V13<TimelibSll> {
    pub type_0: core::ffi::c_uint,
    pub amount: TimelibSll,
}
impl<TimelibSll: Copy> Copy for C2rustunnamed19V13<TimelibSll> {}
impl<TimelibSll: Copy> Clone for C2rustunnamed19V13<TimelibSll> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV8<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    pub cb: *const LxbCssSyntaxCbBase,
    pub list_rules: *const LxbCssSyntaxCbListRules,
    pub at_rule: *const LxbCssSyntaxCbAtRule,
    pub qualified_rule: *const LxbCssSyntaxCbQualifiedRule,
    pub components: *const LxbCssSyntaxCbComponents,
    pub declarations: *const LxbCssSyntaxCbDeclarations,
    pub func: *const LxbCssSyntaxCbFunction,
    pub block: *const LxbCssSyntaxCbBlock,
    pub pipe: *const LxbCssSyntaxCbPipe,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Copy for C2rustunnamedV8<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Clone for C2rustunnamedV8<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V13<Magic: Copy> {
    pub m: Magic,
    pub h: [u32; 4],
}
impl<Magic: Copy> Copy for C2rustunnamed20V13<Magic> {}
impl<Magic: Copy> Clone for C2rustunnamed20V13<Magic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V13<PhpStream, PhpStreamXportCryptMethod> {
    pub session: *mut PhpStream,
    pub activate: core::ffi::c_int,
    pub method: PhpStreamXportCryptMethod,
}
impl<PhpStream, PhpStreamXportCryptMethod: Copy> Copy for C2rustunnamed21V13<PhpStream, PhpStreamXportCryptMethod> {}
impl<PhpStream, PhpStreamXportCryptMethod: Copy> Clone for C2rustunnamed21V13<PhpStream, PhpStreamXportCryptMethod> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V13 {
    pub lval: i64,
    pub dval: core::ffi::c_double,
}
impl Copy for C2rustunnamed22V13 {}
impl Clone for C2rustunnamed22V13 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V8 {
    pub _call_addr: *mut core::ffi::c_void,
    pub _syscall: core::ffi::c_int,
    pub _arch: core::ffi::c_uint,
}
impl Copy for C2rustunnamed1V8 {}
impl Clone for C2rustunnamed1V8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V8<Db> {
    pub tqe_next: *mut Db,
    pub tqe_prev: *mut *mut Db,
}
impl<Db> Copy for C2rustunnamed23V8<Db> {}
impl<Db> Clone for C2rustunnamed23V8<Db> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed24V7<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {
    pub ptr: *mut core::ffi::c_char,
    pub boolean: Asn1Boolean,
    pub asn1_string: *mut Asn1String,
    pub object: *mut Asn1Object,
    pub integer: *mut Asn1Integer,
    pub enumerated: *mut Asn1Enumerated,
    pub bit_string: *mut Asn1BitString,
    pub octet_string: *mut Asn1OctetString,
    pub printablestring: *mut Asn1Printablestring,
    pub t61string: *mut Asn1T61string,
    pub ia5string: *mut Asn1Ia5string,
    pub generalstring: *mut Asn1Generalstring,
    pub bmpstring: *mut Asn1Bmpstring,
    pub universalstring: *mut Asn1Universalstring,
    pub utctime: *mut Asn1Utctime,
    pub generalizedtime: *mut Asn1Generalizedtime,
    pub visiblestring: *mut Asn1Visiblestring,
    pub utf8string: *mut Asn1Utf8string,
    pub set: *mut Asn1String,
    pub sequence: *mut Asn1String,
    pub asn1_value: *mut Asn1Value,
}
impl<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> Copy for C2rustunnamed24V7<Asn1Boolean, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {}
impl<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> Clone for C2rustunnamed24V7<Asn1Boolean, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V5<Db> {
    pub le_next: *mut Db,
    pub le_prev: *mut *mut Db,
}
impl<Db> Copy for C2rustunnamed25V5<Db> {}
impl<Db> Clone for C2rustunnamed25V5<Db> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed34V3<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed34V3<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed34V3<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V8<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed2V8<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed2V8<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V7<Un: Copy, Int16: Copy, CdfTimestamp: Copy> {
    pub _pi_u16: u16,
    pub _pi_s16: Int16,
    pub _pi_u32: u32,
    pub _pi_s32: i32,
    pub _pi_u64: u64,
    pub _pi_s64: i64,
    pub _pi_tp: CdfTimestamp,
    pub _pi_f: core::ffi::c_float,
    pub _pi_d: core::ffi::c_double,
    pub _pi_str: Un,
}
impl<Un: Copy, Int16: Copy, CdfTimestamp: Copy> Copy for C2rustunnamed3V7<Un, Int16, CdfTimestamp> {}
impl<Un: Copy, Int16: Copy, CdfTimestamp: Copy> Clone for C2rustunnamed3V7<Un, Int16, CdfTimestamp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed4V6<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed4V6<LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed4V6<LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_5 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed5V5<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Copy for C2rustunnamed5V5<LxbCssValueNumber, LxbCssValueLength> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Clone for C2rustunnamed5V5<LxbCssValueNumber, LxbCssValueLength> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V14<Hash: Copy, Sdltypeptr: Copy> {
    pub element: Sdltypeptr,
    pub group: Sdltypeptr,
    pub content: *mut Hash,
    pub group_ref: *mut core::ffi::c_char,
}
impl<Hash: Copy, Sdltypeptr: Copy> Copy for C2rustunnamed15V14<Hash, Sdltypeptr> {}
impl<Hash: Copy, Sdltypeptr: Copy> Clone for C2rustunnamed15V14<Hash, Sdltypeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V14<Un: Copy> {
    pub _mask: u64,
    pub _s: Un,
}
impl<Un: Copy> Copy for C2rustunnamed16V14<Un> {}
impl<Un: Copy> Clone for C2rustunnamed16V14<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V14<EnumFuncStatus> {
    pub plugin_shutdown: OptRustFn1<*mut core::ffi::c_void, EnumFuncStatus>,
}
impl<EnumFuncStatus> Copy for C2rustunnamed17V14<EnumFuncStatus> {}
impl<EnumFuncStatus> Clone for C2rustunnamed17V14<EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V14<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed18V14<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed18V14<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V14<TxnLogrec> {
    pub stqh_first: *mut TxnLogrec,
    pub stqh_last: *mut *mut TxnLogrec,
}
impl<TxnLogrec> Copy for C2rustunnamed19V14<TxnLogrec> {}
impl<TxnLogrec> Clone for C2rustunnamed19V14<TxnLogrec> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV9<Un: Copy> {
    pub str_0: Un,
    pub num: core::ffi::c_ulong,
}
impl<Un: Copy> Copy for C2rustunnamedV9<Un> {}
impl<Un: Copy> Clone for C2rustunnamedV9<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V14<ZendReference, ZendObject, ZendArray> {
    pub reference: *mut ZendReference,
    pub object: *mut ZendObject,
    pub array: *mut ZendArray,
}
impl<ZendReference, ZendObject, ZendArray> Copy for C2rustunnamed20V14<ZendReference, ZendObject, ZendArray> {}
impl<ZendReference, ZendObject, ZendArray> Clone for C2rustunnamed20V14<ZendReference, ZendObject, ZendArray> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V14 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed21V14 {}
impl Clone for C2rustunnamed21V14 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V14<SyscallSlong: Copy> {
    pub ru_nswap: core::ffi::c_long,
    pub __ru_nswap_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed22V14<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed22V14<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V15<Un: Copy> {
    pub str_0: Un,
    pub num: core::ffi::c_ulong,
}
impl<Un: Copy> Copy for C2rustunnamed15V15<Un> {}
impl<Un: Copy> Clone for C2rustunnamed15V15<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V15 {
    pub no: core::ffi::c_int,
}
impl Copy for C2rustunnamed16V15 {}
impl Clone for C2rustunnamed16V15 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V15<ZendFcallInfoCache> {
    pub fcc: ZendFcallInfoCache,
}
impl<ZendFcallInfoCache: Copy> Copy for C2rustunnamed17V15<ZendFcallInfoCache> {}
impl<ZendFcallInfoCache: Copy> Clone for C2rustunnamed17V15<ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V15<PhpSerializeData> {
    pub data: *mut PhpSerializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpSerializeData> Copy for C2rustunnamed18V15<PhpSerializeData> {}
impl<PhpSerializeData> Clone for C2rustunnamed18V15<PhpSerializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V15 {
    pub val: [core::ffi::c_char; 29],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed19V15 {}
impl Clone for C2rustunnamed19V15 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV10<Un: Copy, Int16: Copy, CdfTimestamp: Copy> {
    pub _pi_u16: u16,
    pub _pi_s16: Int16,
    pub _pi_u32: u32,
    pub _pi_s32: i32,
    pub _pi_u64: u64,
    pub _pi_s64: i64,
    pub _pi_tp: CdfTimestamp,
    pub _pi_f: core::ffi::c_float,
    pub _pi_d: core::ffi::c_double,
    pub _pi_str: Un,
}
impl<Un: Copy, Int16: Copy, CdfTimestamp: Copy> Copy for C2rustunnamedV10<Un, Int16, CdfTimestamp> {}
impl<Un: Copy, Int16: Copy, CdfTimestamp: Copy> Clone for C2rustunnamedV10<Un, Int16, CdfTimestamp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V15 {
    pub i: u32,
    pub f: core::ffi::c_float,
}
impl Copy for C2rustunnamed20V15 {}
impl Clone for C2rustunnamed20V15 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V15<Zv, Rediseqtype> {
    pub type_0: Rediseqtype,
    pub zval: *mut Zv,
}
impl<Zv: Copy, Rediseqtype: Copy> Copy for C2rustunnamed21V15<Zv, Rediseqtype> {}
impl<Zv: Copy, Rediseqtype: Copy> Clone for C2rustunnamed21V15<Zv, Rediseqtype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed22V15<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed22V15<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed22V15<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V9<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {
    pub undef: *mut LxbCssAtRuleUndef,
    pub custom: *mut LxbCssAtRuleCustom,
    pub font_face: *mut LxbCssAtRuleFontFace,
    pub media: *mut LxbCssAtRuleMedia,
    pub ns: *mut LxbCssAtRuleNamespace,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> Copy for C2rustunnamed1V9<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {}
impl<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> Clone for C2rustunnamed1V9<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed2V9 {
    pub v: u32,
    pub n: *const core::ffi::c_char,
}
impl Copy for C2rustunnamed2V9 {}
impl Clone for C2rustunnamed2V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V8<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed3V8<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed3V8<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_8 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed8V2<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Copy for C2rustunnamed8V2<LxbCssValueNumber, LxbCssValueLength> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy> Clone for C2rustunnamed8V2<LxbCssValueNumber, LxbCssValueLength> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_9 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed9V2<Pid, Uid> {
    pub si_pid: Pid,
    pub si_uid: Uid,
}
impl<Pid: Copy, Uid: Copy> Copy for C2rustunnamed9V2<Pid, Uid> {}
impl<Pid: Copy, Uid: Copy> Clone for C2rustunnamed9V2<Pid, Uid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed0V13<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed0V13<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed0V13<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed23V9 {
    pub tramp: [core::ffi::c_char; 32],
    pub ftramp: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed23V9 {}
impl Clone for C2rustunnamed23V9 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V8 {
    pub type_0: *const core::ffi::c_char,
    pub time: i64,
}
impl Copy for C2rustunnamed24V8 {}
impl Clone for C2rustunnamed24V8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V6 {
    pub str_0: *const core::ffi::c_char,
    pub len: usize,
}
impl Copy for C2rustunnamed25V6 {}
impl Clone for C2rustunnamed25V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed26V4<Db> {
    pub lh_first: *mut Db,
}
impl<Db> Copy for C2rustunnamed26V4<Db> {}
impl<Db> Clone for C2rustunnamed26V4<Db> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V16<Zv> {
    pub ps_open: Zv,
    pub ps_close: Zv,
    pub ps_read: Zv,
    pub ps_write: Zv,
    pub ps_destroy: Zv,
    pub ps_gc: Zv,
    pub ps_create_sid: Zv,
    pub ps_validate_sid: Zv,
    pub ps_update_timestamp: Zv,
}
impl<Zv: Copy> Copy for C2rustunnamed15V16<Zv> {}
impl<Zv: Copy> Clone for C2rustunnamed15V16<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V16<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed16V16<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed16V16<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V16<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {
    pub stream: *mut PhpStream,
    pub context: *mut PhpStreamContext,
    pub zcontext: *mut Zv,
    pub open_mode: *mut Str,
    pub current_zval: Zv,
    pub current_line: *mut Str,
    pub max_line_len: usize,
    pub current_line_num: i64,
    pub zresource: Zv,
    pub func_getCurr: *mut ZendFunction,
    pub delimiter: core::ffi::c_char,
    pub enclosure: core::ffi::c_char,
    pub escape: core::ffi::c_int,
    pub is_escape_default: bool,
}
impl<Str, Zv: Copy, PhpStream, PhpStreamContext, ZendFunction> Copy for C2rustunnamed17V16<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {}
impl<Str, Zv: Copy, PhpStream, PhpStreamContext, ZendFunction> Clone for C2rustunnamed17V16<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V16<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed18V16<Generator> {}
impl<Generator> Clone for C2rustunnamed18V16<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V16<ZendFfiType> {
    pub type_0: *mut ZendFfiType,
    pub length: i64,
}
impl<ZendFfiType> Copy for C2rustunnamed19V16<ZendFfiType> {}
impl<ZendFfiType> Clone for C2rustunnamed19V16<ZendFfiType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV11<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamedV11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamedV11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V16<Hash: Copy> {
    pub radius: core::ffi::c_double,
    pub dimensions: *mut Hash,
}
impl<Hash: Copy> Copy for C2rustunnamed20V16<Hash> {}
impl<Hash: Copy> Clone for C2rustunnamed20V16<Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V16<Zv, ZendClassEntry, ZendObject, ZendObjectIterator> {
    pub zobject: Zv,
    pub ce: *mut ZendClassEntry,
    pub object: *mut ZendObject,
    pub iterator: *mut ZendObjectIterator,
}
impl<Zv: Copy, ZendClassEntry, ZendObject, ZendObjectIterator> Copy for C2rustunnamed21V16<Zv, ZendClassEntry, ZendObject, ZendObjectIterator> {}
impl<Zv: Copy, ZendClassEntry, ZendObject, ZendObjectIterator> Clone for C2rustunnamed21V16<Zv, ZendClassEntry, ZendObject, ZendObjectIterator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_22 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed22V16<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed22V16<Generator> {}
impl<Generator> Clone for C2rustunnamed22V16<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_error_info_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndErrorInfoXetters<StMysqlndErrorInfoMethods> {
    pub get: OptRustFn0<*mut StMysqlndErrorInfoMethods>,
    pub set: OptRustFn1<*mut StMysqlndErrorInfoMethods, ()>,
}
impl<StMysqlndErrorInfoMethods> Copy for StMndErrorInfoXetters<StMysqlndErrorInfoMethods> {}
impl<StMysqlndErrorInfoMethods> Clone for StMndErrorInfoXetters<StMysqlndErrorInfoMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_plugin_methods_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndPluginMethodsXetters<StMndObjectFactoryXetters, StMndConnectionXetters, StMndConnectionDataXetters, StMndResultXetters, StMndUnbufferedResultXetters, StMndBufferedResultXetters, StMndStmtXetters, StMndProtocolXetters, StMndPfcXetters, StMndVioXetters, StMndErrorInfoXetters, StMndCommandXetters> {
    pub object_factory: StMndObjectFactoryXetters,
    pub connection: StMndConnectionXetters,
    pub connection_data: StMndConnectionDataXetters,
    pub result: StMndResultXetters,
    pub unbuffered_result: StMndUnbufferedResultXetters,
    pub buffered_result: StMndBufferedResultXetters,
    pub statement: StMndStmtXetters,
    pub protocol: StMndProtocolXetters,
    pub pfc: StMndPfcXetters,
    pub vio: StMndVioXetters,
    pub error_info: StMndErrorInfoXetters,
    pub command: StMndCommandXetters,
}
impl<StMndObjectFactoryXetters: Copy, StMndConnectionXetters: Copy, StMndConnectionDataXetters: Copy, StMndResultXetters: Copy, StMndUnbufferedResultXetters: Copy, StMndBufferedResultXetters: Copy, StMndStmtXetters: Copy, StMndProtocolXetters: Copy, StMndPfcXetters: Copy, StMndVioXetters: Copy, StMndErrorInfoXetters: Copy, StMndCommandXetters: Copy> Copy for StMysqlndPluginMethodsXetters<StMndObjectFactoryXetters, StMndConnectionXetters, StMndConnectionDataXetters, StMndResultXetters, StMndUnbufferedResultXetters, StMndBufferedResultXetters, StMndStmtXetters, StMndProtocolXetters, StMndPfcXetters, StMndVioXetters, StMndErrorInfoXetters, StMndCommandXetters> {}
impl<StMndObjectFactoryXetters: Copy, StMndConnectionXetters: Copy, StMndConnectionDataXetters: Copy, StMndResultXetters: Copy, StMndUnbufferedResultXetters: Copy, StMndBufferedResultXetters: Copy, StMndStmtXetters: Copy, StMndProtocolXetters: Copy, StMndPfcXetters: Copy, StMndVioXetters: Copy, StMndErrorInfoXetters: Copy, StMndCommandXetters: Copy> Clone for StMysqlndPluginMethodsXetters<StMndObjectFactoryXetters, StMndConnectionXetters, StMndConnectionDataXetters, StMndResultXetters, StMndUnbufferedResultXetters, StMndBufferedResultXetters, StMndStmtXetters, StMndProtocolXetters, StMndPfcXetters, StMndVioXetters, StMndErrorInfoXetters, StMndCommandXetters> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_command_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndCommandXetters<StMysqlndCommandMethods> {
    pub get: OptRustFn0<*mut StMysqlndCommandMethods>,
    pub set: OptRustFn1<*mut StMysqlndCommandMethods, ()>,
}
impl<StMysqlndCommandMethods> Copy for StMndCommandXetters<StMysqlndCommandMethods> {}
impl<StMysqlndCommandMethods> Clone for StMndCommandXetters<StMysqlndCommandMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_vio_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndVioXetters<StMysqlndVioMethods> {
    pub get: OptRustFn0<*mut StMysqlndVioMethods>,
    pub set: OptRustFn1<*mut StMysqlndVioMethods, ()>,
}
impl<StMysqlndVioMethods> Copy for StMndVioXetters<StMysqlndVioMethods> {}
impl<StMysqlndVioMethods> Clone for StMndVioXetters<StMysqlndVioMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_pfc_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndPfcXetters<StMysqlndProtocolPacketFrameCodecMethods> {
    pub get: OptRustFn0<*mut StMysqlndProtocolPacketFrameCodecMethods>,
    pub set:
        OptRustFn1<*mut StMysqlndProtocolPacketFrameCodecMethods, ()>,
}
impl<StMysqlndProtocolPacketFrameCodecMethods> Copy for StMndPfcXetters<StMysqlndProtocolPacketFrameCodecMethods> {}
impl<StMysqlndProtocolPacketFrameCodecMethods> Clone for StMndPfcXetters<StMysqlndProtocolPacketFrameCodecMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_protocol_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndProtocolXetters<StMysqlndProtocolPayloadDecoderFactoryMethods> {
    pub get:
        OptRustFn0<*mut StMysqlndProtocolPayloadDecoderFactoryMethods>,
    pub set: OptRustFn1<*mut StMysqlndProtocolPayloadDecoderFactoryMethods, ()>,
}
impl<StMysqlndProtocolPayloadDecoderFactoryMethods> Copy for StMndProtocolXetters<StMysqlndProtocolPayloadDecoderFactoryMethods> {}
impl<StMysqlndProtocolPayloadDecoderFactoryMethods> Clone for StMndProtocolXetters<StMysqlndProtocolPayloadDecoderFactoryMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_stmt_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndStmtXetters<StMysqlndStmtMethods> {
    pub get: OptRustFn0<*mut StMysqlndStmtMethods>,
    pub set: OptRustFn1<*mut StMysqlndStmtMethods, ()>,
}
impl<StMysqlndStmtMethods> Copy for StMndStmtXetters<StMysqlndStmtMethods> {}
impl<StMysqlndStmtMethods> Clone for StMndStmtXetters<StMysqlndStmtMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_buffered_result_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndBufferedResultXetters<StMysqlndResultBufferedMethods> {
    pub get: OptRustFn0<*mut StMysqlndResultBufferedMethods>,
    pub set: OptRustFn1<*mut StMysqlndResultBufferedMethods, ()>,
}
impl<StMysqlndResultBufferedMethods> Copy for StMndBufferedResultXetters<StMysqlndResultBufferedMethods> {}
impl<StMysqlndResultBufferedMethods> Clone for StMndBufferedResultXetters<StMysqlndResultBufferedMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_unbuffered_result_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndUnbufferedResultXetters<StMysqlndResultUnbufferedMethods> {
    pub get: OptRustFn0<*mut StMysqlndResultUnbufferedMethods>,
    pub set: OptRustFn1<*mut StMysqlndResultUnbufferedMethods, ()>,
}
impl<StMysqlndResultUnbufferedMethods> Copy for StMndUnbufferedResultXetters<StMysqlndResultUnbufferedMethods> {}
impl<StMysqlndResultUnbufferedMethods> Clone for StMndUnbufferedResultXetters<StMysqlndResultUnbufferedMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_result_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndResultXetters<StMysqlndResMethods> {
    pub get: OptRustFn0<*mut StMysqlndResMethods>,
    pub set: OptRustFn1<*mut StMysqlndResMethods, ()>,
}
impl<StMysqlndResMethods> Copy for StMndResultXetters<StMysqlndResMethods> {}
impl<StMysqlndResMethods> Clone for StMndResultXetters<StMysqlndResMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_connection_data_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndConnectionDataXetters<StMysqlndConnDataMethods> {
    pub get: OptRustFn0<*mut StMysqlndConnDataMethods>,
    pub set: OptRustFn1<*mut StMysqlndConnDataMethods, ()>,
}
impl<StMysqlndConnDataMethods> Copy for StMndConnectionDataXetters<StMysqlndConnDataMethods> {}
impl<StMysqlndConnDataMethods> Clone for StMndConnectionDataXetters<StMysqlndConnDataMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_connection_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndConnectionXetters<StMysqlndConnMethods> {
    pub get: OptRustFn0<*mut StMysqlndConnMethods>,
    pub set: OptRustFn1<*mut StMysqlndConnMethods, ()>,
}
impl<StMysqlndConnMethods> Copy for StMndConnectionXetters<StMysqlndConnMethods> {}
impl<StMysqlndConnMethods> Clone for StMndConnectionXetters<StMysqlndConnMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mnd_object_factory_xetters (shared layout, round 83).
#[repr(C)]
pub struct StMndObjectFactoryXetters<StMysqlndObjectFactoryMethods> {
    pub get: OptRustFn0<*mut StMysqlndObjectFactoryMethods>,
    pub set: OptRustFn1<*mut StMysqlndObjectFactoryMethods, ()>,
}
impl<StMysqlndObjectFactoryMethods> Copy for StMndObjectFactoryXetters<StMysqlndObjectFactoryMethods> {}
impl<StMysqlndObjectFactoryMethods> Clone for StMndObjectFactoryXetters<StMysqlndObjectFactoryMethods> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_jit_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendJitGlobals<ZendSymNode, ZendJitTraceRec, ZendJitTraceStackFrame, ZendOp> {
    pub enabled: bool,
    pub on: bool,
    pub trigger: u8,
    pub opt_level: u8,
    pub opt_flags: u32,
    pub options: *const core::ffi::c_char,
    pub buffer_size: i64,
    pub debug: i64,
    pub bisect_limit: i64,
    pub prof_threshold: core::ffi::c_double,
    pub max_root_traces: i64,
    pub max_side_traces: i64,
    pub max_exit_counters: i64,
    pub hot_loop: i64,
    pub hot_func: i64,
    pub hot_return: i64,
    pub hot_side_exit: i64,
    pub blacklist_root_trace: i64,
    pub blacklist_side_trace: i64,
    pub max_loop_unrolls: i64,
    pub max_recursive_calls: i64,
    pub max_recursive_returns: i64,
    pub max_polymorphic_calls: i64,
    pub max_trace_length: i64,
    pub symbols: *mut ZendSymNode,
    pub tracing: bool,
    pub current_trace: *mut ZendJitTraceRec,
    pub current_frame: *mut ZendJitTraceStackFrame,
    pub bad_root_cache_opline: [*const ZendOp; 64],
    pub bad_root_cache_count: [u8; 64],
    pub bad_root_cache_stop: [u8; 64],
    pub bad_root_slot: u32,
    pub exit_counters: *mut u8,
}
impl<ZendSymNode, ZendJitTraceRec, ZendJitTraceStackFrame, ZendOp> Copy for ZendJitGlobals<ZendSymNode, ZendJitTraceRec, ZendJitTraceStackFrame, ZendOp> {}
impl<ZendSymNode, ZendJitTraceRec, ZendJitTraceStackFrame, ZendOp> Clone for ZendJitGlobals<ZendSymNode, ZendJitTraceRec, ZendJitTraceStackFrame, ZendOp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_jit_trace_stack_frame (shared layout, round 83).
#[repr(C)]
pub struct ZendJitTraceStackFrame {
    _private: [u8; 0],
}
impl Copy for ZendJitTraceStackFrame {}
impl Clone for ZendJitTraceStackFrame {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_jit_trace_rec (shared layout, round 83).
#[repr(C)]
pub struct ZendJitTraceRec {
    _private: [u8; 0],
}
impl Copy for ZendJitTraceRec {}
impl Clone for ZendJitTraceRec {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sym_node (shared layout, round 83).
#[repr(C)]
pub struct SymNode {
    _private: [u8; 0],
}
impl Copy for SymNode {}
impl Clone for SymNode {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_msgpack_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendMsgpackGlobals<Un> {
    pub error_display: bool,
    pub php_only: bool,
    pub assoc: bool,
    pub illegal_key_insert: bool,
    pub use_str8_serialization: bool,
    pub force_f32: bool,
    pub serialize: Un,
}
impl<Un: Copy> Copy for ZendMsgpackGlobals<Un> {}
impl<Un: Copy> Clone for ZendMsgpackGlobals<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_engine (shared layout, round 83).
#[repr(C)]
pub struct PhpRandomEngine<PhpRandomAlgoWithState, ZendObject> {
    pub engine: PhpRandomAlgoWithState,
    pub std: ZendObject,
}
impl<PhpRandomAlgoWithState: Copy, ZendObject: Copy> Copy for PhpRandomEngine<PhpRandomAlgoWithState, ZendObject> {}
impl<PhpRandomAlgoWithState: Copy, ZendObject: Copy> Clone for PhpRandomEngine<PhpRandomAlgoWithState, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_random_bytes_insecure_state (shared layout, round 83).
#[repr(C)]
pub union ZendRandomBytesInsecureState<ZendMaxAlign: Copy> {
    pub align: ZendMaxAlign,
    pub opaque: [u64; 5],
}
impl<ZendMaxAlign: Copy> Copy for ZendRandomBytesInsecureState<ZendMaxAlign> {}
impl<ZendMaxAlign: Copy> Clone for ZendRandomBytesInsecureState<ZendMaxAlign> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_gc_status (shared layout, round 83).
#[repr(C)]
pub struct ZendGcStatus<ZendHrtime> {
    pub active: bool,
    pub gc_protected: bool,
    pub full: bool,
    pub runs: u32,
    pub collected: u32,
    pub threshold: u32,
    pub buf_size: u32,
    pub num_roots: u32,
    pub application_time: ZendHrtime,
    pub collector_time: ZendHrtime,
    pub dtor_time: ZendHrtime,
    pub free_time: ZendHrtime,
}
impl<ZendHrtime: Copy> Copy for ZendGcStatus<ZendHrtime> {}
impl<ZendHrtime: Copy> Clone for ZendGcStatus<ZendHrtime> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_multibyte_functions (shared layout, round 83).
#[repr(C)]
pub struct ZendMultibyteFunctions<ZendEncodingFetcher, ZendEncodingNameGetter, ZendEncodingLexerCompatibilityChecker, ZendEncodingDetector, ZendEncodingConverter, ZendEncodingListParser, ZendEncodingInternalEncodingGetter, ZendEncodingInternalEncodingSetter> {
    pub provider_name: *const core::ffi::c_char,
    pub encoding_fetcher: ZendEncodingFetcher,
    pub encoding_name_getter: ZendEncodingNameGetter,
    pub lexer_compatibility_checker: ZendEncodingLexerCompatibilityChecker,
    pub encoding_detector: ZendEncodingDetector,
    pub encoding_converter: ZendEncodingConverter,
    pub encoding_list_parser: ZendEncodingListParser,
    pub internal_encoding_getter: ZendEncodingInternalEncodingGetter,
    pub internal_encoding_setter: ZendEncodingInternalEncodingSetter,
}
impl<ZendEncodingFetcher: Copy, ZendEncodingNameGetter: Copy, ZendEncodingLexerCompatibilityChecker: Copy, ZendEncodingDetector: Copy, ZendEncodingConverter: Copy, ZendEncodingListParser: Copy, ZendEncodingInternalEncodingGetter: Copy, ZendEncodingInternalEncodingSetter: Copy> Copy for ZendMultibyteFunctions<ZendEncodingFetcher, ZendEncodingNameGetter, ZendEncodingLexerCompatibilityChecker, ZendEncodingDetector, ZendEncodingConverter, ZendEncodingListParser, ZendEncodingInternalEncodingGetter, ZendEncodingInternalEncodingSetter> {}
impl<ZendEncodingFetcher: Copy, ZendEncodingNameGetter: Copy, ZendEncodingLexerCompatibilityChecker: Copy, ZendEncodingDetector: Copy, ZendEncodingConverter: Copy, ZendEncodingListParser: Copy, ZendEncodingInternalEncodingGetter: Copy, ZendEncodingInternalEncodingSetter: Copy> Clone for ZendMultibyteFunctions<ZendEncodingFetcher, ZendEncodingNameGetter, ZendEncodingLexerCompatibilityChecker, ZendEncodingDetector, ZendEncodingConverter, ZendEncodingListParser, ZendEncodingInternalEncodingGetter, ZendEncodingInternalEncodingSetter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_syntax_highlighter_ini (shared layout, round 83).
#[repr(C)]
pub struct ZendSyntaxHighlighterIni {
    pub highlight_html: *mut core::ffi::c_char,
    pub highlight_comment: *mut core::ffi::c_char,
    pub highlight_default: *mut core::ffi::c_char,
    pub highlight_string: *mut core::ffi::c_char,
    pub highlight_keyword: *mut core::ffi::c_char,
}
impl Copy for ZendSyntaxHighlighterIni {}
impl Clone for ZendSyntaxHighlighterIni {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ast_op_array (shared layout, round 83).
#[repr(C)]
pub struct ZendAstOpArray<OpArray, ZendAstKind, ZendAstAttr> {
    pub kind: ZendAstKind,
    pub attr: ZendAstAttr,
    pub lineno: u32,
    pub op_array: *mut OpArray,
}
impl<OpArray, ZendAstKind: Copy, ZendAstAttr: Copy> Copy for ZendAstOpArray<OpArray, ZendAstKind, ZendAstAttr> {}
impl<OpArray, ZendAstKind: Copy, ZendAstAttr: Copy> Clone for ZendAstOpArray<OpArray, ZendAstKind, ZendAstAttr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ast_fcc (shared layout, round 83).
#[repr(C)]
pub struct ZendAstFcc<ZendAstKind, ZendAstAttr, ZendFunction> {
    pub kind: ZendAstKind,
    pub attr: ZendAstAttr,
    pub lineno: u32,
    pub fptr__ptr: *mut ZendFunction,
}
impl<ZendAstKind: Copy, ZendAstAttr: Copy, ZendFunction> Copy for ZendAstFcc<ZendAstKind, ZendAstAttr, ZendFunction> {}
impl<ZendAstKind: Copy, ZendAstAttr: Copy, ZendFunction> Clone for ZendAstFcc<ZendAstKind, ZendAstAttr, ZendFunction> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_type (shared layout, round 83).
#[repr(C)]
pub struct ZendTypeV2 {
    pub ptr: *mut core::ffi::c_void,
    pub type_mask: u32,
    pub _pad: u32,
}
impl Copy for ZendTypeV2 {}
impl Clone for ZendTypeV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_internal_arg_info (shared layout, round 83).
#[repr(C)]
pub struct ZendInternalArgInfoV2<ZendType> {
    pub name: *const core::ffi::c_char,
    pub type_0: ZendType,
    pub default_value: *const core::ffi::c_char,
}
impl<ZendType: Copy> Copy for ZendInternalArgInfoV2<ZendType> {}
impl<ZendType: Copy> Clone for ZendInternalArgInfoV2<ZendType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisCachedCluster (shared layout, round 83).
#[repr(C)]
pub struct Rediscachedcluster<Str, Rediscachedmaster> {
    pub hash: *mut Str,
    pub master: *mut Rediscachedmaster,
    pub count: usize,
}
impl<Str, Rediscachedmaster> Copy for Rediscachedcluster<Str, Rediscachedmaster> {}
impl<Str, Rediscachedmaster> Clone for Rediscachedcluster<Str, Rediscachedmaster> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisCachedMaster (shared layout, round 83).
#[repr(C)]
pub struct Rediscachedmaster<Rediscachedhost, Redisslotrange> {
    pub host: Rediscachedhost,
    pub slot: *mut Redisslotrange,
    pub slots: usize,
    pub slave: *mut Rediscachedhost,
    pub slaves: usize,
}
impl<Rediscachedhost: Copy, Redisslotrange> Copy for Rediscachedmaster<Rediscachedhost, Redisslotrange> {}
impl<Rediscachedhost: Copy, Redisslotrange> Clone for Rediscachedmaster<Rediscachedhost, Redisslotrange> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisCachedHost (shared layout, round 83).
#[repr(C)]
pub struct Rediscachedhost<Str> {
    pub addr: *mut Str,
    pub port: core::ffi::c_ushort,
}
impl<Str> Copy for Rediscachedhost<Str> {}
impl<Str> Clone for Rediscachedhost<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisSlotRange (shared layout, round 83).
#[repr(C)]
pub struct Redisslotrange {
    pub low: core::ffi::c_ushort,
    pub high: core::ffi::c_ushort,
}
impl Copy for Redisslotrange {}
impl Clone for Redisslotrange {
    fn clone(&self) -> Self {
        *self
    }
}

/// redis_object (shared layout, round 83).
#[repr(C)]
pub struct RedisObject<Redissock, ZendObject> {
    pub sock: *mut Redissock,
    pub std: ZendObject,
}
impl<Redissock, ZendObject: Copy> Copy for RedisObject<Redissock, ZendObject> {}
impl<Redissock, ZendObject: Copy> Clone for RedisObject<Redissock, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _apc_cache_t (shared layout, round 83).
#[repr(C)]
pub struct ApcCache<ApcCacheHeader, Uintptr, ApcSma, ApcSerializer> {
    pub header: *mut ApcCacheHeader,
    pub slots: *mut Uintptr,
    pub sma: *mut ApcSma,
    pub serializer: *mut ApcSerializer,
    pub nslots: usize,
    pub gc_ttl: i64,
    pub ttl: i64,
    pub expunge_threshold: core::ffi::c_double,
    pub defend: bool,
}
impl<ApcCacheHeader, Uintptr, ApcSma, ApcSerializer> Copy for ApcCache<ApcCacheHeader, Uintptr, ApcSma, ApcSerializer> {}
impl<ApcCacheHeader, Uintptr, ApcSma, ApcSerializer> Clone for ApcCache<ApcCacheHeader, Uintptr, ApcSma, ApcSerializer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _apc_cache_header_t (shared layout, round 83).
#[repr(C)]
pub struct ApcCacheHeader<ApcLock, Time, ApcCacheSlamKey, Uintptr> {
    pub lock: ApcLock,
    pub nhits: i64,
    pub nmisses: i64,
    pub ninserts: i64,
    pub ncleanups: i64,
    pub ndefragmentations: i64,
    pub nexpunges: i64,
    pub nentries: i64,
    pub mem_size: i64,
    pub stime: Time,
    pub lastkey: ApcCacheSlamKey,
    pub gc: Uintptr,
}
impl<ApcLock: Copy, Time: Copy, ApcCacheSlamKey: Copy, Uintptr: Copy> Copy for ApcCacheHeader<ApcLock, Time, ApcCacheSlamKey, Uintptr> {}
impl<ApcLock: Copy, Time: Copy, ApcCacheSlamKey: Copy, Uintptr: Copy> Clone for ApcCacheHeader<ApcLock, Time, ApcCacheSlamKey, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// apc_cache_slam_key_t (shared layout, round 83).
#[repr(C)]
pub struct ApcCacheSlamKey<Time, Pid> {
    pub hash: u64,
    pub len: usize,
    pub mtime: Time,
    pub owner_pid: Pid,
}
impl<Time: Copy, Pid: Copy> Copy for ApcCacheSlamKey<Time, Pid> {}
impl<Time: Copy, Pid: Copy> Clone for ApcCacheSlamKey<Time, Pid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _PixelIterator (shared layout, round 83).
#[repr(C)]
pub struct Pixeliterator {
    _private: [u8; 0],
}
impl Copy for Pixeliterator {}
impl Clone for Pixeliterator {
    fn clone(&self) -> Self {
        *self
    }
}

/// _DrawingWand (shared layout, round 83).
#[repr(C)]
pub struct Drawingwand {
    _private: [u8; 0],
}
impl Copy for Drawingwand {}
impl Clone for Drawingwand {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_imagickdraw_object (shared layout, round 83).
#[repr(C)]
pub struct PhpImagickdrawObject<Drawingwand, ZendObject> {
    pub drawing_wand: *mut Drawingwand,
    pub zo: ZendObject,
}
impl<Drawingwand, ZendObject: Copy> Copy for PhpImagickdrawObject<Drawingwand, ZendObject> {}
impl<Drawingwand, ZendObject: Copy> Clone for PhpImagickdrawObject<Drawingwand, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pg_result (shared layout, round 83).
#[repr(C)]
pub struct PgResult {
    _private: [u8; 0],
}
impl Copy for PgResult {}
impl Clone for PgResult {
    fn clone(&self) -> Self {
        *self
    }
}

/// pg_conn (shared layout, round 83).
#[repr(C)]
pub struct PgConn {
    _private: [u8; 0],
}
impl Copy for PgConn {}
impl Clone for PgConn {
    fn clone(&self) -> Self {
        *self
    }
}

/// sqlite3 (shared layout, round 83).
#[repr(C)]
pub struct Sqlite3 {
    _private: [u8; 0],
}
impl Copy for Sqlite3 {}
impl Clone for Sqlite3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// ossl_lib_ctx_st (shared layout, round 83).
#[repr(C)]
pub struct OsslLibCtxSt {
    _private: [u8; 0],
}
impl Copy for OsslLibCtxSt {}
impl Clone for OsslLibCtxSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// ASN1_VALUE_st (shared layout, round 83).
#[repr(C)]
pub struct Asn1ValueSt {
    _private: [u8; 0],
}
impl Copy for Asn1ValueSt {}
impl Clone for Asn1ValueSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// asn1_object_st (shared layout, round 83).
#[repr(C)]
pub struct Asn1ObjectSt {
    _private: [u8; 0],
}
impl Copy for Asn1ObjectSt {}
impl Clone for Asn1ObjectSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// evp_md_st (shared layout, round 83).
#[repr(C)]
pub struct EvpMdSt {
    _private: [u8; 0],
}
impl Copy for EvpMdSt {}
impl Clone for EvpMdSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// stack_st_X509 (shared layout, round 83).
#[repr(C)]
pub struct StackStX509 {
    _private: [u8; 0],
}
impl Copy for StackStX509 {}
impl Clone for StackStX509 {
    fn clone(&self) -> Self {
        *self
    }
}

/// asn1_string_st (shared layout, round 83).
#[repr(C)]
pub struct Asn1StringSt {
    pub length: core::ffi::c_int,
    pub type_0: core::ffi::c_int,
    pub data: *mut core::ffi::c_uchar,
    pub flags: core::ffi::c_long,
}
impl Copy for Asn1StringSt {}
impl Clone for Asn1StringSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// asn1_type_st (shared layout, round 83).
#[repr(C)]
pub struct Asn1TypeSt<Un> {
    pub type_0: core::ffi::c_int,
    pub value: Un,
}
impl<Un: Copy> Copy for Asn1TypeSt<Un> {}
impl<Un: Copy> Clone for Asn1TypeSt<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// event (shared layout, round 83).
#[repr(C)]
pub struct Event {
    _private: [u8; 0],
}
impl Copy for Event {}
impl Clone for Event {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEvent<Zv, Hash, ZendObject, ZendResource, PhpEventCallback> {
    pub event: *mut Event,
    pub base_obj: *mut ZendObject,
    pub stream_res: *mut ZendResource,
    pub data: Zv,
    pub cb: PhpEventCallback,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Zv: Copy, Hash: Copy, ZendObject: Copy, ZendResource, PhpEventCallback: Copy> Copy for PhpEvent<Zv, Hash, ZendObject, ZendResource, PhpEventCallback> {}
impl<Zv: Copy, Hash: Copy, ZendObject: Copy, ZendResource, PhpEventCallback: Copy> Clone for PhpEvent<Zv, Hash, ZendObject, ZendResource, PhpEventCallback> {
    fn clone(&self) -> Self {
        *self
    }
}

/// evdns_base (shared layout, round 83).
#[repr(C)]
pub struct EvdnsBase {
    _private: [u8; 0],
}
impl Copy for EvdnsBase {}
impl Clone for EvdnsBase {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_dns_base_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventDnsBase<Hash, EvdnsBase, ZendObject> {
    pub dns_base: *mut EvdnsBase,
    pub base_obj: *mut ZendObject,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, EvdnsBase, ZendObject: Copy> Copy for PhpEventDnsBase<Hash, EvdnsBase, ZendObject> {}
impl<Hash: Copy, EvdnsBase, ZendObject: Copy> Clone for PhpEventDnsBase<Hash, EvdnsBase, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_bevent_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventBevent<Zv, Hash, Bufferevent, PhpEventCallback, ZendObject> {
    pub bevent: *mut Bufferevent,
    pub _internal: core::ffi::c_int,
    pub self_0: Zv,
    pub data: Zv,
    pub input: Zv,
    pub output: Zv,
    pub base: Zv,
    pub cb_read: PhpEventCallback,
    pub cb_write: PhpEventCallback,
    pub cb_event: PhpEventCallback,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Zv: Copy, Hash: Copy, Bufferevent, PhpEventCallback: Copy, ZendObject: Copy> Copy for PhpEventBevent<Zv, Hash, Bufferevent, PhpEventCallback, ZendObject> {}
impl<Zv: Copy, Hash: Copy, Bufferevent, PhpEventCallback: Copy, ZendObject: Copy> Clone for PhpEventBevent<Zv, Hash, Bufferevent, PhpEventCallback, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// evhttp_request (shared layout, round 83).
#[repr(C)]
pub struct EvhttpRequest {
    _private: [u8; 0],
}
impl Copy for EvhttpRequest {}
impl Clone for EvhttpRequest {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_event_http_req_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventHttpReq<Zv, Hash, EvhttpRequest, PhpEventCallback, ZendObject> {
    pub ptr: *mut EvhttpRequest,
    pub internal: bool,
    pub self_0: Zv,
    pub data: Zv,
    pub cb: PhpEventCallback,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Zv: Copy, Hash: Copy, EvhttpRequest, PhpEventCallback: Copy, ZendObject: Copy> Copy for PhpEventHttpReq<Zv, Hash, EvhttpRequest, PhpEventCallback, ZendObject> {}
impl<Zv: Copy, Hash: Copy, EvhttpRequest, PhpEventCallback: Copy, ZendObject: Copy> Clone for PhpEventHttpReq<Zv, Hash, EvhttpRequest, PhpEventCallback, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// evbuffer (shared layout, round 83).
#[repr(C)]
pub struct Evbuffer {
    _private: [u8; 0],
}
impl Copy for Evbuffer {}
impl Clone for Evbuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_buffer_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventBuffer<Hash, Evbuffer, ZendObject> {
    pub internal: bool,
    pub buf: *mut Evbuffer,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, Evbuffer, ZendObject: Copy> Copy for PhpEventBuffer<Hash, Evbuffer, ZendObject> {}
impl<Hash: Copy, Evbuffer, ZendObject: Copy> Clone for PhpEventBuffer<Hash, Evbuffer, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_xml_attribute (shared layout, round 83).
#[repr(C)]
pub struct XdebugXmlAttribute {
    pub name: *mut core::ffi::c_char,
    pub name_len: core::ffi::c_int,
    pub value: *mut XdebugStr,
    pub next: *mut Self,
    pub free_name: core::ffi::c_int,
}
impl Copy for XdebugXmlAttribute {}
impl Clone for XdebugXmlAttribute {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_xml_text_node (shared layout, round 83).
#[repr(C)]
pub struct XdebugXmlTextNode {
    pub text: *mut core::ffi::c_char,
    pub free_value: core::ffi::c_int,
    pub encode: core::ffi::c_int,
    pub text_len: core::ffi::c_int,
}
impl Copy for XdebugXmlTextNode {}
impl Clone for XdebugXmlTextNode {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_xml_node (shared layout, round 83).
#[repr(C)]
pub struct XdebugXmlNode<XdebugXmlTextNode, XdebugXmlAttribute> {
    pub tag: *mut core::ffi::c_char,
    pub text: *mut XdebugXmlTextNode,
    pub attribute: *mut XdebugXmlAttribute,
    pub child: *mut Self,
    pub next: *mut Self,
    pub free_tag: core::ffi::c_int,
}
impl<XdebugXmlTextNode, XdebugXmlAttribute> Copy for XdebugXmlNode<XdebugXmlTextNode, XdebugXmlAttribute> {}
impl<XdebugXmlTextNode, XdebugXmlAttribute> Clone for XdebugXmlNode<XdebugXmlTextNode, XdebugXmlAttribute> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlSaveCtxt (shared layout, round 83).
#[repr(C)]
pub struct Xmlsavectxt {
    _private: [u8; 0],
}
impl Copy for Xmlsavectxt {}
impl Clone for Xmlsavectxt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_sockets_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendSocketsGlobals {
    pub last_error: core::ffi::c_int,
    pub strerror_buf: *mut core::ffi::c_char,
}
impl Copy for ZendSocketsGlobals {}
impl Clone for ZendSocketsGlobals {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdl (shared layout, round 83).
#[repr(C)]
pub struct Sdl<Hash> {
    pub functions: Hash,
    pub types: *mut Hash,
    pub elements: *mut Hash,
    pub encoders: *mut Hash,
    pub bindings: *mut Hash,
    pub requests: *mut Hash,
    pub groups: *mut Hash,
    pub target_ns: *mut core::ffi::c_char,
    pub source: *mut core::ffi::c_char,
    pub is_persistent: bool,
}
impl<Hash: Copy> Copy for Sdl<Hash> {}
impl<Hash: Copy> Clone for Sdl<Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlAttribute (shared layout, round 83).
#[repr(C)]
pub struct Sdlattribute<Hash, Sdlform, Sdluse, Encodeptr> {
    pub name: *mut core::ffi::c_char,
    pub namens: *mut core::ffi::c_char,
    pub ref_0: *mut core::ffi::c_char,
    pub def: *mut core::ffi::c_char,
    pub fixed: *mut core::ffi::c_char,
    pub form: Sdlform,
    pub use_0: Sdluse,
    pub extraAttributes: *mut Hash,
    pub encode: Encodeptr,
}
impl<Hash: Copy, Sdlform: Copy, Sdluse: Copy, Encodeptr: Copy> Copy for Sdlattribute<Hash, Sdlform, Sdluse, Encodeptr> {}
impl<Hash: Copy, Sdlform: Copy, Sdluse: Copy, Encodeptr: Copy> Clone for Sdlattribute<Hash, Sdlform, Sdluse, Encodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlExtraAttribute (shared layout, round 83).
#[repr(C)]
pub struct Sdlextraattribute {
    pub ns: *mut core::ffi::c_char,
    pub val: *mut core::ffi::c_char,
}
impl Copy for Sdlextraattribute {}
impl Clone for Sdlextraattribute {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phar_entry_data (shared layout, round 83).
#[repr(C)]
pub struct PharEntryData<PharArchiveData, PhpStream, ZendOff, PharEntryInfo> {
    pub phar: *mut PharArchiveData,
    pub fp: *mut PhpStream,
    pub position: ZendOff,
    pub zero: ZendOff,
    pub internal_file: *mut PharEntryInfo,
}
impl<PharArchiveData, PhpStream, ZendOff: Copy, PharEntryInfo> Copy for PharEntryData<PharArchiveData, PhpStream, ZendOff, PharEntryInfo> {}
impl<PharArchiveData, PhpStream, ZendOff: Copy, PharEntryInfo> Clone for PharEntryData<PharArchiveData, PhpStream, ZendOff, PharEntryInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _mysqli_property_entry (shared layout, round 83).
#[repr(C)]
pub struct MysqliPropertyEntry<Zv, MysqliObject, ZendResult> {
    pub pname: *const core::ffi::c_char,
    pub pname_length: usize,
    pub r_func: OptRustFn3<*mut MysqliObject, *mut Zv, bool, ZendResult>,
    pub w_func: OptRustFn2<*mut MysqliObject, *mut Zv, ZendResult>,
}
impl<Zv: Copy, MysqliObject, ZendResult> Copy for MysqliPropertyEntry<Zv, MysqliObject, ZendResult> {}
impl<Zv: Copy, MysqliObject, ZendResult> Clone for MysqliPropertyEntry<Zv, MysqliObject, ZendResult> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_reverse_api (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndReverseApi<Zv, ZendModuleEntry, Mysqlnd> {
    pub module: *mut ZendModuleEntry,
    pub conversion_cb: OptRustFn1<*mut Zv, *mut Mysqlnd>,
}
impl<Zv: Copy, ZendModuleEntry, Mysqlnd> Copy for StMysqlndReverseApi<Zv, ZendModuleEntry, Mysqlnd> {}
impl<Zv: Copy, ZendModuleEntry, Mysqlnd> Clone for StMysqlndReverseApi<Zv, ZendModuleEntry, Mysqlnd> {
    fn clone(&self) -> Self {
        *self
    }
}

/// MY_MYSQL (shared layout, round 83).
#[repr(C)]
pub struct MyMysql<Str, Zv, Mysqlnd, PhpStream> {
    pub mysql: *mut Mysqlnd,
    pub hash_key: *mut Str,
    pub li_read: Zv,
    pub li_stream: *mut PhpStream,
    pub multi_query: core::ffi::c_uint,
    pub persistent: bool,
    pub async_result_fetch_type: core::ffi::c_int,
}
impl<Str, Zv: Copy, Mysqlnd, PhpStream> Copy for MyMysql<Str, Zv, Mysqlnd, PhpStream> {}
impl<Str, Zv: Copy, Mysqlnd, PhpStream> Clone for MyMysql<Str, Zv, Mysqlnd, PhpStream> {
    fn clone(&self) -> Self {
        *self
    }
}

/// MY_STMT (shared layout, round 83).
#[repr(C)]
pub struct MyStmt<MysqlndStmt, BindBuffer> {
    pub stmt: *mut MysqlndStmt,
    pub param: BindBuffer,
    pub result: BindBuffer,
    pub query: *mut core::ffi::c_char,
}
impl<MysqlndStmt, BindBuffer: Copy> Copy for MyStmt<MysqlndStmt, BindBuffer> {}
impl<MysqlndStmt, BindBuffer: Copy> Clone for MyStmt<MysqlndStmt, BindBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// BIND_BUFFER (shared layout, round 83).
#[repr(C)]
pub struct BindBuffer<Zv, VarBuffer> {
    pub var_cnt: core::ffi::c_uint,
    pub buf: *mut VarBuffer,
    pub vars: *mut Zv,
    pub is_null: *mut bool,
}
impl<Zv: Copy, VarBuffer> Copy for BindBuffer<Zv, VarBuffer> {}
impl<Zv: Copy, VarBuffer> Clone for BindBuffer<Zv, VarBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// VAR_BUFFER (shared layout, round 83).
#[repr(C)]
pub struct VarBuffer {
    pub val: *mut core::ffi::c_char,
    pub buflen: u64,
    pub output_len: u64,
    pub type_0: u64,
}
impl Copy for VarBuffer {}
impl Clone for VarBuffer {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_data_src_parser (shared layout, round 83).
#[repr(C)]
pub struct PdoDataSrcParser {
    pub optname: *const core::ffi::c_char,
    pub optval: *mut core::ffi::c_char,
    pub freeme: core::ffi::c_int,
}
impl Copy for PdoDataSrcParser {}
impl Clone for PdoDataSrcParser {
    fn clone(&self) -> Self {
        *self
    }
}

/// _mbfl_string (shared layout, round 83).
#[repr(C)]
pub struct MbflString<MbflEncoding> {
    pub encoding: *const MbflEncoding,
    pub val: *mut core::ffi::c_uchar,
    pub len: usize,
}
impl<MbflEncoding> Copy for MbflString<MbflEncoding> {}
impl<MbflEncoding> Clone for MbflString<MbflEncoding> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_shared_memory_handlers (shared layout, round 83).
#[repr(C)]
pub struct ZendSharedMemoryHandlers<CreateSegments, DetachSegment> {
    pub create_segments: CreateSegments,
    pub detach_segment: DetachSegment,
    pub segment_type_size: OptRustFn0<usize>,
}
impl<CreateSegments: Copy, DetachSegment: Copy> Copy for ZendSharedMemoryHandlers<CreateSegments, DetachSegment> {}
impl<CreateSegments: Copy, DetachSegment: Copy> Clone for ZendSharedMemoryHandlers<CreateSegments, DetachSegment> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_shared_memory_state (shared layout, round 83).
#[repr(C)]
pub struct ZendSharedMemoryState {
    pub positions: *mut usize,
    pub shared_free: usize,
}
impl Copy for ZendSharedMemoryState {}
impl Clone for ZendSharedMemoryState {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_smm_shared_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendSmmSharedGlobals<ZendSharedSegment, ZendSharedMemoryState> {
    pub shared_segments: *mut *mut ZendSharedSegment,
    pub shared_segments_count: core::ffi::c_int,
    pub shared_free: usize,
    pub wasted_shared_memory: usize,
    pub memory_exhausted: bool,
    pub shared_memory_state: ZendSharedMemoryState,
    pub app_shared_globals: *mut core::ffi::c_void,
    pub reserved: *mut core::ffi::c_void,
    pub reserved_size: usize,
}
impl<ZendSharedSegment, ZendSharedMemoryState: Copy> Copy for ZendSmmSharedGlobals<ZendSharedSegment, ZendSharedMemoryState> {}
impl<ZendSharedSegment, ZendSharedMemoryState: Copy> Clone for ZendSmmSharedGlobals<ZendSharedSegment, ZendSharedMemoryState> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _align_test (shared layout, round 83).
#[repr(C)]
pub union AlignTest {
    pub ptr: *mut core::ffi::c_void,
    pub dbl: core::ffi::c_double,
    pub lng: i64,
}
impl Copy for AlignTest {}
impl Clone for AlignTest {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_dfg (shared layout, round 83).
#[repr(C)]
pub struct ZendDfg<ZendBitset> {
    pub vars: core::ffi::c_int,
    pub size: u32,
    pub tmp: ZendBitset,
    pub def: ZendBitset,
    pub use_0: ZendBitset,
    pub in_0: ZendBitset,
    pub out: ZendBitset,
}
impl<ZendBitset: Copy> Copy for ZendDfg<ZendBitset> {}
impl<ZendBitset: Copy> Clone for ZendDfg<ZendBitset> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_utility_values (shared layout, round 83).
#[repr(C)]
pub struct ZendUtilityValues {
    pub html_errors: bool,
}
impl Copy for ZendUtilityValues {}
impl Clone for ZendUtilityValues {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_worklist_stack (shared layout, round 83).
#[repr(C)]
pub struct ZendWorklistStack {
    pub buf: *mut core::ffi::c_int,
    pub len: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
}
impl Copy for ZendWorklistStack {}
impl Clone for ZendWorklistStack {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_ast_evaluate_ctx (shared layout, round 83).
#[repr(C)]
pub struct ZendAstEvaluateCtx {
    pub had_side_effects: bool,
}
impl Copy for ZendAstEvaluateCtx {}
impl Clone for ZendAstEvaluateCtx {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ini_scanner_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendIniScannerGlobals<Str, ZendFileHandle, ZendStack> {
    pub yy_in: *mut ZendFileHandle,
    pub yy_out: *mut ZendFileHandle,
    pub yy_leng: core::ffi::c_uint,
    pub yy_start: *const core::ffi::c_uchar,
    pub yy_text: *const core::ffi::c_uchar,
    pub yy_cursor: *const core::ffi::c_uchar,
    pub yy_marker: *const core::ffi::c_uchar,
    pub yy_limit: *const core::ffi::c_uchar,
    pub yy_state: core::ffi::c_int,
    pub state_stack: ZendStack,
    pub filename: *mut Str,
    pub lineno: core::ffi::c_int,
    pub scanner_mode: core::ffi::c_int,
}
impl<Str, ZendFileHandle, ZendStack: Copy> Copy for ZendIniScannerGlobals<Str, ZendFileHandle, ZendStack> {}
impl<Str, ZendFileHandle, ZendStack: Copy> Clone for ZendIniScannerGlobals<Str, ZendFileHandle, ZendStack> {
    fn clone(&self) -> Self {
        *self
    }
}

/// yypcontext_t (shared layout, round 83).
#[repr(C)]
pub struct Yypcontext<YyState, YysymbolKind> {
    pub yyssp: *mut YyState,
    pub yytoken: YysymbolKind,
}
impl<YyState, YysymbolKind: Copy> Copy for Yypcontext<YyState, YysymbolKind> {}
impl<YyState, YysymbolKind: Copy> Clone for Yypcontext<YyState, YysymbolKind> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_internal_attribute (shared layout, round 83).
#[repr(C)]
pub struct ZendInternalAttribute<Str, ZendClassEntry, ZendAttribute> {
    pub ce: *mut ZendClassEntry,
    pub flags: u32,
    pub validator: OptRustFn3<*mut ZendAttribute, u32, *mut ZendClassEntry, *mut Str>,
}
impl<Str, ZendClassEntry, ZendAttribute> Copy for ZendInternalAttribute<Str, ZendClassEntry, ZendAttribute> {}
impl<Str, ZendClassEntry, ZendAttribute> Clone for ZendInternalAttribute<Str, ZendClassEntry, ZendAttribute> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_extension_version_info (shared layout, round 83).
#[repr(C)]
pub struct ZendExtensionVersionInfo {
    pub zend_extension_api_no: core::ffi::c_int,
    pub build_id: *const core::ffi::c_char,
}
impl Copy for ZendExtensionVersionInfo {}
impl Clone for ZendExtensionVersionInfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_hash_key (shared layout, round 83).
#[repr(C)]
pub struct ZendHashKey<Str> {
    pub h: u64,
    pub key: *mut Str,
}
impl<Str> Copy for ZendHashKey<Str> {}
impl<Str> Clone for ZendHashKey<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_ast_decl (shared layout, round 83).
#[repr(C)]
pub struct ZendAstDecl<Str, ZendAstKind, ZendAstAttr, ZendAst> {
    pub kind: ZendAstKind,
    pub attr: ZendAstAttr,
    pub start_lineno: u32,
    pub end_lineno: u32,
    pub flags: u32,
    pub doc_comment: *mut Str,
    pub name: *mut Str,
    pub child: [*mut ZendAst; 5],
}
impl<Str, ZendAstKind: Copy, ZendAstAttr: Copy, ZendAst> Copy for ZendAstDecl<Str, ZendAstKind, ZendAstAttr, ZendAst> {}
impl<Str, ZendAstKind: Copy, ZendAstAttr: Copy, ZendAst> Clone for ZendAstDecl<Str, ZendAstKind, ZendAstAttr, ZendAst> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_observer_fcall_handlers (shared layout, round 83).
#[repr(C)]
pub struct ZendObserverFcallHandlers<ZendObserverFcallBeginHandler, ZendObserverFcallEndHandler> {
    pub begin: ZendObserverFcallBeginHandler,
    pub end: ZendObserverFcallEndHandler,
}
impl<ZendObserverFcallBeginHandler: Copy, ZendObserverFcallEndHandler: Copy> Copy for ZendObserverFcallHandlers<ZendObserverFcallBeginHandler, ZendObserverFcallEndHandler> {}
impl<ZendObserverFcallBeginHandler: Copy, ZendObserverFcallEndHandler: Copy> Clone for ZendObserverFcallHandlers<ZendObserverFcallBeginHandler, ZendObserverFcallEndHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_auto_global (shared layout, round 83).
#[repr(C)]
pub struct ZendAutoGlobal<Str, ZendAutoGlobalCallback> {
    pub name: *mut Str,
    pub auto_global_callback: ZendAutoGlobalCallback,
    pub jit: bool,
    pub armed: bool,
}
impl<Str, ZendAutoGlobalCallback: Copy> Copy for ZendAutoGlobal<Str, ZendAutoGlobalCallback> {}
impl<Str, ZendAutoGlobalCallback: Copy> Clone for ZendAutoGlobal<Str, ZendAutoGlobalCallback> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_lex_state (shared layout, round 83).
#[repr(C)]
pub struct ZendLexState<Str, ZendStack, ZendPtrStack, ZendFileHandle, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent, ZendAst, ZendArena> {
    pub yy_leng: core::ffi::c_uint,
    pub yy_start: *mut core::ffi::c_uchar,
    pub yy_text: *mut core::ffi::c_uchar,
    pub yy_cursor: *mut core::ffi::c_uchar,
    pub yy_marker: *mut core::ffi::c_uchar,
    pub yy_limit: *mut core::ffi::c_uchar,
    pub yy_state: core::ffi::c_int,
    pub state_stack: ZendStack,
    pub heredoc_label_stack: ZendPtrStack,
    pub nest_location_stack: ZendStack,
    pub in_0: *mut ZendFileHandle,
    pub lineno: u32,
    pub filename: *mut Str,
    pub script_org: *mut core::ffi::c_uchar,
    pub script_org_size: usize,
    pub script_filtered: *mut core::ffi::c_uchar,
    pub script_filtered_size: usize,
    pub input_filter: ZendEncodingFilter,
    pub output_filter: ZendEncodingFilter,
    pub script_encoding: *const ZendEncoding,
    pub on_event: OptRustFn6<ZendPhpScannerEvent, core::ffi::c_int, core::ffi::c_int, *const core::ffi::c_char, usize, *mut core::ffi::c_void, ()>,
    pub on_event_context: *mut core::ffi::c_void,
    pub ast: *mut ZendAst,
    pub ast_arena: *mut ZendArena,
}
impl<Str, ZendStack: Copy, ZendPtrStack: Copy, ZendFileHandle, ZendEncodingFilter: Copy, ZendEncoding, ZendPhpScannerEvent, ZendAst, ZendArena> Copy for ZendLexState<Str, ZendStack, ZendPtrStack, ZendFileHandle, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent, ZendAst, ZendArena> {}
impl<Str, ZendStack: Copy, ZendPtrStack: Copy, ZendFileHandle, ZendEncodingFilter: Copy, ZendEncoding, ZendPhpScannerEvent, ZendAst, ZendArena> Clone for ZendLexState<Str, ZendStack, ZendPtrStack, ZendFileHandle, ZendEncodingFilter, ZendEncoding, ZendPhpScannerEvent, ZendAst, ZendArena> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_test_fiber (shared layout, round 83).
#[repr(C)]
pub struct ZendTestFiber<Zv, ZendObject, ZendFiberContext, ZendFcallInfo, ZendFcallInfoCache> {
    pub std: ZendObject,
    pub flags: u8,
    pub context: ZendFiberContext,
    pub caller: *mut ZendFiberContext,
    pub previous: *mut ZendFiberContext,
    pub target: *mut Self,
    pub fci: ZendFcallInfo,
    pub fci_cache: ZendFcallInfoCache,
    pub result: Zv,
}
impl<Zv: Copy, ZendObject: Copy, ZendFiberContext: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Copy for ZendTestFiber<Zv, ZendObject, ZendFiberContext, ZendFcallInfo, ZendFcallInfoCache> {}
impl<Zv: Copy, ZendObject: Copy, ZendFiberContext: Copy, ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Clone for ZendTestFiber<Zv, ZendObject, ZendFiberContext, ZendFcallInfo, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_zend_test_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendZendTestGlobals<Str, Hash, ZendArray, ZendMmHeap, ZendTestFiber> {
    pub observer_enabled: core::ffi::c_int,
    pub observer_show_output: core::ffi::c_int,
    pub observer_observe_all: core::ffi::c_int,
    pub observer_observe_includes: core::ffi::c_int,
    pub observer_observe_functions: core::ffi::c_int,
    pub observer_observe_declaring: core::ffi::c_int,
    pub observer_observe_function_names: *mut ZendArray,
    pub observer_show_return_type: core::ffi::c_int,
    pub observer_show_return_value: core::ffi::c_int,
    pub observer_show_init_backtrace: core::ffi::c_int,
    pub observer_show_opcode: core::ffi::c_int,
    pub observer_show_opcode_in_user_handler: *mut core::ffi::c_char,
    pub observer_set_vm_interrupt_on_begin: core::ffi::c_int,
    pub observer_set_vm_interrupt_on_begin_without_callback: core::ffi::c_int,
    pub observer_set_vm_interrupt_on_end: core::ffi::c_int,
    pub observer_throw_on_vm_interrupt: bool,
    pub observer_nesting_depth: core::ffi::c_int,
    pub observer_fiber_init: core::ffi::c_int,
    pub observer_fiber_switch: core::ffi::c_int,
    pub observer_fiber_destroy: core::ffi::c_int,
    pub observer_execute_internal: core::ffi::c_int,
    pub observer_reserve_op_array_handle: core::ffi::c_int,
    pub global_weakmap: *mut Hash,
    pub replace_zend_execute_ex: core::ffi::c_int,
    pub register_passes: core::ffi::c_int,
    pub rearm_vm_interrupt: bool,
    pub print_stderr_mshutdown: bool,
    pub warn_on_startup: bool,
    pub limit_copy_file_range: i64,
    pub observe_opline_in_zendmm: core::ffi::c_int,
    pub zend_orig_heap: *mut ZendMmHeap,
    pub zend_test_heap: *mut ZendMmHeap,
    pub active_fiber: *mut ZendTestFiber,
    pub quantity_value: i64,
    pub str_test: *mut Str,
    pub not_empty_str_test: *mut Str,
    pub zend_mm_custom_handlers_enabled: core::ffi::c_int,
    pub original_heap: *mut ZendMmHeap,
    pub custom_malloc: OptRustFn1<usize, *mut core::ffi::c_void>,
    pub custom_free: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub custom_realloc: OptRustFn2<*mut core::ffi::c_void, usize, *mut core::ffi::c_void>,
    pub custom_gc: OptRustFn0<usize>,
    pub custom_shutdown: OptRustFn2<bool, bool, ()>,
    pub observed_heap: *mut ZendMmHeap,
}
impl<Str, Hash: Copy, ZendArray, ZendMmHeap, ZendTestFiber> Copy for ZendZendTestGlobals<Str, Hash, ZendArray, ZendMmHeap, ZendTestFiber> {}
impl<Str, Hash: Copy, ZendArray, ZendMmHeap, ZendTestFiber> Clone for ZendZendTestGlobals<Str, Hash, ZendArray, ZendMmHeap, ZendTestFiber> {
    fn clone(&self) -> Self {
        *self
    }
}

/// rlimit (shared layout, round 83).
#[repr(C)]
pub struct Rlimit<Rlim> {
    pub rlim_cur: Rlim,
    pub rlim_max: Rlim,
}
impl<Rlim: Copy> Copy for Rlimit<Rlim> {}
impl<Rlim: Copy> Clone for Rlimit<Rlim> {
    fn clone(&self) -> Self {
        *self
    }
}

/// flock (shared layout, round 83).
#[repr(C)]
pub struct Flock<Off, Pid> {
    pub l_type: core::ffi::c_short,
    pub l_whence: core::ffi::c_short,
    pub l_start: Off,
    pub l_len: Off,
    pub l_pid: Pid,
}
impl<Off: Copy, Pid: Copy> Copy for Flock<Off, Pid> {}
impl<Off: Copy, Pid: Copy> Clone for Flock<Off, Pid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// group (shared layout, round 83).
#[repr(C)]
pub struct Group<Gid> {
    pub gr_name: *mut core::ffi::c_char,
    pub gr_passwd: *mut core::ffi::c_char,
    pub gr_gid: Gid,
    pub gr_mem: *mut *mut core::ffi::c_char,
}
impl<Gid: Copy> Copy for Group<Gid> {}
impl<Gid: Copy> Clone for Group<Gid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// msghdr (shared layout, round 83).
#[repr(C)]
pub struct Msghdr<Socklen, Iovec> {
    pub msg_name: *mut core::ffi::c_void,
    pub msg_namelen: Socklen,
    pub msg_iov: *mut Iovec,
    pub msg_iovlen: usize,
    pub msg_control: *mut core::ffi::c_void,
    pub msg_controllen: usize,
    pub msg_flags: core::ffi::c_int,
}
impl<Socklen: Copy, Iovec> Copy for Msghdr<Socklen, Iovec> {}
impl<Socklen: Copy, Iovec> Clone for Msghdr<Socklen, Iovec> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lconv (shared layout, round 83).
#[repr(C)]
pub struct Lconv {
    pub decimal_point: *mut core::ffi::c_char,
    pub thousands_sep: *mut core::ffi::c_char,
    pub grouping: *mut core::ffi::c_char,
    pub int_curr_symbol: *mut core::ffi::c_char,
    pub currency_symbol: *mut core::ffi::c_char,
    pub mon_decimal_point: *mut core::ffi::c_char,
    pub mon_thousands_sep: *mut core::ffi::c_char,
    pub mon_grouping: *mut core::ffi::c_char,
    pub positive_sign: *mut core::ffi::c_char,
    pub negative_sign: *mut core::ffi::c_char,
    pub int_frac_digits: core::ffi::c_char,
    pub frac_digits: core::ffi::c_char,
    pub p_cs_precedes: core::ffi::c_char,
    pub p_sep_by_space: core::ffi::c_char,
    pub n_cs_precedes: core::ffi::c_char,
    pub n_sep_by_space: core::ffi::c_char,
    pub p_sign_posn: core::ffi::c_char,
    pub n_sign_posn: core::ffi::c_char,
    pub int_p_cs_precedes: core::ffi::c_char,
    pub int_p_sep_by_space: core::ffi::c_char,
    pub int_n_cs_precedes: core::ffi::c_char,
    pub int_n_sep_by_space: core::ffi::c_char,
    pub int_p_sign_posn: core::ffi::c_char,
    pub int_n_sign_posn: core::ffi::c_char,
}
impl Copy for Lconv {}
impl Clone for Lconv {
    fn clone(&self) -> Self {
        *self
    }
}

/// shmid_ds (shared layout, round 83).
#[repr(C)]
pub struct ShmidDs<IpcPerm, Time, Pid, Shmatt, SyscallUlong> {
    pub shm_perm: IpcPerm,
    pub shm_segsz: usize,
    pub shm_atime: Time,
    pub shm_dtime: Time,
    pub shm_ctime: Time,
    pub shm_cpid: Pid,
    pub shm_lpid: Pid,
    pub shm_nattch: Shmatt,
    pub __glibc_reserved5: SyscallUlong,
    pub __glibc_reserved6: SyscallUlong,
}
impl<IpcPerm: Copy, Time: Copy, Pid: Copy, Shmatt: Copy, SyscallUlong: Copy> Copy for ShmidDs<IpcPerm, Time, Pid, Shmatt, SyscallUlong> {}
impl<IpcPerm: Copy, Time: Copy, Pid: Copy, Shmatt: Copy, SyscallUlong: Copy> Clone for ShmidDs<IpcPerm, Time, Pid, Shmatt, SyscallUlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _opt_struct (shared layout, round 83).
#[repr(C)]
pub struct OptStruct {
    pub opt_char: core::ffi::c_char,
    pub need_param: core::ffi::c_int,
    pub opt_name: *mut core::ffi::c_char,
}
impl Copy for OptStruct {}
impl Clone for OptStruct {
    fn clone(&self) -> Self {
        *self
    }
}

/// __dirstream (shared layout, round 83).
#[repr(C)]
pub struct Dirstream {
    _private: [u8; 0],
}
impl Copy for Dirstream {}
impl Clone for Dirstream {
    fn clone(&self) -> Self {
        *self
    }
}

/// ssl_method_st (shared layout, round 83).
#[repr(C)]
pub struct SslMethodSt {
    _private: [u8; 0],
}
impl Copy for SslMethodSt {}
impl Clone for SslMethodSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// sqlite3_stmt (shared layout, round 83).
#[repr(C)]
pub struct Sqlite3Stmt {
    _private: [u8; 0],
}
impl Copy for Sqlite3Stmt {}
impl Clone for Sqlite3Stmt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_curlsh (shared layout, round 83).
#[repr(C)]
pub struct PhpCurlsh<Un, ZendObject> {
    pub share: *mut core::ffi::c_void,
    pub err: Un,
    pub std: ZendObject,
}
impl<Un: Copy, ZendObject: Copy> Copy for PhpCurlsh<Un, ZendObject> {}
impl<Un: Copy, ZendObject: Copy> Clone for PhpCurlsh<Un, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// X509_req_st (shared layout, round 83).
#[repr(C)]
pub struct X509ReqSt {
    _private: [u8; 0],
}
impl Copy for X509ReqSt {}
impl Clone for X509ReqSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// bio_method_st (shared layout, round 83).
#[repr(C)]
pub struct BioMethodSt {
    _private: [u8; 0],
}
impl Copy for BioMethodSt {}
impl Clone for BioMethodSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// evp_cipher_st (shared layout, round 83).
#[repr(C)]
pub struct EvpCipherSt {
    _private: [u8; 0],
}
impl Copy for EvpCipherSt {}
impl Clone for EvpCipherSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// evp_pkey_ctx_st (shared layout, round 83).
#[repr(C)]
pub struct EvpPkeyCtxSt {
    _private: [u8; 0],
}
impl Copy for EvpPkeyCtxSt {}
impl Clone for EvpPkeyCtxSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// engine_st (shared layout, round 83).
#[repr(C)]
pub struct EngineSt {
    _private: [u8; 0],
}
impl Copy for EngineSt {}
impl Clone for EngineSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// stack_st (shared layout, round 83).
#[repr(C)]
pub struct StackSt {
    _private: [u8; 0],
}
impl Copy for StackSt {}
impl Clone for StackSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// x509_store_st (shared layout, round 83).
#[repr(C)]
pub struct X509StoreSt {
    _private: [u8; 0],
}
impl Copy for X509StoreSt {}
impl Clone for X509StoreSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// X509_name_st (shared layout, round 83).
#[repr(C)]
pub struct X509NameSt {
    _private: [u8; 0],
}
impl Copy for X509NameSt {}
impl Clone for X509NameSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// bignum_st (shared layout, round 83).
#[repr(C)]
pub struct BignumSt {
    _private: [u8; 0],
}
impl Copy for BignumSt {}
impl Clone for BignumSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_openssl_certificate_object (shared layout, round 83).
#[repr(C)]
pub struct PhpOpensslCertificateObject<X509, ZendObject> {
    pub x509: *mut X509,
    pub std: ZendObject,
}
impl<X509, ZendObject: Copy> Copy for PhpOpensslCertificateObject<X509, ZendObject> {}
impl<X509, ZendObject: Copy> Clone for PhpOpensslCertificateObject<X509, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// X509_algor_st (shared layout, round 83).
#[repr(C)]
pub struct X509AlgorSt<Asn1Object, Asn1Type> {
    pub algorithm: *mut Asn1Object,
    pub parameter: *mut Asn1Type,
}
impl<Asn1Object, Asn1Type> Copy for X509AlgorSt<Asn1Object, Asn1Type> {}
impl<Asn1Object, Asn1Type> Clone for X509AlgorSt<Asn1Object, Asn1Type> {
    fn clone(&self) -> Self {
        *self
    }
}

/// conf_st (shared layout, round 83).
#[repr(C)]
pub struct ConfSt<ConfMethod, LhashStConfValue, OsslLibCtx> {
    pub meth: *mut ConfMethod,
    pub meth_data: *mut core::ffi::c_void,
    pub data: *mut LhashStConfValue,
    pub flag_dollarid: core::ffi::c_int,
    pub flag_abspath: core::ffi::c_int,
    pub includedir: *mut core::ffi::c_char,
    pub libctx: *mut OsslLibCtx,
}
impl<ConfMethod, LhashStConfValue, OsslLibCtx> Copy for ConfSt<ConfMethod, LhashStConfValue, OsslLibCtx> {}
impl<ConfMethod, LhashStConfValue, OsslLibCtx> Clone for ConfSt<ConfMethod, LhashStConfValue, OsslLibCtx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lhash_st_CONF_VALUE (shared layout, round 83).
#[repr(C)]
pub struct LhashStConfValue<LhConfValueDummy> {
    pub dummy: LhConfValueDummy,
}
impl<LhConfValueDummy: Copy> Copy for LhashStConfValue<LhConfValueDummy> {}
impl<LhConfValueDummy: Copy> Clone for LhashStConfValue<LhConfValueDummy> {
    fn clone(&self) -> Self {
        *self
    }
}

/// lh_CONF_VALUE_dummy (shared layout, round 83).
#[repr(C)]
pub union LhConfValueDummy {
    pub d1: *mut core::ffi::c_void,
    pub d2: core::ffi::c_ulong,
    pub d3: core::ffi::c_int,
}
impl Copy for LhConfValueDummy {}
impl Clone for LhConfValueDummy {
    fn clone(&self) -> Self {
        *self
    }
}

/// conf_method_st (shared layout, round 83).
#[repr(C)]
pub struct ConfMethodSt<ConfMethod, Conf, Bio> {
    pub name: *const core::ffi::c_char,
    pub create: OptRustFn1<*mut Self, *mut Conf>,
    pub init: OptRustFn1<*mut Conf, core::ffi::c_int>,
    pub destroy: OptRustFn1<*mut Conf, core::ffi::c_int>,
    pub destroy_data: OptRustFn1<*mut Conf, core::ffi::c_int>,
    pub load_bio: OptRustFn3<*mut Conf, *mut Bio, *mut core::ffi::c_long, core::ffi::c_int>,
    pub dump: OptRustFn2<*const Conf, *mut Bio, core::ffi::c_int>,
    pub is_number: OptRustFn2<*const Conf, core::ffi::c_char, core::ffi::c_int>,
    pub to_int: OptRustFn2<*const Conf, core::ffi::c_char, core::ffi::c_int>,
    pub load: OptRustFn3<*mut Conf, *const core::ffi::c_char, *mut core::ffi::c_long, core::ffi::c_int>,
}
impl<ConfMethod, Conf, Bio> Copy for ConfMethodSt<ConfMethod, Conf, Bio> {}
impl<ConfMethod, Conf, Bio> Clone for ConfMethodSt<ConfMethod, Conf, Bio> {
    fn clone(&self) -> Self {
        *self
    }
}

/// x509_store_ctx_st (shared layout, round 83).
#[repr(C)]
pub struct X509StoreCtxSt {
    _private: [u8; 0],
}
impl Copy for X509StoreCtxSt {}
impl Clone for X509StoreCtxSt {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_stream_xport_param (shared layout, round 83).
#[repr(C)]
pub struct PhpStreamXportParam<Un1, Un2, Un3> {
    pub op: Un1,
    pub want_addr_want_textaddr_want_errortext_how: [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub inputs: Un2,
    pub outputs: Un3,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy> Copy for PhpStreamXportParam<Un1, Un2, Un3> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy> Clone for PhpStreamXportParam<Un1, Un2, Un3> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlParam (shared layout, round 83).
#[repr(C)]
pub struct Sdlparam<Sdltypeptr, Encodeptr> {
    pub order: core::ffi::c_int,
    pub element: Sdltypeptr,
    pub encode: Encodeptr,
    pub paramName: *mut core::ffi::c_char,
}
impl<Sdltypeptr: Copy, Encodeptr: Copy> Copy for Sdlparam<Sdltypeptr, Encodeptr> {}
impl<Sdltypeptr: Copy, Encodeptr: Copy> Clone for Sdlparam<Sdltypeptr, Encodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlFunction (shared layout, round 83).
#[repr(C)]
pub struct Sdlfunction<Hash, Sdlbinding> {
    pub functionName: *mut core::ffi::c_char,
    pub requestName: *mut core::ffi::c_char,
    pub responseName: *mut core::ffi::c_char,
    pub requestParameters: *mut Hash,
    pub responseParameters: *mut Hash,
    pub binding: *mut Sdlbinding,
    pub bindingAttributes: *mut core::ffi::c_void,
    pub faults: *mut Hash,
}
impl<Hash: Copy, Sdlbinding> Copy for Sdlfunction<Hash, Sdlbinding> {}
impl<Hash: Copy, Sdlbinding> Clone for Sdlfunction<Hash, Sdlbinding> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlBinding (shared layout, round 83).
#[repr(C)]
pub struct Sdlbinding<Sdlbindingtype> {
    pub name: *mut core::ffi::c_char,
    pub location: *mut core::ffi::c_char,
    pub bindingType: Sdlbindingtype,
    pub bindingAttributes: *mut core::ffi::c_void,
}
impl<Sdlbindingtype: Copy> Copy for Sdlbinding<Sdlbindingtype> {}
impl<Sdlbindingtype: Copy> Clone for Sdlbinding<Sdlbindingtype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlSoapBindingFunction (shared layout, round 83).
#[repr(C)]
pub struct Sdlsoapbindingfunction<Sdlencodingstyle, Sdlsoapbindingfunctionbody> {
    pub soapAction: *mut core::ffi::c_char,
    pub style: Sdlencodingstyle,
    pub input: Sdlsoapbindingfunctionbody,
    pub output: Sdlsoapbindingfunctionbody,
}
impl<Sdlencodingstyle: Copy, Sdlsoapbindingfunctionbody: Copy> Copy for Sdlsoapbindingfunction<Sdlencodingstyle, Sdlsoapbindingfunctionbody> {}
impl<Sdlencodingstyle: Copy, Sdlsoapbindingfunctionbody: Copy> Clone for Sdlsoapbindingfunction<Sdlencodingstyle, Sdlsoapbindingfunctionbody> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlSoapBindingFunctionBody (shared layout, round 83).
#[repr(C)]
pub struct Sdlsoapbindingfunctionbody<Hash, Sdlencodinguse, Sdlrpcencodingstyle> {
    pub ns: *mut core::ffi::c_char,
    pub use_0: Sdlencodinguse,
    pub encodingStyle: Sdlrpcencodingstyle,
    pub headers: *mut Hash,
}
impl<Hash: Copy, Sdlencodinguse: Copy, Sdlrpcencodingstyle: Copy> Copy for Sdlsoapbindingfunctionbody<Hash, Sdlencodinguse, Sdlrpcencodingstyle> {}
impl<Hash: Copy, Sdlencodinguse: Copy, Sdlrpcencodingstyle: Copy> Clone for Sdlsoapbindingfunctionbody<Hash, Sdlencodinguse, Sdlrpcencodingstyle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlSoapBindingFunctionHeader (shared layout, round 83).
#[repr(C)]
pub struct Sdlsoapbindingfunctionheader<Hash, Sdlencodinguse, Sdlrpcencodingstyle, Sdltypeptr, Encodeptr> {
    pub name: *mut core::ffi::c_char,
    pub ns: *mut core::ffi::c_char,
    pub use_0: Sdlencodinguse,
    pub encodingStyle: Sdlrpcencodingstyle,
    pub element: Sdltypeptr,
    pub encode: Encodeptr,
    pub headerfaults: *mut Hash,
}
impl<Hash: Copy, Sdlencodinguse: Copy, Sdlrpcencodingstyle: Copy, Sdltypeptr: Copy, Encodeptr: Copy> Copy for Sdlsoapbindingfunctionheader<Hash, Sdlencodinguse, Sdlrpcencodingstyle, Sdltypeptr, Encodeptr> {}
impl<Hash: Copy, Sdlencodinguse: Copy, Sdlrpcencodingstyle: Copy, Sdltypeptr: Copy, Encodeptr: Copy> Clone for Sdlsoapbindingfunctionheader<Hash, Sdlencodinguse, Sdlrpcencodingstyle, Sdltypeptr, Encodeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_soap_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendSoapGlobals<Zv, Hash, Sdlptr, Xmlcharencodinghandlerptr> {
    pub typemap: *mut Hash,
    pub cur_uniq_ns: core::ffi::c_int,
    pub soap_version: core::ffi::c_int,
    pub sdl: Sdlptr,
    pub error_code: *mut core::ffi::c_char,
    pub error_object: Zv,
    pub use_soap_error_handler: bool,
    pub cache_mode: core::ffi::c_char,
    pub cache_enabled: core::ffi::c_char,
    pub cache_dir: *mut core::ffi::c_char,
    pub cache_ttl: i64,
    pub cache_limit: i64,
    pub mem_cache: *mut Hash,
    pub encoding: Xmlcharencodinghandlerptr,
    pub class_map: *mut Hash,
    pub features: core::ffi::c_int,
    pub wsdl_cache: Hash,
    pub cur_uniq_ref: core::ffi::c_int,
    pub ref_map: *mut Hash,
    pub decode_depth: core::ffi::c_uint,
}
impl<Zv: Copy, Hash: Copy, Sdlptr: Copy, Xmlcharencodinghandlerptr: Copy> Copy for ZendSoapGlobals<Zv, Hash, Sdlptr, Xmlcharencodinghandlerptr> {}
impl<Zv: Copy, Hash: Copy, Sdlptr: Copy, Xmlcharencodinghandlerptr: Copy> Clone for ZendSoapGlobals<Zv, Hash, Sdlptr, Xmlcharencodinghandlerptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _spl_filesystem_object (shared layout, round 83).
#[repr(C)]
pub struct SplFilesystemObject<Un, Str, SplOtherHandler, SplFsObjType, ZendClassEntry, ZendObject> {
    pub oth: *mut core::ffi::c_void,
    pub oth_handler: *const SplOtherHandler,
    pub path: *mut Str,
    pub orig_path: *mut Str,
    pub file_name: *mut Str,
    pub type_0: SplFsObjType,
    pub flags: i64,
    pub file_class: *mut ZendClassEntry,
    pub info_class: *mut ZendClassEntry,
    pub u: Un,
    pub std: ZendObject,
}
impl<Un: Copy, Str, SplOtherHandler, SplFsObjType: Copy, ZendClassEntry, ZendObject: Copy> Copy for SplFilesystemObject<Un, Str, SplOtherHandler, SplFsObjType, ZendClassEntry, ZendObject> {}
impl<Un: Copy, Str, SplOtherHandler, SplFsObjType: Copy, ZendClassEntry, ZendObject: Copy> Clone for SplFilesystemObject<Un, Str, SplOtherHandler, SplFsObjType, ZendClassEntry, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _spl_other_handler (shared layout, round 83).
#[repr(C)]
pub struct SplOtherHandler<SplForeignDtor, SplForeignClone> {
    pub dtor: SplForeignDtor,
    pub clone: SplForeignClone,
}
impl<SplForeignDtor: Copy, SplForeignClone: Copy> Copy for SplOtherHandler<SplForeignDtor, SplForeignClone> {}
impl<SplForeignDtor: Copy, SplForeignClone: Copy> Clone for SplOtherHandler<SplForeignDtor, SplForeignClone> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _ttinfo (shared layout, round 83).
#[repr(C)]
pub struct TtinfoV2 {
    _private: [u8; 0],
}
impl Copy for TtinfoV2 {}
impl Clone for TtinfoV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// _tlinfo (shared layout, round 83).
#[repr(C)]
pub struct TlinfoV2 {
    _private: [u8; 0],
}
impl Copy for TlinfoV2 {}
impl Clone for TlinfoV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_tz_lookup_table (shared layout, round 83).
#[repr(C)]
pub struct TimelibTzLookupTable {
    pub name: *const core::ffi::c_char,
    pub type_0: core::ffi::c_int,
    pub gmtoffset: core::ffi::c_float,
    pub full_tz_name: *const core::ffi::c_char,
}
impl Copy for TimelibTzLookupTable {}
impl Clone for TimelibTzLookupTable {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_lookup_table (shared layout, round 83).
#[repr(C)]
pub struct TimelibLookupTable {
    pub name: *const core::ffi::c_char,
    pub type_0: core::ffi::c_int,
    pub value: core::ffi::c_int,
}
impl Copy for TimelibLookupTable {}
impl Clone for TimelibLookupTable {
    fn clone(&self) -> Self {
        *self
    }
}

/// _timelib_relunit (shared layout, round 83).
#[repr(C)]
pub struct TimelibRelunit {
    pub name: *const core::ffi::c_char,
    pub unit: core::ffi::c_int,
    pub multiplier: core::ffi::c_int,
}
impl Copy for TimelibRelunit {}
impl Clone for TimelibRelunit {
    fn clone(&self) -> Self {
        *self
    }
}

/// intl_error (shared layout, round 83).
#[repr(C)]
pub struct IntlErrorV2 {
    _private: [u8; 0],
}
impl Copy for IntlErrorV2 {}
impl Clone for IntlErrorV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// UEnumeration (shared layout, round 83).
#[repr(C)]
pub struct Uenumeration {
    _private: [u8; 0],
}
impl Copy for Uenumeration {}
impl Clone for Uenumeration {
    fn clone(&self) -> Self {
        *self
    }
}

/// KernelInfo (shared layout, round 83).
#[repr(C)]
pub struct Kernelinfo<Kernelinfotype> {
    pub type_0: Kernelinfotype,
    pub width: usize,
    pub height: usize,
    pub x: isize,
    pub y: isize,
    pub values: *mut core::ffi::c_double,
    pub minimum: core::ffi::c_double,
    pub maximum: core::ffi::c_double,
    pub negative_range: core::ffi::c_double,
    pub positive_range: core::ffi::c_double,
    pub angle: core::ffi::c_double,
    pub next: *mut Self,
    pub signature: usize,
}
impl<Kernelinfotype: Copy> Copy for Kernelinfo<Kernelinfotype> {}
impl<Kernelinfotype: Copy> Clone for Kernelinfo<Kernelinfotype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_imagickkernel_object (shared layout, round 83).
#[repr(C)]
pub struct PhpImagickkernelObject<Kernelinfo, ZendObject> {
    pub kernel_info: *mut Kernelinfo,
    pub zo: ZendObject,
}
impl<Kernelinfo, ZendObject: Copy> Copy for PhpImagickkernelObject<Kernelinfo, ZendObject> {}
impl<Kernelinfo, ZendObject: Copy> Clone for PhpImagickkernelObject<Kernelinfo, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_imagick_callback (shared layout, round 83).
#[repr(C)]
pub struct PhpImagickCallback<Zv> {
    pub thread_ctx: *mut *mut *mut core::ffi::c_void,
    pub user_callback: Zv,
    pub previous_callback: *mut Self,
}
impl<Zv: Copy> Copy for PhpImagickCallback<Zv> {}
impl<Zv: Copy> Clone for PhpImagickCallback<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_imagick_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendImagickGlobals<PhpImagickCallback> {
    pub locale_fix: bool,
    pub progress_monitor: bool,
    pub skip_version_check: bool,
    pub set_single_thread: bool,
    pub allow_zero_dimension_images: bool,
    pub shutdown_sleep_count: i64,
    pub progress_callback: *mut PhpImagickCallback,
}
impl<PhpImagickCallback> Copy for ZendImagickGlobals<PhpImagickCallback> {}
impl<PhpImagickCallback> Clone for ZendImagickGlobals<PhpImagickCallback> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _phpdbg_breakbase_t (shared layout, round 83).
#[repr(C)]
pub struct PhpdbgBreakbase {
    pub id: core::ffi::c_int,
    pub type_0: u8,
    pub hits: u64,
    pub disabled: bool,
    pub name: *const core::ffi::c_char,
}
impl Copy for PhpdbgBreakbase {}
impl Clone for PhpdbgBreakbase {
    fn clone(&self) -> Self {
        *self
    }
}

/// phpdbg_file_source (shared layout, round 83).
#[repr(C)]
pub struct PhpdbgFileSource<OpArray> {
    pub buf: *mut core::ffi::c_char,
    pub len: usize,
    pub op_array: OpArray,
    pub lines: u32,
    pub line: [u32; 1],
}
impl<OpArray: Copy> Copy for PhpdbgFileSource<OpArray> {}
impl<OpArray: Copy> Clone for PhpdbgFileSource<OpArray> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_output_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendOutputGlobals<Str, ZendStack, PhpOutputHandler> {
    pub handlers: ZendStack,
    pub active: *mut PhpOutputHandler,
    pub running: *mut PhpOutputHandler,
    pub output_start_filename: *mut Str,
    pub output_start_lineno: core::ffi::c_int,
    pub flags: core::ffi::c_int,
}
impl<Str, ZendStack: Copy, PhpOutputHandler> Copy for ZendOutputGlobals<Str, ZendStack, PhpOutputHandler> {}
impl<Str, ZendStack: Copy, PhpOutputHandler> Clone for ZendOutputGlobals<Str, ZendStack, PhpOutputHandler> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_uri_internal (shared layout, round 83).
#[repr(C)]
pub struct PhpUriInternal<PhpUriParser> {
    pub parser: *const PhpUriParser,
    pub uri: *mut core::ffi::c_void,
}
impl<PhpUriParser> Copy for PhpUriInternal<PhpUriParser> {}
impl<PhpUriParser> Clone for PhpUriInternal<PhpUriParser> {
    fn clone(&self) -> Self {
        *self
    }
}

/// mysqli_plist_entry (shared layout, round 83).
#[repr(C)]
pub struct MysqliPlistEntry<ZendPtrStack> {
    pub free_links: ZendPtrStack,
}
impl<ZendPtrStack: Copy> Copy for MysqliPlistEntry<ZendPtrStack> {}
impl<ZendPtrStack: Copy> Clone for MysqliPlistEntry<ZendPtrStack> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqli_warning (shared layout, round 83).
#[repr(C)]
pub struct StMysqliWarning<Zv, MysqliWarning> {
    pub reason: Zv,
    pub sqlstate: Zv,
    pub errorno: core::ffi::c_int,
    pub next: *mut Self,
}
impl<Zv: Copy, MysqliWarning> Copy for StMysqliWarning<Zv, MysqliWarning> {}
impl<Zv: Copy, MysqliWarning> Clone for StMysqliWarning<Zv, MysqliWarning> {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_error_list_element (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndErrorListElement {
    pub error: *mut core::ffi::c_char,
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
}
impl Copy for StMysqlndErrorListElement {}
impl Clone for StMysqlndErrorListElement {
    fn clone(&self) -> Self {
        *self
    }
}

/// st_mysqlnd_perm_bind (shared layout, round 83).
#[repr(C)]
pub struct StMysqlndPermBind<PsFieldFetchFunc> {
    pub func: PsFieldFetchFunc,
    pub pack_len: core::ffi::c_int,
    pub php_type: core::ffi::c_uint,
}
impl<PsFieldFetchFunc: Copy> Copy for StMysqlndPermBind<PsFieldFetchFunc> {}
impl<PsFieldFetchFunc: Copy> Clone for StMysqlndPermBind<PsFieldFetchFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// tds_dblib_dbprocess (shared layout, round 83).
#[repr(C)]
pub struct TdsDblibDbprocess {
    _private: [u8; 0],
}
impl Copy for TdsDblibDbprocess {}
impl Clone for TdsDblibDbprocess {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_dblib_err (shared layout, round 83).
#[repr(C)]
pub struct PdoDblibErr {
    pub severity: core::ffi::c_int,
    pub oserr: core::ffi::c_int,
    pub dberr: core::ffi::c_int,
    pub oserrstr: *mut core::ffi::c_char,
    pub dberrstr: *mut core::ffi::c_char,
    pub sqlstate: *mut core::ffi::c_char,
    pub lastmsg: *mut core::ffi::c_char,
}
impl Copy for PdoDblibErr {}
impl Clone for PdoDblibErr {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_mysql_error_info (shared layout, round 83).
#[repr(C)]
pub struct PdoMysqlErrorInfo {
    pub file: *const core::ffi::c_char,
    pub line: core::ffi::c_int,
    pub errcode: core::ffi::c_uint,
    pub errmsg: *mut core::ffi::c_char,
}
impl Copy for PdoMysqlErrorInfo {}
impl Clone for PdoMysqlErrorInfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_mysql_db_handle (shared layout, round 83).
#[repr(C)]
pub struct PdoMysqlDbHandle<Mysqlnd, PdoMysqlErrorInfo> {
    pub server: *mut Mysqlnd,
                            pub assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile:
        [u8; 1],
        pub c2rust_padding: [u8; 7],
    pub einfo: PdoMysqlErrorInfo,
}
impl<Mysqlnd, PdoMysqlErrorInfo: Copy> Copy for PdoMysqlDbHandle<Mysqlnd, PdoMysqlErrorInfo> {}
impl<Mysqlnd, PdoMysqlErrorInfo: Copy> Clone for PdoMysqlDbHandle<Mysqlnd, PdoMysqlErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// subscribeCallback (shared layout, round 83).
#[repr(C)]
pub struct Subscribecallback<ZendFcallInfo, ZendFcallInfoCache> {
    pub fci: ZendFcallInfo,
    pub fci_cache: ZendFcallInfoCache,
}
impl<ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Copy for Subscribecallback<ZendFcallInfo, ZendFcallInfoCache> {}
impl<ZendFcallInfo: Copy, ZendFcallInfoCache: Copy> Clone for Subscribecallback<ZendFcallInfo, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// subscribeContext (shared layout, round 83).
#[repr(C)]
pub struct Subscribecontext<Subscribecallback> {
    pub kw: *const core::ffi::c_char,
    pub argc: core::ffi::c_int,
    pub cb: Subscribecallback,
}
impl<Subscribecallback: Copy> Copy for Subscribecontext<Subscribecallback> {}
impl<Subscribecallback: Copy> Clone for Subscribecontext<Subscribecallback> {
    fn clone(&self) -> Self {
        *self
    }
}

/// redisBlessArgs (shared layout, round 83).
#[repr(C)]
pub struct Redisblessargs<Str, Zv> {
    pub op: *mut Str,
    pub key: *mut Zv,
    pub directive: *mut Str,
    pub count: i64,
    pub node: *mut Zv,
    pub scan: bool,
}
impl<Str, Zv: Copy> Copy for Redisblessargs<Str, Zv> {}
impl<Str, Zv: Copy> Clone for Redisblessargs<Str, Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// clusterReply (shared layout, round 83).
#[repr(C)]
pub struct Clusterreply<RedisReplyType> {
    pub type_0: RedisReplyType,
    pub integer: core::ffi::c_longlong,
    pub len: core::ffi::c_longlong,
    pub str_0: *mut core::ffi::c_char,
    pub elements: core::ffi::c_longlong,
    pub element: *mut *mut Self,
}
impl<RedisReplyType: Copy> Copy for Clusterreply<RedisReplyType> {}
impl<RedisReplyType: Copy> Clone for Clusterreply<RedisReplyType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// apc_cache_entry_t (shared layout, round 83).
#[repr(C)]
pub struct ApcCacheEntry<Str, Zv, Uintptr, Time> {
    pub next: Uintptr,
    pub prev: Uintptr,
    pub ttl: i64,
    pub ref_count: i64,
    pub nhits: i64,
    pub ctime: Time,
    pub mtime: Time,
    pub dtime: Time,
    pub atime: Time,
    pub mem_size: i64,
    pub val: Zv,
    pub key: Str,
}
impl<Str: Copy, Zv: Copy, Uintptr: Copy, Time: Copy> Copy for ApcCacheEntry<Str, Zv, Uintptr, Time> {}
impl<Str: Copy, Zv: Copy, Uintptr: Copy, Time: Copy> Clone for ApcCacheEntry<Str, Zv, Uintptr, Time> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pcre2_real_general_context_8 (shared layout, round 83).
#[repr(C)]
pub struct Pcre2RealGeneralContext8 {
    _private: [u8; 0],
}
impl Copy for Pcre2RealGeneralContext8 {}
impl Clone for Pcre2RealGeneralContext8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V17<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {
    pub ptr: *mut core::ffi::c_char,
    pub boolean: Asn1Boolean,
    pub asn1_string: *mut Asn1String,
    pub object: *mut Asn1Object,
    pub integer: *mut Asn1Integer,
    pub enumerated: *mut Asn1Enumerated,
    pub bit_string: *mut Asn1BitString,
    pub octet_string: *mut Asn1OctetString,
    pub printablestring: *mut Asn1Printablestring,
    pub t61string: *mut Asn1T61string,
    pub ia5string: *mut Asn1Ia5string,
    pub generalstring: *mut Asn1Generalstring,
    pub bmpstring: *mut Asn1Bmpstring,
    pub universalstring: *mut Asn1Universalstring,
    pub utctime: *mut Asn1Utctime,
    pub generalizedtime: *mut Asn1Generalizedtime,
    pub visiblestring: *mut Asn1Visiblestring,
    pub utf8string: *mut Asn1Utf8string,
    pub set: *mut Asn1String,
    pub sequence: *mut Asn1String,
    pub asn1_value: *mut Asn1Value,
}
impl<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> Copy for C2rustunnamed15V17<Asn1Boolean, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {}
impl<Asn1Boolean: Copy, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> Clone for C2rustunnamed15V17<Asn1Boolean, Asn1String, Asn1Object, Asn1Integer, Asn1Enumerated, Asn1BitString, Asn1OctetString, Asn1Printablestring, Asn1T61string, Asn1Ia5string, Asn1Generalstring, Asn1Bmpstring, Asn1Universalstring, Asn1Utctime, Asn1Generalizedtime, Asn1Visiblestring, Asn1Utf8string, Asn1Value> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V17<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed16V17<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed16V17<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V17<PhpUnserializeData> {
    pub data: *mut PhpUnserializeData,
    pub level: core::ffi::c_uint,
}
impl<PhpUnserializeData> Copy for C2rustunnamed17V17<PhpUnserializeData> {}
impl<PhpUnserializeData> Clone for C2rustunnamed17V17<PhpUnserializeData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V17<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed18V17<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed18V17<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V17<MagicSet, MagicEntry> {
    pub name: *const core::ffi::c_char,
    pub len: usize,
    pub fun: OptRustFn4<*mut MagicSet, *mut MagicEntry, *const core::ffi::c_char, usize, core::ffi::c_int>,
}
impl<MagicSet, MagicEntry> Copy for C2rustunnamed19V17<MagicSet, MagicEntry> {}
impl<MagicSet, MagicEntry> Clone for C2rustunnamed19V17<MagicSet, MagicEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V17 {
    pub ttisgmtcnt: u32,
    pub ttisstdcnt: u32,
    pub leapcnt: u32,
    pub timecnt: u32,
    pub typecnt: u32,
    pub charcnt: u32,
}
impl Copy for C2rustunnamed20V17 {}
impl Clone for C2rustunnamed20V17 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V17 {
    pub entity: *const core::ffi::c_char,
    pub entity_len: core::ffi::c_ushort,
}
impl Copy for C2rustunnamed21V17 {}
impl Clone for C2rustunnamed21V17 {
    fn clone(&self) -> Self {
        *self
    }
}

/// yyalloc (shared layout, round 83).
#[repr(C)]
pub union Yyalloc<YyState: Copy, PhpJsonYystype: Copy> {
    pub yyss_alloc: YyState,
    pub yyvs_alloc: PhpJsonYystype,
}
impl<YyState: Copy, PhpJsonYystype: Copy> Copy for Yyalloc<YyState, PhpJsonYystype> {}
impl<YyState: Copy, PhpJsonYystype: Copy> Clone for Yyalloc<YyState, PhpJsonYystype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _Scanner (shared layout, round 83).
#[repr(C)]
pub struct Scanner<Uchar, TimelibErrorContainer, TimelibTime, TimelibTzdb> {
    pub fd: core::ffi::c_int,
    pub lim: *mut Uchar,
    pub str_0: *mut Uchar,
    pub ptr: *mut Uchar,
    pub cur: *mut Uchar,
    pub tok: *mut Uchar,
    pub pos: *mut Uchar,
    pub line: core::ffi::c_uint,
    pub len: core::ffi::c_uint,
    pub errors: *mut TimelibErrorContainer,
    pub time: *mut TimelibTime,
    pub tzdb: *const TimelibTzdb,
    pub scan_cursor: *mut Uchar,
    pub scan_yych: Uchar,
    pub scan_yyaccept: core::ffi::c_uint,
    pub scan_str: *mut core::ffi::c_char,
    pub scan_ptr: *const core::ffi::c_char,
}
impl<Uchar: Copy, TimelibErrorContainer, TimelibTime, TimelibTzdb> Copy for Scanner<Uchar, TimelibErrorContainer, TimelibTime, TimelibTzdb> {}
impl<Uchar: Copy, TimelibErrorContainer, TimelibTime, TimelibTzdb> Clone for Scanner<Uchar, TimelibErrorContainer, TimelibTime, TimelibTzdb> {
    fn clone(&self) -> Self {
        *self
    }
}

/// datum (shared layout, round 83).
#[repr(C)]
pub struct Datum {
    pub dptr: *mut core::ffi::c_char,
    pub dsize: core::ffi::c_int,
}
impl Copy for Datum {}
impl Clone for Datum {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xmlURI (shared layout, round 83).
#[repr(C)]
pub struct Xmluri {
    pub scheme: *mut core::ffi::c_char,
    pub opaque: *mut core::ffi::c_char,
    pub authority: *mut core::ffi::c_char,
    pub server: *mut core::ffi::c_char,
    pub user: *mut core::ffi::c_char,
    pub port: core::ffi::c_int,
    pub path: *mut core::ffi::c_char,
    pub query: *mut core::ffi::c_char,
    pub fragment: *mut core::ffi::c_char,
    pub cleanup: core::ffi::c_int,
    pub query_raw: *mut core::ffi::c_char,
}
impl Copy for Xmluri {}
impl Clone for Xmluri {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_xpath_callbacks (shared layout, round 83).
#[repr(C)]
pub struct PhpDomXpathCallbacks<Hash, PhpDomXpathCallbackNs> {
    pub php_ns: *mut PhpDomXpathCallbackNs,
    pub namespaces: *mut Hash,
    pub node_list: *mut Hash,
}
impl<Hash: Copy, PhpDomXpathCallbackNs> Copy for PhpDomXpathCallbacks<Hash, PhpDomXpathCallbackNs> {}
impl<Hash: Copy, PhpDomXpathCallbackNs> Clone for PhpDomXpathCallbacks<Hash, PhpDomXpathCallbackNs> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_xpath_callback_ns (shared layout, round 83).
#[repr(C)]
pub struct PhpDomXpathCallbackNs<Hash, PhpDomRegisterFunctionsMode> {
    pub functions: Hash,
    pub mode: PhpDomRegisterFunctionsMode,
}
impl<Hash: Copy, PhpDomRegisterFunctionsMode: Copy> Copy for PhpDomXpathCallbackNs<Hash, PhpDomRegisterFunctionsMode> {}
impl<Hash: Copy, PhpDomRegisterFunctionsMode: Copy> Clone for PhpDomXpathCallbackNs<Hash, PhpDomRegisterFunctionsMode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _sdlType (shared layout, round 83).
#[repr(C)]
pub struct SdltypeV2<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {
    pub kind: Sdltypekind,
    pub nillable: core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
    pub namens: *mut core::ffi::c_char,
    pub elements: *mut Hash,
    pub attributes: *mut Hash,
    pub restrictions: Sdlrestrictionsptr,
    pub encode: Encodeptr,
    pub model: Sdlcontentmodelptr,
    pub def: *mut core::ffi::c_char,
    pub fixed: *mut core::ffi::c_char,
    pub ref_0: *mut core::ffi::c_char,
    pub form: Sdlform,
}
impl<Hash: Copy, Sdltypekind: Copy, Sdlrestrictionsptr: Copy, Encodeptr: Copy, Sdlcontentmodelptr: Copy, Sdlform: Copy> Copy for SdltypeV2<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {}
impl<Hash: Copy, Sdltypekind: Copy, Sdlrestrictionsptr: Copy, Encodeptr: Copy, Sdlcontentmodelptr: Copy, Sdlform: Copy> Clone for SdltypeV2<Hash, Sdltypekind, Sdlrestrictionsptr, Encodeptr, Sdlcontentmodelptr, Sdlform> {
    fn clone(&self) -> Self {
        *self
    }
}

/// yyalloc (shared layout, round 83).
#[repr(C)]
pub union YyallocV2<YyState: Copy, PhpdbgStype: Copy> {
    pub yyss_alloc: YyState,
    pub yyvs_alloc: PhpdbgStype,
}
impl<YyState: Copy, PhpdbgStype: Copy> Copy for YyallocV2<YyState, PhpdbgStype> {}
impl<YyState: Copy, PhpdbgStype: Copy> Clone for YyallocV2<YyState, PhpdbgStype> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _realpath_cache_bucket (shared layout, round 83).
#[repr(C)]
pub struct RealpathCacheBucket<Time> {
    pub key: u64,
    pub path: *mut core::ffi::c_char,
    pub realpath: *mut core::ffi::c_char,
    pub next: *mut Self,
    pub expires: Time,
    pub path_len: u16,
    pub realpath_len: u16,
    pub is_dir: [u8; 1],
    pub c2rust_padding: [u8; 3],
}
impl<Time: Copy> Copy for RealpathCacheBucket<Time> {}
impl<Time: Copy> Clone for RealpathCacheBucket<Time> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_function_entry (shared layout, round 83).
#[repr(C)]
pub struct ZendFunctionEntryV2<ZifHandler, ZendInternalArgInfo> {
    pub fname: *const core::ffi::c_char,
    pub handler: ZifHandler,
    pub arg_info: *const ZendInternalArgInfo,
    pub num_args: u32,
    pub flags: u32,
    pub frameless_function_infos: *const core::ffi::c_void,
    pub doc_comment: *const core::ffi::c_char,
}
impl<ZifHandler: Copy, ZendInternalArgInfo> Copy for ZendFunctionEntryV2<ZifHandler, ZendInternalArgInfo> {}
impl<ZifHandler: Copy, ZendInternalArgInfo> Clone for ZendFunctionEntryV2<ZifHandler, ZendInternalArgInfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_reference (shared layout, round 83).
#[repr(C)]
pub struct ZendReferenceV2 {
    _private: [u8; 0],
}
impl Copy for ZendReferenceV2 {}
impl Clone for ZendReferenceV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// _fcgi_request (shared layout, round 83).
#[repr(C)]
pub struct FcgiRequest {
    _private: [u8; 0],
}
impl Copy for FcgiRequest {}
impl Clone for FcgiRequest {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_ini_builder (shared layout, round 83).
#[repr(C)]
pub struct PhpIniBuilder {
    pub value: *mut core::ffi::c_char,
    pub length: usize,
}
impl Copy for PhpIniBuilder {}
impl Clone for PhpIniBuilder {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_blacklist_entry (shared layout, round 83).
#[repr(C)]
pub struct ZendBlacklistEntry {
    pub path: *mut core::ffi::c_char,
    pub path_length: core::ffi::c_int,
    pub id: core::ffi::c_int,
}
impl Copy for ZendBlacklistEntry {}
impl Clone for ZendBlacklistEntry {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_blacklist (shared layout, round 83).
#[repr(C)]
pub struct ZendBlacklist<ZendBlacklistEntry, ZendRegexpList> {
    pub entries: *mut ZendBlacklistEntry,
    pub size: core::ffi::c_int,
    pub pos: core::ffi::c_int,
    pub regexp_list: *mut ZendRegexpList,
}
impl<ZendBlacklistEntry, ZendRegexpList> Copy for ZendBlacklist<ZendBlacklistEntry, ZendRegexpList> {}
impl<ZendBlacklistEntry, ZendRegexpList> Clone for ZendBlacklist<ZendBlacklistEntry, ZendRegexpList> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_regexp_list (shared layout, round 83).
#[repr(C)]
pub struct ZendRegexpList {
    _private: [u8; 0],
}
impl Copy for ZendRegexpList {}
impl Clone for ZendRegexpList {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_json_scanner (shared layout, round 83).
#[repr(C)]
pub struct PhpJsonScanner<Zv, PhpJsonCtype, PhpJsonErrorCode> {
    pub cursor: *mut PhpJsonCtype,
    pub token: *mut PhpJsonCtype,
    pub limit: *mut PhpJsonCtype,
    pub marker: *mut PhpJsonCtype,
    pub ctxmarker: *mut PhpJsonCtype,
    pub str_start: *mut PhpJsonCtype,
    pub pstr: *mut PhpJsonCtype,
    pub value: Zv,
    pub str_esc: core::ffi::c_int,
    pub state: core::ffi::c_int,
    pub options: core::ffi::c_int,
    pub errcode: PhpJsonErrorCode,
    pub utf8_invalid: core::ffi::c_int,
    pub utf8_invalid_count: core::ffi::c_int,
}
impl<Zv: Copy, PhpJsonCtype, PhpJsonErrorCode: Copy> Copy for PhpJsonScanner<Zv, PhpJsonCtype, PhpJsonErrorCode> {}
impl<Zv: Copy, PhpJsonCtype, PhpJsonErrorCode: Copy> Clone for PhpJsonScanner<Zv, PhpJsonCtype, PhpJsonErrorCode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_pcre_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendPcreGlobals<Zv, Hash, PhpPcreErrorCode, Pcre2GeneralContext8> {
    pub pcre_cache: Hash,
    pub backtrack_limit: i64,
    pub recursion_limit: i64,
    pub jit: bool,
    pub error_code: PhpPcreErrorCode,
    pub unmatched_null_pair: Zv,
    pub unmatched_empty_pair: Zv,
    pub gctx_zmm: *mut Pcre2GeneralContext8,
}
impl<Zv: Copy, Hash: Copy, PhpPcreErrorCode: Copy, Pcre2GeneralContext8> Copy for ZendPcreGlobals<Zv, Hash, PhpPcreErrorCode, Pcre2GeneralContext8> {}
impl<Zv: Copy, Hash: Copy, PhpPcreErrorCode: Copy, Pcre2GeneralContext8> Clone for ZendPcreGlobals<Zv, Hash, PhpPcreErrorCode, Pcre2GeneralContext8> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_random_status_state_mt19937 (shared layout, round 83).
#[repr(C)]
pub struct PhpRandomStatusStateMt19937<PhpRandomMt19937Mode> {
    pub count: u32,
    pub mode: PhpRandomMt19937Mode,
    pub state: [u32; 624],
}
impl<PhpRandomMt19937Mode: Copy> Copy for PhpRandomStatusStateMt19937<PhpRandomMt19937Mode> {}
impl<PhpRandomMt19937Mode: Copy> Clone for PhpRandomStatusStateMt19937<PhpRandomMt19937Mode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_dom_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendDomGlobals {
    pub suppress_warnings: bool,
}
impl Copy for ZendDomGlobals {}
impl Clone for ZendDomGlobals {
    fn clone(&self) -> Self {
        *self
    }
}

/// dom_html5_serialize_context (shared layout, round 83).
#[repr(C)]
pub struct DomHtml5SerializeContext<ZendResult, PhpDomPrivateData> {
    pub write_string: OptRustFn2<*mut core::ffi::c_void, *const core::ffi::c_char, ZendResult>,
    pub write_string_len: OptRustFn3<*mut core::ffi::c_void, *const core::ffi::c_char, usize, ZendResult>,
    pub application_data: *mut core::ffi::c_void,
    pub private_data: *mut PhpDomPrivateData,
}
impl<ZendResult, PhpDomPrivateData> Copy for DomHtml5SerializeContext<ZendResult, PhpDomPrivateData> {}
impl<ZendResult, PhpDomPrivateData> Clone for DomHtml5SerializeContext<ZendResult, PhpDomPrivateData> {
    fn clone(&self) -> Self {
        *self
    }
}

/// dom_token_list_object (shared layout, round 83).
#[repr(C)]
pub struct DomTokenListObject<Hash, PhpLibxmlCacheTag, DomObject> {
    pub token_set: Hash,
    pub cached_string: *mut core::ffi::c_char,
    pub cache_tag: PhpLibxmlCacheTag,
    pub dom: DomObject,
}
impl<Hash: Copy, PhpLibxmlCacheTag: Copy, DomObject: Copy> Copy for DomTokenListObject<Hash, PhpLibxmlCacheTag, DomObject> {}
impl<Hash: Copy, PhpLibxmlCacheTag: Copy, DomObject: Copy> Clone for DomTokenListObject<Hash, PhpLibxmlCacheTag, DomObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_in_scope_ns (shared layout, round 83).
#[repr(C)]
pub struct PhpDomInScopeNs<Xmlnsptr> {
    pub list: *mut Xmlnsptr,
    pub count: usize,
    pub origin_is_ns_compat: bool,
}
impl<Xmlnsptr> Copy for PhpDomInScopeNs<Xmlnsptr> {}
impl<Xmlnsptr> Clone for PhpDomInScopeNs<Xmlnsptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _mbfl_memory_device (shared layout, round 83).
#[repr(C)]
pub struct MbflMemoryDevice {
    pub buffer: *mut core::ffi::c_uchar,
    pub length: usize,
    pub pos: usize,
    pub allocsz: usize,
}
impl Copy for MbflMemoryDevice {}
impl Clone for MbflMemoryDevice {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_mb_regex_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendMbRegexGlobals {
    _private: [u8; 0],
}
impl Copy for ZendMbRegexGlobals {}
impl Clone for ZendMbRegexGlobals {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_mbstring_globals (shared layout, round 83).
#[repr(C)]
pub struct ZendMbstringGlobals<Str, Hash, MbflEncoding, MbflNoEncoding, MbflNoLanguage, ZendMbRegexGlobals> {
    pub internal_encoding_name: *mut core::ffi::c_char,
    pub internal_encoding: *const MbflEncoding,
    pub current_internal_encoding: *const MbflEncoding,
    pub http_output_encoding: *const MbflEncoding,
    pub current_http_output_encoding: *const MbflEncoding,
    pub http_input_identify: *const MbflEncoding,
    pub http_input_identify_get: *const MbflEncoding,
    pub http_input_identify_post: *const MbflEncoding,
    pub http_input_identify_cookie: *const MbflEncoding,
    pub http_input_identify_string: *const MbflEncoding,
    pub http_input_list: *mut *const MbflEncoding,
    pub http_input_list_size: usize,
    pub detect_order_list: *mut *const MbflEncoding,
    pub detect_order_list_size: usize,
    pub current_detect_order_list: *mut *const MbflEncoding,
    pub current_detect_order_list_size: usize,
    pub default_detect_order_list: *mut MbflNoEncoding,
    pub default_detect_order_list_size: usize,
    pub all_encodings_list: *mut Hash,
    pub filter_illegal_mode: core::ffi::c_int,
    pub filter_illegal_substchar: u32,
    pub current_filter_illegal_mode: core::ffi::c_int,
    pub current_filter_illegal_substchar: u32,
    pub language: MbflNoLanguage,
    pub encoding_translation: bool,
    pub strict_detection: bool,
    pub illegalchars: usize,
    pub outconv_enabled: bool,
    pub outconv_state: core::ffi::c_uint,
    pub http_output_conv_mimetypes: *mut core::ffi::c_void,
    pub mb_regex_globals: *mut ZendMbRegexGlobals,
    pub regex_stack_limit: i64,
    pub last_used_encoding_name: *mut Str,
    pub last_used_encoding: *const MbflEncoding,
    pub internal_encoding_set: bool,
    pub http_output_set: bool,
    pub http_input_set: bool,
    pub regex_retry_limit: i64,
}
impl<Str, Hash: Copy, MbflEncoding, MbflNoEncoding, MbflNoLanguage: Copy, ZendMbRegexGlobals> Copy for ZendMbstringGlobals<Str, Hash, MbflEncoding, MbflNoEncoding, MbflNoLanguage, ZendMbRegexGlobals> {}
impl<Str, Hash: Copy, MbflEncoding, MbflNoEncoding, MbflNoLanguage: Copy, ZendMbRegexGlobals> Clone for ZendMbstringGlobals<Str, Hash, MbflEncoding, MbflNoEncoding, MbflNoLanguage, ZendMbRegexGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// msgpack_var_hash (shared layout, round 83).
#[repr(C)]
pub struct MsgpackVarHash<Hash> {
    pub first: *mut core::ffi::c_void,
    pub last: *mut core::ffi::c_void,
    pub first_dtor: *mut core::ffi::c_void,
    pub last_dtor: *mut core::ffi::c_void,
    pub allowed_classes: *mut Hash,
}
impl<Hash: Copy> Copy for MsgpackVarHash<Hash> {}
impl<Hash: Copy> Clone for MsgpackVarHash<Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// msgpack_unpack_data (shared layout, round 83).
#[repr(C)]
pub struct MsgpackUnpackData<Zv, MsgpackVarHash> {
    pub retval: *mut Zv,
    pub eof: *const core::ffi::c_char,
    pub type_0: core::ffi::c_int,
    pub count: core::ffi::c_uint,
    pub deps: core::ffi::c_long,
    pub stack: [core::ffi::c_long; 1024],
    pub var_hash: MsgpackVarHash,
}
impl<Zv: Copy, MsgpackVarHash: Copy> Copy for MsgpackUnpackData<Zv, MsgpackVarHash> {}
impl<Zv: Copy, MsgpackVarHash: Copy> Clone for MsgpackUnpackData<Zv, MsgpackVarHash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_dbgp_arg (shared layout, round 83).
#[repr(C)]
pub struct XdebugDbgpArg {
    pub value: [*mut XdebugStr; 27],
}
impl Copy for XdebugDbgpArg {}
impl Clone for XdebugDbgpArg {
    fn clone(&self) -> Self {
        *self
    }
}

/// _xdebug_eval_info (shared layout, round 83).
#[repr(C)]
pub struct XdebugEvalInfo<Str> {
    pub id: core::ffi::c_int,
    pub refcount: core::ffi::c_int,
    pub contents: *mut Str,
}
impl<Str> Copy for XdebugEvalInfo<Str> {}
impl<Str> Clone for XdebugEvalInfo<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// xdebug_path_mapping (shared layout, round 83).
#[repr(C)]
pub struct XdebugPathMapping<Un> {
    pub type_0: core::ffi::c_int,
    pub ref_count: core::ffi::c_int,
    pub remote_path: *mut XdebugStr,
    pub m: Un,
}
impl<Un: Copy> Copy for XdebugPathMapping<Un> {}
impl<Un: Copy> Clone for XdebugPathMapping<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// event_config (shared layout, round 83).
#[repr(C)]
pub struct EventConfig {
    _private: [u8; 0],
}
impl Copy for EventConfig {}
impl Clone for EventConfig {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_config_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventConfig<Hash, EventConfig, ZendObject> {
    pub ptr: *mut EventConfig,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Hash: Copy, EventConfig, ZendObject: Copy> Copy for PhpEventConfig<Hash, EventConfig, ZendObject> {}
impl<Hash: Copy, EventConfig, ZendObject: Copy> Clone for PhpEventConfig<Hash, EventConfig, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// evconnlistener (shared layout, round 83).
#[repr(C)]
pub struct Evconnlistener {
    _private: [u8; 0],
}
impl Copy for Evconnlistener {}
impl Clone for Evconnlistener {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_listener_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventListener<Zv, Hash, Evconnlistener, ZendObject, PhpEventCallback> {
    pub listener: *mut Evconnlistener,
    pub base_obj: *mut ZendObject,
    pub self_0: Zv,
    pub data: Zv,
    pub cb: PhpEventCallback,
    pub cb_err: PhpEventCallback,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Zv: Copy, Hash: Copy, Evconnlistener, ZendObject: Copy, PhpEventCallback: Copy> Copy for PhpEventListener<Zv, Hash, Evconnlistener, ZendObject, PhpEventCallback> {}
impl<Zv: Copy, Hash: Copy, Evconnlistener, ZendObject: Copy, PhpEventCallback: Copy> Clone for PhpEventListener<Zv, Hash, Evconnlistener, ZendObject, PhpEventCallback> {
    fn clone(&self) -> Self {
        *self
    }
}

/// evhttp_connection (shared layout, round 83).
#[repr(C)]
pub struct EvhttpConnection {
    _private: [u8; 0],
}
impl Copy for EvhttpConnection {}
impl Clone for EvhttpConnection {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_event_http_conn_t (shared layout, round 83).
#[repr(C)]
pub struct PhpEventHttpConn<Zv, Hash, EvhttpConnection, PhpEventCallback, ZendObject> {
    pub conn: *mut EvhttpConnection,
    pub base: Zv,
    pub dns_base: Zv,
    pub self_0: Zv,
    pub data_closecb: Zv,
    pub cb_close: PhpEventCallback,
    pub internal: bool,
    pub prop_handler: *mut Hash,
    pub zo: ZendObject,
}
impl<Zv: Copy, Hash: Copy, EvhttpConnection, PhpEventCallback: Copy, ZendObject: Copy> Copy for PhpEventHttpConn<Zv, Hash, EvhttpConnection, PhpEventCallback, ZendObject> {}
impl<Zv: Copy, Hash: Copy, EvhttpConnection, PhpEventCallback: Copy, ZendObject: Copy> Clone for PhpEventHttpConn<Zv, Hash, EvhttpConnection, PhpEventCallback, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_pgsql_db_handle (shared layout, round 83).
#[repr(C)]
pub struct PdoPgsqlDbHandle<Hash, Pgconn, PdoPgsqlErrorInfo, Oid, ZendFcallInfoCache, PdoPgsqlStmt> {
    pub server: *mut Pgconn,
    pub attached_in_stmt_dtor__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
    pub einfo: PdoPgsqlErrorInfo,
    pub pgoid: Oid,
    pub stmt_counter: core::ffi::c_uint,
    pub emulate_prepares: bool,
    pub disable_prepares: bool,
    pub lob_streams: *mut Hash,
    pub notice_callback: *mut ZendFcallInfoCache,
    pub default_fetching_laziness: bool,
    pub running_stmt: *mut PdoPgsqlStmt,
}
impl<Hash: Copy, Pgconn, PdoPgsqlErrorInfo: Copy, Oid: Copy, ZendFcallInfoCache, PdoPgsqlStmt> Copy for PdoPgsqlDbHandle<Hash, Pgconn, PdoPgsqlErrorInfo, Oid, ZendFcallInfoCache, PdoPgsqlStmt> {}
impl<Hash: Copy, Pgconn, PdoPgsqlErrorInfo: Copy, Oid: Copy, ZendFcallInfoCache, PdoPgsqlStmt> Clone for PdoPgsqlDbHandle<Hash, Pgconn, PdoPgsqlErrorInfo, Oid, ZendFcallInfoCache, PdoPgsqlStmt> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_pgsql_stmt (shared layout, round 83).
#[repr(C)]
pub struct PdoPgsqlStmt<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {
    pub H: *mut PdoPgsqlDbHandle,
    pub result: *mut Pgresult,
    pub cols: *mut PdoPgsqlColumn,
    pub cursor_name: *mut core::ffi::c_char,
    pub stmt_name: *mut core::ffi::c_char,
    pub query: *mut Str,
    pub param_values: *mut *mut core::ffi::c_char,
    pub param_lengths: *mut core::ffi::c_int,
    pub param_formats: *mut core::ffi::c_int,
    pub param_types: *mut Oid,
    pub current_row: core::ffi::c_int,
    pub is_prepared: bool,
    pub is_cursor_declared: bool,
    pub is_unbuffered: bool,
    pub is_running_unbuffered: bool,
}
impl<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> Copy for PdoPgsqlStmt<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {}
impl<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> Clone for PdoPgsqlStmt<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_pgsql_column (shared layout, round 83).
#[repr(C)]
pub struct PdoPgsqlColumn<Oid> {
    pub pgsql_type: Oid,
}
impl<Oid: Copy> Copy for PdoPgsqlColumn<Oid> {}
impl<Oid: Copy> Clone for PdoPgsqlColumn<Oid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_pgsql_error_info (shared layout, round 83).
#[repr(C)]
pub struct PdoPgsqlErrorInfo {
    pub file: *const core::ffi::c_char,
    pub line: core::ffi::c_int,
    pub errcode: core::ffi::c_uint,
    pub errmsg: *mut core::ffi::c_char,
}
impl Copy for PdoPgsqlErrorInfo {}
impl Clone for PdoPgsqlErrorInfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_sqlite_db_handle (shared layout, round 83).
#[repr(C)]
pub struct PdoSqliteDbHandle<Sqlite3, PdoSqliteErrorInfo, PdoSqliteFunc, PdoSqliteCollation, ZendFcallInfoCache, PdoSqliteTransactionMode> {
    pub db: *mut Sqlite3,
    pub einfo: PdoSqliteErrorInfo,
    pub funcs: *mut PdoSqliteFunc,
    pub collations: *mut PdoSqliteCollation,
    pub authorizer_fcc: ZendFcallInfoCache,
    pub transaction_mode: PdoSqliteTransactionMode,
}
impl<Sqlite3, PdoSqliteErrorInfo: Copy, PdoSqliteFunc, PdoSqliteCollation, ZendFcallInfoCache: Copy, PdoSqliteTransactionMode: Copy> Copy for PdoSqliteDbHandle<Sqlite3, PdoSqliteErrorInfo, PdoSqliteFunc, PdoSqliteCollation, ZendFcallInfoCache, PdoSqliteTransactionMode> {}
impl<Sqlite3, PdoSqliteErrorInfo: Copy, PdoSqliteFunc, PdoSqliteCollation, ZendFcallInfoCache: Copy, PdoSqliteTransactionMode: Copy> Clone for PdoSqliteDbHandle<Sqlite3, PdoSqliteErrorInfo, PdoSqliteFunc, PdoSqliteCollation, ZendFcallInfoCache, PdoSqliteTransactionMode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_sqlite_collation (shared layout, round 83).
#[repr(C)]
pub struct PdoSqliteCollation<Str, ZendFcallInfoCache> {
    pub next: *mut Self,
    pub name: *mut Str,
    pub callback: ZendFcallInfoCache,
}
impl<Str, ZendFcallInfoCache: Copy> Copy for PdoSqliteCollation<Str, ZendFcallInfoCache> {}
impl<Str, ZendFcallInfoCache: Copy> Clone for PdoSqliteCollation<Str, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_sqlite_func (shared layout, round 83).
#[repr(C)]
pub struct PdoSqliteFunc<Str, ZendFcallInfoCache> {
    pub next: *mut Self,
    pub argc: core::ffi::c_int,
    pub funcname: *mut Str,
    pub func: ZendFcallInfoCache,
    pub step: ZendFcallInfoCache,
    pub fini: ZendFcallInfoCache,
}
impl<Str, ZendFcallInfoCache: Copy> Copy for PdoSqliteFunc<Str, ZendFcallInfoCache> {}
impl<Str, ZendFcallInfoCache: Copy> Clone for PdoSqliteFunc<Str, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// pdo_sqlite_error_info (shared layout, round 83).
#[repr(C)]
pub struct PdoSqliteErrorInfo {
    pub file: *const core::ffi::c_char,
    pub line: core::ffi::c_int,
    pub errcode: core::ffi::c_uint,
    pub errmsg: *mut core::ffi::c_char,
}
impl Copy for PdoSqliteErrorInfo {}
impl Clone for PdoSqliteErrorInfo {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed33V3<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed33V3<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed33V3<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed35V3 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed35V3 {}
impl Clone for C2rustunnamed35V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed27V3<Db> {
    pub tqe_next: *mut Db,
    pub tqe_prev: *mut *mut Db,
}
impl<Db> Copy for C2rustunnamed27V3<Db> {}
impl<Db> Clone for C2rustunnamed27V3<Db> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed30V3 {
    pub name: *mut core::ffi::c_char,
    pub line: u64,
}
impl Copy for C2rustunnamed30V3 {}
impl Clone for C2rustunnamed30V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed31V3<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed31V3<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed31V3<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed32V3<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed32V3<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed32V3<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed34V4 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed34V4 {}
impl Clone for C2rustunnamed34V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed36V3<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed36V3<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed36V3<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V10<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> {
    pub hex: LxbCssValueColorHex,
    pub rgb: LxbCssValueColorRgba,
    pub hsl: LxbCssValueColorHsla,
    pub hwb: LxbCssValueColorHsla,
    pub lab: LxbCssValueColorLab,
    pub lch: LxbCssValueColorLch,
}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Copy for C2rustunnamed1V10<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {}
impl<LxbCssValueColorHex: Copy, LxbCssValueColorRgba: Copy, LxbCssValueColorHsla: Copy, LxbCssValueColorLab: Copy, LxbCssValueColorLch: Copy> Clone for C2rustunnamed1V10<LxbCssValueColorHex, LxbCssValueColorRgba, LxbCssValueColorHsla, LxbCssValueColorLab, LxbCssValueColorLch> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V18<Zv> {
    pub data: Zv,
    pub key: Zv,
    pub pos: i64,
}
impl<Zv: Copy> Copy for C2rustunnamed20V18<Zv> {}
impl<Zv: Copy> Clone for C2rustunnamed20V18<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V10<PhpStream, PhpStreamXportCryptMethod> {
    pub session: *mut PhpStream,
    pub activate: core::ffi::c_int,
    pub method: PhpStreamXportCryptMethod,
}
impl<PhpStream, PhpStreamXportCryptMethod: Copy> Copy for C2rustunnamed23V10<PhpStream, PhpStreamXportCryptMethod> {}
impl<PhpStream, PhpStreamXportCryptMethod: Copy> Clone for C2rustunnamed23V10<PhpStream, PhpStreamXportCryptMethod> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed24V9<SyscallSlong: Copy> {
    pub ru_minflt: core::ffi::c_long,
    pub __ru_minflt_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed24V9<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed24V9<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed25V7<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {
    pub ptr: *mut core::ffi::c_char,
    pub otherName: *mut Othername,
    pub rfc822Name: *mut Asn1Ia5string,
    pub dNSName: *mut Asn1Ia5string,
    pub x400Address: *mut Asn1String,
    pub directoryName: *mut X509Name,
    pub ediPartyName: *mut Edipartyname,
    pub uniformResourceIdentifier: *mut Asn1Ia5string,
    pub iPAddress: *mut Asn1OctetString,
    pub registeredID: *mut Asn1Object,
    pub ip: *mut Asn1OctetString,
    pub dirn: *mut X509Name,
    pub ia5: *mut Asn1Ia5string,
    pub rid: *mut Asn1Object,
    pub other: *mut Asn1Type,
}
impl<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> Copy for C2rustunnamed25V7<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {}
impl<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> Clone for C2rustunnamed25V7<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_29 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed29V3 {
    pub class: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
}
impl Copy for C2rustunnamed29V3 {}
impl Clone for C2rustunnamed29V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V9<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V9<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V9<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed26V5 {
    pub len: usize,
    pub name: *const core::ffi::c_char,
}
impl Copy for C2rustunnamed26V5 {}
impl Clone for C2rustunnamed26V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_37 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed37V2 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed37V2 {}
impl Clone for C2rustunnamed37V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V10<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed2V10<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed2V10<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_28 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed28V3 {
    pub len: usize,
    pub name: *const core::ffi::c_char,
}
impl Copy for C2rustunnamed28V3 {}
impl Clone for C2rustunnamed28V3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V14<MbflConvertFilter> {
    pub encoder: MbflConvertFilter,
    pub decoder: MbflConvertFilter,
    pub p: *const core::ffi::c_uchar,
    pub pos: usize,
}
impl<MbflConvertFilter: Copy> Copy for C2rustunnamed0V14<MbflConvertFilter> {}
impl<MbflConvertFilter: Copy> Clone for C2rustunnamed0V14<MbflConvertFilter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_38 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed38<SyscallSlong: Copy> {
    pub ru_msgsnd: core::ffi::c_long,
    pub __ru_msgsnd_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed38<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed38<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_39 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed39<SyscallSlong: Copy> {
    pub ru_oublock: core::ffi::c_long,
    pub __ru_oublock_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed39<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed39<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}


/// zend_string (shared layout, round 83).
#[repr(C)]
pub struct ZendStringV2 {
    _private: [u8; 0],
}
impl Copy for ZendStringV2 {}
impl Clone for ZendStringV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_value (shared layout, round 83).
#[repr(C)]
pub union ZendValueV2<Str> {
    pub lval: i64,
    pub str_0: *mut Str,
    pub ptr: *mut core::ffi::c_void,
}
impl<Str> Copy for ZendValueV2<Str> {}
impl<Str> Clone for ZendValueV2<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zval (shared layout, round 83).
#[repr(C)]
pub struct ZvalV2<ZendValue> {
    pub value: ZendValue,
    pub u1: u32,
    pub u2: u32,
}
impl<ZendValue: Copy> Copy for ZvalV2<ZendValue> {}
impl<ZendValue: Copy> Clone for ZvalV2<ZendValue> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zend_execute_data (shared layout, round 83).
#[repr(C)]
pub struct ZendExecuteDataV2 {
    _private: [u8; 0],
}
impl Copy for ZendExecuteDataV2 {}
impl Clone for ZendExecuteDataV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// clusterFoldItem (shared layout, round 83).
#[repr(C)]
pub struct ClusterfolditemV2<ClusterCb, Rediscmdctx> {
    pub callback: ClusterCb,
    pub slot: core::ffi::c_ushort,
    pub ctx: Rediscmdctx,
    pub next: *mut Self,
    pub flags: u8,
}
impl<ClusterCb: Copy, Rediscmdctx: Copy> Copy for ClusterfolditemV2<ClusterCb, Rediscmdctx> {}
impl<ClusterCb: Copy, Rediscmdctx: Copy> Clone for ClusterfolditemV2<ClusterCb, Rediscmdctx> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_event_s (shared layout, round 83).
#[repr(C)]
pub struct FpmEventSV2 {
    _private: [u8; 0],
}
impl Copy for FpmEventSV2 {}
impl Clone for FpmEventSV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// dba_info (shared layout, round 83).
#[repr(C)]
pub struct DbaInfoV2<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    pub dbf: *mut core::ffi::c_void,
    pub path: *mut Str,
    pub mode: DbaMode,
    pub fp: *mut PhpStream,
    pub fd: core::ffi::c_int,
    pub file_permission: core::ffi::c_int,
    pub map_size: i64,
    pub driver_flags: i64,
    pub flags: core::ffi::c_int,
    pub hnd: *const DbaHandler,
    pub lock: DbaLock,
}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Copy for DbaInfoV2<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Clone for DbaInfoV2<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zlog_stream (shared layout, round 83).
#[repr(C)]
pub struct ZlogStreamV2<ZlogStreamBuffer> {
    pub flags: core::ffi::c_int,
    pub use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [u8; 2],
    pub c2rust_padding: [u8; 2],
    pub fd: core::ffi::c_int,
    pub line: core::ffi::c_int,
    pub child_pid: core::ffi::c_int,
    pub function: *const core::ffi::c_char,
    pub buf: ZlogStreamBuffer,
    pub len: usize,
    pub buf_init_size: usize,
    pub prefix_len: usize,
    pub msg_prefix: *mut core::ffi::c_char,
    pub msg_prefix_len: usize,
    pub msg_suffix: *mut core::ffi::c_char,
    pub msg_suffix_len: usize,
    pub msg_final_suffix: *mut core::ffi::c_char,
    pub msg_final_suffix_len: usize,
}
impl<ZlogStreamBuffer: Copy> Copy for ZlogStreamV2<ZlogStreamBuffer> {}
impl<ZlogStreamBuffer: Copy> Clone for ZlogStreamV2<ZlogStreamBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}

/// RedisSock (shared layout, round 83).
#[repr(C)]
pub struct RedissockV2<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {
    pub type_0: Redissocktype,
    pub stream: *mut PhpStream,
    pub host: *mut Str,
    pub port: core::ffi::c_int,
    pub user: *mut Str,
    pub pass: *mut Str,
    pub context: *mut Hash,
    pub timeout: core::ffi::c_double,
    pub read_timeout: core::ffi::c_double,
    pub retry_interval: core::ffi::c_long,
    pub max_retries: core::ffi::c_int,
    pub backoff: Redisbackoff,
    pub status: RedisSockStatus,
    pub persistent: bool,
    pub watching: bool,
    pub persistent_id: *mut Str,
    pub subs: [*mut Hash; 3],
    pub serializer: RedisSerializer,
    pub pack_ignore_numbers: bool,
    pub compression: core::ffi::c_int,
    pub compression_level: core::ffi::c_int,
    pub dbNumber: core::ffi::c_long,
    pub prefix: *mut Str,
    pub hello: Redishello,
    pub mode: core::ffi::c_short,
    pub reply_callback: *mut FoldItem,
    pub reply_callback_count: usize,
    pub reply_callback_capacity: usize,
    pub pipeline_cmd: SmartString,
    pub err: *mut Str,
    pub scan: core::ffi::c_int,
    pub readonly: bool,
    pub reply_literal: bool,
    pub null_mbulk_as_null: bool,
    pub tcp_keepalive: bool,
    pub txBytes: usize,
    pub rxBytes: usize,
    pub flags: u8,
}
impl<Str, Hash: Copy, Redissocktype: Copy, PhpStream, Redisbackoff: Copy, RedisSockStatus: Copy, RedisSerializer: Copy, Redishello: Copy, FoldItem, SmartString: Copy> Copy for RedissockV2<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {}
impl<Str, Hash: Copy, Redissocktype: Copy, PhpStream, Redisbackoff: Copy, RedisSockStatus: Copy, RedisSerializer: Copy, Redishello: Copy, FoldItem, SmartString: Copy> Clone for RedissockV2<Str, Hash, Redissocktype, PhpStream, Redisbackoff, RedisSockStatus, RedisSerializer, Redishello, FoldItem, SmartString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_obj_map_handler (shared layout, round 83).
#[repr(C)]
pub struct PhpDomObjMapHandlerV2<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    pub length: OptRustFn1<*mut DomNnodemapObject, i64>,
    pub get_item: OptRustFn3<*mut DomNnodemapObject, i64, *mut Zv, ()>,
    pub get_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, Xmlnodeptr>,
    pub has_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, bool>,
    pub collection_named_item_iter: OptRustFn2<*mut DomNnodemapObject, *mut PhpDomObjMapCollectionIter, ()>,
    pub use_cache: bool,
    pub nameless: bool,
}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Copy for PhpDomObjMapHandlerV2<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Clone for PhpDomObjMapHandlerV2<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// fpm_scoreboard_s (shared layout, round 83).
#[repr(C)]
pub struct FpmScoreboardSV2 {
    _private: [u8; 0],
}
impl Copy for FpmScoreboardSV2 {}
impl Clone for FpmScoreboardSV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// _php_output_buffer (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputBufferV2 {
    pub data: *mut core::ffi::c_char,
    pub size: usize,
    pub used: usize,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
impl Copy for PhpOutputBufferV2 {}
impl Clone for PhpOutputBufferV2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V18<EnumFuncStatus> {
    pub plugin_shutdown: OptRustFn1<*mut core::ffi::c_void, EnumFuncStatus>,
}
impl<EnumFuncStatus> Copy for C2rustunnamed15V18<EnumFuncStatus> {}
impl<EnumFuncStatus> Clone for C2rustunnamed15V18<EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V18 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamed16V18 {}
impl Clone for C2rustunnamed16V18 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V18<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed17V18<Generator> {}
impl<Generator> Clone for C2rustunnamed17V18<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V18 {
    pub ttisgmtcnt: u32,
    pub ttisstdcnt: u32,
    pub leapcnt: u32,
    pub timecnt: u32,
    pub typecnt: u32,
    pub charcnt: u32,
}
impl Copy for C2rustunnamed18V18 {}
impl Clone for C2rustunnamed18V18 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V18<ZendObject, DeferredUnserializeCall: Copy> {
    pub wakeup: *mut ZendObject,
    pub unserialize: DeferredUnserializeCall,
}
impl<ZendObject, DeferredUnserializeCall: Copy> Copy for C2rustunnamed19V18<ZendObject, DeferredUnserializeCall> {}
impl<ZendObject, DeferredUnserializeCall: Copy> Clone for C2rustunnamed19V18<ZendObject, DeferredUnserializeCall> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V11<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed1V11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed1V11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V19 {
    pub default_entity: *const core::ffi::c_char,
    pub size: core::ffi::c_uint,
    pub default_entity_len: core::ffi::c_ushort,
}
impl Copy for C2rustunnamed20V19 {}
impl Clone for C2rustunnamed20V19 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed27V4 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamed27V4 {}
impl Clone for C2rustunnamed27V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed33V4 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed33V4 {}
impl Clone for C2rustunnamed33V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V10<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V10<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V10<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed23V11 {
    pub str_0: *const core::ffi::c_char,
    pub len: usize,
}
impl Copy for C2rustunnamed23V11 {}
impl Clone for C2rustunnamed23V11 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V10<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed24V10<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed24V10<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed25V8<Un1: Copy, Un2: Copy, ZendObject> {
    pub column: core::ffi::c_int,
    pub cls: Un1,
    pub func: Un2,
    pub into: *mut ZendObject,
}
impl<Un1: Copy, Un2: Copy, ZendObject> Copy for C2rustunnamed25V8<Un1, Un2, ZendObject> {}
impl<Un1: Copy, Un2: Copy, ZendObject> Clone for C2rustunnamed25V8<Un1, Un2, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed26V6<ZendFcallInfoCache> {
    pub fcc: ZendFcallInfoCache,
}
impl<ZendFcallInfoCache: Copy> Copy for C2rustunnamed26V6<ZendFcallInfoCache> {}
impl<ZendFcallInfoCache: Copy> Clone for C2rustunnamed26V6<ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed30V4<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed30V4<Zv, Hash, ZendRefcounted> {}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed30V4<Zv, Hash, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed31V4 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed31V4 {}
impl Clone for C2rustunnamed31V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed32V4 {
    pub no: core::ffi::c_int,
}
impl Copy for C2rustunnamed32V4 {}
impl Clone for C2rustunnamed32V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed34V5 {
    pub name: *mut core::ffi::c_char,
    pub line: u64,
}
impl Copy for C2rustunnamed34V5 {}
impl Clone for C2rustunnamed34V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed35V4<SyscallSlong: Copy> {
    pub ru_nvcsw: core::ffi::c_long,
    pub __ru_nvcsw_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed35V4<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed35V4<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed36V4<SyscallSlong: Copy> {
    pub ru_nsignals: core::ffi::c_long,
    pub __ru_nsignals_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed36V4<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed36V4<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_dbh_t (shared layout, round 83).
#[repr(C)]
pub struct PdoDbhV2<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {
    pub methods: *const PdoDbhMethods,
    pub driver_data: *mut core::ffi::c_void,
    pub username: *mut core::ffi::c_char,
    pub password: *mut core::ffi::c_char,
    pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: u8,
    pub error_mode: u8,
    pub oracle_nulls: u8,
    pub native_case: u8,
    pub desired_case: u8,
    pub max_escaped_char_length: u8,
    pub data_source: *const core::ffi::c_char,
    pub data_source_len: usize,
    pub error_code: PdoErrorType,
    pub default_fetch_type: u16,
    pub persistent_id: *const core::ffi::c_char,
    pub persistent_id_len: usize,
    pub refcount: u32,
    pub cls_methods: [*mut Hash; 2],
    pub driver: *mut PdoDriver,
    pub def_stmt_ce: *mut ZendClassEntry,
    pub def_stmt_ctor_args: Zv,
    pub query_stmt: *mut PdoStmt,
    pub query_stmt_obj: *mut ZendObject,
}
impl<Zv: Copy, Hash: Copy, PdoDbhMethods, PdoErrorType: Copy, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> Copy for PdoDbhV2<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {}
impl<Zv: Copy, Hash: Copy, PdoDbhMethods, PdoErrorType: Copy, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> Clone for PdoDbhV2<Zv, Hash, PdoDbhMethods, PdoErrorType, PdoDriver, ZendClassEntry, PdoStmt, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _pdo_stmt_t (shared layout, round 83).
#[repr(C)]
pub struct PdoStmtV2<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {
    pub methods: *const PdoStmtMethods,
    pub driver_data: *mut core::ffi::c_void,
    pub error_code: PdoErrorType,
    pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut Hash,
    pub bound_param_map: *mut Hash,
    pub bound_columns: *mut Hash,
    pub columns: *mut PdoColumnData,
    pub column_count: i32,
    pub default_fetch_type: PdoFetchType,
    pub fetch: Un,
    pub lazy_object_ref: *mut ZendObject,
    pub dbh: *mut PdoDbh,
    pub database_object_handle: *mut ZendObject,
    pub row_count: i64,
    pub query_string: *mut Str,
    pub active_query_string: *mut Str,
    pub named_rewrite_template: *const core::ffi::c_char,
    pub std: ZendObject,
}
impl<Un: Copy, Str, Hash: Copy, PdoStmtMethods, PdoErrorType: Copy, PdoColumnData, PdoFetchType: Copy, ZendObject: Copy, PdoDbh> Copy for PdoStmtV2<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {}
impl<Un: Copy, Str, Hash: Copy, PdoStmtMethods, PdoErrorType: Copy, PdoColumnData, PdoFetchType: Copy, ZendObject: Copy, PdoDbh> Clone for PdoStmtV2<Un, Str, Hash, PdoStmtMethods, PdoErrorType, PdoColumnData, PdoFetchType, ZendObject, PdoDbh> {
    fn clone(&self) -> Self {
        *self
    }
}

/// UriMemoryManagerStruct (shared layout, round 83).
#[repr(C)]
pub struct UrimemorymanagerstructV2<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {
    pub malloc: Urifuncmalloc,
    pub calloc: Urifunccalloc,
    pub realloc: Urifuncrealloc,
    pub reallocarray: Urifuncreallocarray,
    pub free: Urifuncfree,
    pub userData: *mut core::ffi::c_void,
}
impl<Urifuncmalloc: Copy, Urifunccalloc: Copy, Urifuncrealloc: Copy, Urifuncreallocarray: Copy, Urifuncfree: Copy> Copy for UrimemorymanagerstructV2<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {}
impl<Urifuncmalloc: Copy, Urifunccalloc: Copy, Urifuncrealloc: Copy, Urifuncreallocarray: Copy, Urifuncfree: Copy> Clone for UrimemorymanagerstructV2<Urifuncmalloc, Urifunccalloc, Urifuncrealloc, Urifuncreallocarray, Urifuncfree> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_function_entry (shared layout, round 83).
#[repr(C)]
pub struct ZendFunctionEntryV3 {
    _private: [u8; 0],
}
impl Copy for ZendFunctionEntryV3 {}
impl Clone for ZendFunctionEntryV3 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V19<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed15V19<Generator> {}
impl<Generator> Clone for C2rustunnamed15V19<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V19<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    pub get_auth_data: FuncAuthPluginGetAuthData,
    pub handle_server_response: FuncAuthPluginHandleServerResponse,
}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Copy for C2rustunnamed16V19<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {}
impl<FuncAuthPluginGetAuthData: Copy, FuncAuthPluginHandleServerResponse: Copy> Clone for C2rustunnamed16V19<FuncAuthPluginGetAuthData, FuncAuthPluginHandleServerResponse> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V19 {
    pub no: core::ffi::c_int,
}
impl Copy for C2rustunnamed17V19 {}
impl Clone for C2rustunnamed17V19 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V19<DbTxn> {
    pub tqe_next: *mut DbTxn,
    pub tqe_prev: *mut *mut DbTxn,
}
impl<DbTxn> Copy for C2rustunnamed18V19<DbTxn> {}
impl<DbTxn> Clone for C2rustunnamed18V19<DbTxn> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V19 {
    pub error_level: core::ffi::c_long,
    pub phrase: *const core::ffi::c_char,
    pub directives: [*const core::ffi::c_char; 19],
}
impl Copy for C2rustunnamed19V19 {}
impl Clone for C2rustunnamed19V19 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V20 {
    pub ptr: *mut core::ffi::c_void,
    pub ival: core::ffi::c_int,
}
impl Copy for C2rustunnamed15V20 {}
impl Clone for C2rustunnamed15V20 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V20<MysqlndStats, MysqlndString> {
    pub values: *mut MysqlndStats,
    pub names: *const MysqlndString,
}
impl<MysqlndStats, MysqlndString> Copy for C2rustunnamed16V20<MysqlndStats, MysqlndString> {}
impl<MysqlndStats, MysqlndString> Clone for C2rustunnamed16V20<MysqlndStats, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V20 {
    pub ttisgmtcnt: u64,
    pub ttisstdcnt: u64,
    pub leapcnt: u64,
    pub timecnt: u64,
    pub typecnt: u64,
    pub charcnt: u64,
}
impl Copy for C2rustunnamed17V20 {}
impl Clone for C2rustunnamed17V20 {
    fn clone(&self) -> Self {
        *self
    }
}

/// php_dom_obj_map_handler (shared layout, round 83).
#[repr(C)]
pub struct PhpDomObjMapHandlerV3<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    pub length: OptRustFn1<*mut DomNnodemapObject, i64>,
    pub get_item: OptRustFn3<*mut DomNnodemapObject, i64, *mut Zv, ()>,
    pub get_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, Xmlnodeptr>,
    pub has_ns_named_item: OptRustFn3<*mut DomNnodemapObject, *const Str, *const core::ffi::c_char, bool>,
    pub collection_named_item_iter: OptRustFn2<*mut DomNnodemapObject, *mut PhpDomObjMapCollectionIter, ()>,
    pub use_cache: bool,
    pub nameless: bool,
}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Copy for PhpDomObjMapHandlerV3<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {}
impl<Str, Zv: Copy, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> Clone for PhpDomObjMapHandlerV3<Str, Zv, DomNnodemapObject, Xmlnodeptr, PhpDomObjMapCollectionIter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// dba_info (shared layout, round 83).
#[repr(C)]
pub struct DbaInfoV3<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    pub dbf: *mut core::ffi::c_void,
    pub path: *mut Str,
    pub mode: DbaMode,
    pub fp: *mut PhpStream,
    pub fd: core::ffi::c_int,
    pub file_permission: core::ffi::c_int,
    pub map_size: i64,
    pub driver_flags: i64,
    pub flags: core::ffi::c_int,
    pub hnd: *const DbaHandler,
    pub lock: DbaLock,
}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Copy for DbaInfoV3<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {}
impl<Str, DbaMode: Copy, PhpStream, DbaHandler, DbaLock: Copy> Clone for DbaInfoV3<Str, DbaMode, PhpStream, DbaHandler, DbaLock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V20<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed18V20<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed18V20<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V20 {
    pub returncode: core::ffi::c_int,
}
impl Copy for C2rustunnamed19V20 {}
impl Clone for C2rustunnamed19V20 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed20V20<SyscallSlong: Copy> {
    pub ru_oublock: core::ffi::c_long,
    pub __ru_oublock_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed20V20<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed20V20<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V12 {
    pub s: [core::ffi::c_char; 4],
    pub u: u32,
}
impl Copy for C2rustunnamed1V12 {}
impl Clone for C2rustunnamed1V12 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V11<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V11<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}



/// zend_class_entry (shared layout, round 83).
#[repr(C)]
pub struct ZendClassEntryV2<Str, ZendFunctionEntry> {
    pub type_0: core::ffi::c_char,
    pub _pad0: [u8; 7],
    pub name: *mut Str,
    pub _pad1: [u8; 360 - 16],
    pub default_object_handlers: *const core::ffi::c_void,
    pub _pad2: [u8; 384 - 368],
    pub create_object:
        OptRustFn1<*mut Self, *mut core::ffi::c_void>,
    pub _pad3: [u8; 504 - 392],
    pub builtin_functions: *const ZendFunctionEntry,
    pub _pad4: [u8; 8],
}
impl<Str, ZendFunctionEntry> Copy for ZendClassEntryV2<Str, ZendFunctionEntry> {}
impl<Str, ZendFunctionEntry> Clone for ZendClassEntryV2<Str, ZendFunctionEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed23V12<SyscallSlong: Copy> {
    pub ru_majflt: core::ffi::c_long,
    pub __ru_majflt_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed23V12<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed23V12<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V11<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed24V11<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed24V11<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed25V9<Un1: Copy, Un2: Copy, ZendObject> {
    pub column: core::ffi::c_int,
    pub cls: Un1,
    pub func: Un2,
    pub into: *mut ZendObject,
}
impl<Un1: Copy, Un2: Copy, ZendObject> Copy for C2rustunnamed25V9<Un1, Un2, ZendObject> {}
impl<Un1: Copy, Un2: Copy, ZendObject> Clone for C2rustunnamed25V9<Un1, Un2, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed27V5<Hash, ZendClassEntry> {
    pub ctor_args: *mut Hash,
    pub ce: *mut ZendClassEntry,
}
impl<Hash: Copy, ZendClassEntry> Copy for C2rustunnamed27V5<Hash, ZendClassEntry> {}
impl<Hash: Copy, ZendClassEntry> Clone for C2rustunnamed27V5<Hash, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed33V5 {
    pub class: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
}
impl Copy for C2rustunnamed33V5 {}
impl Clone for C2rustunnamed33V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed35V5<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed35V5<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed35V5<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V21<ScdfCtx, ZendOp, ZendSsaOp, ZendSsaPhi, ZendBasicBlock> {
    pub visit_instr:
        OptRustFn3<*mut ScdfCtx, *mut ZendOp, *mut ZendSsaOp, ()>,
    pub visit_phi: OptRustFn2<*mut ScdfCtx, *mut ZendSsaPhi, ()>,
    pub mark_feasible_successors: OptRustFn5<*mut ScdfCtx, core::ffi::c_int, *mut ZendBasicBlock, *mut ZendOp, *mut ZendSsaOp, ()>,
}
impl<ScdfCtx, ZendOp, ZendSsaOp, ZendSsaPhi, ZendBasicBlock> Copy for C2rustunnamed15V21<ScdfCtx, ZendOp, ZendSsaOp, ZendSsaPhi, ZendBasicBlock> {}
impl<ScdfCtx, ZendOp, ZendSsaOp, ZendSsaPhi, ZendBasicBlock> Clone for C2rustunnamed15V21<ScdfCtx, ZendOp, ZendSsaOp, ZendSsaPhi, ZendBasicBlock> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V21<Asn1OctetString, Pkcs7Signed, Pkcs7Envelope, Pkcs7SignEnvelope, Pkcs7Digest, Pkcs7Encrypt, Asn1Type> {
    pub ptr: *mut core::ffi::c_char,
    pub data: *mut Asn1OctetString,
    pub sign: *mut Pkcs7Signed,
    pub enveloped: *mut Pkcs7Envelope,
    pub signed_and_enveloped: *mut Pkcs7SignEnvelope,
    pub digest: *mut Pkcs7Digest,
    pub encrypted: *mut Pkcs7Encrypt,
    pub other: *mut Asn1Type,
}
impl<Asn1OctetString, Pkcs7Signed, Pkcs7Envelope, Pkcs7SignEnvelope, Pkcs7Digest, Pkcs7Encrypt, Asn1Type> Copy for C2rustunnamed16V21<Asn1OctetString, Pkcs7Signed, Pkcs7Envelope, Pkcs7SignEnvelope, Pkcs7Digest, Pkcs7Encrypt, Asn1Type> {}
impl<Asn1OctetString, Pkcs7Signed, Pkcs7Envelope, Pkcs7SignEnvelope, Pkcs7Digest, Pkcs7Encrypt, Asn1Type> Clone for C2rustunnamed16V21<Asn1OctetString, Pkcs7Signed, Pkcs7Envelope, Pkcs7SignEnvelope, Pkcs7Digest, Pkcs7Encrypt, Asn1Type> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V22<Zv: Copy, ZnodeOp: Copy> {
    pub op: ZnodeOp,
    pub constant: Zv,
}
impl<Zv: Copy, ZnodeOp: Copy> Copy for C2rustunnamed15V22<Zv, ZnodeOp> {}
impl<Zv: Copy, ZnodeOp: Copy> Clone for C2rustunnamed15V22<Zv, ZnodeOp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V22<Un1: Copy, Un2: Copy, ZendObject> {
    pub column: core::ffi::c_int,
    pub cls: Un1,
    pub func: Un2,
    pub into: *mut ZendObject,
}
impl<Un1: Copy, Un2: Copy, ZendObject> Copy for C2rustunnamed16V22<Un1, Un2, ZendObject> {}
impl<Un1: Copy, Un2: Copy, ZendObject> Clone for C2rustunnamed16V22<Un1, Un2, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V21<DbMpoolfile> {
    pub tqe_next: *mut DbMpoolfile,
    pub tqe_prev: *mut *mut DbMpoolfile,
}
impl<DbMpoolfile> Copy for C2rustunnamed17V21<DbMpoolfile> {}
impl<DbMpoolfile> Clone for C2rustunnamed17V21<DbMpoolfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V21 {
    pub val: [core::ffi::c_char; 27],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed18V21 {}
impl Clone for C2rustunnamed18V21 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V21 {
    pub i: u64,
    pub f: core::ffi::c_double,
}
impl Copy for C2rustunnamed19V21 {}
impl Clone for C2rustunnamed19V21 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V23<Curlcode: Copy> {
    pub whatever: *mut core::ffi::c_void,
    pub result: Curlcode,
}
impl<Curlcode: Copy> Copy for C2rustunnamed15V23<Curlcode> {}
impl<Curlcode: Copy> Clone for C2rustunnamed15V23<Curlcode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V23<Un1: Copy, Un2: Copy> {
    pub dir: Un1,
    pub file: Un2,
}
impl<Un1: Copy, Un2: Copy> Copy for C2rustunnamed16V23<Un1, Un2> {}
impl<Un1: Copy, Un2: Copy> Clone for C2rustunnamed16V23<Un1, Un2> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V22<Str, Xmlchar> {
    pub local: *mut Xmlchar,
    pub local_lower: *mut Str,
    pub ns: *mut Xmlchar,
}
impl<Str, Xmlchar> Copy for C2rustunnamed17V22<Str, Xmlchar> {}
impl<Str, Xmlchar> Clone for C2rustunnamed17V22<Str, Xmlchar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V21<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed20V21<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed20V21<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V13<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed1V13<LxbCssValueNumber, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed1V13<LxbCssValueNumber, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V12<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V12<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V12<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed23V13<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed23V13<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed23V13<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V12<File, Gzfile> {
    pub normal: *mut File,
    pub gz: Gzfile,
}
impl<File, Gzfile: Copy> Copy for C2rustunnamed24V12<File, Gzfile> {}
impl<File, Gzfile: Copy> Clone for C2rustunnamed24V12<File, Gzfile> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V24<Un: Copy> {
    pub days: core::ffi::c_int,
    pub mwd: Un,
}
impl<Un: Copy> Copy for C2rustunnamed15V24<Un> {}
impl<Un: Copy> Clone for C2rustunnamed15V24<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V24<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed16V24<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed16V24<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V23<LxbChar: Copy> {
    pub long_str: *mut LxbChar,
    pub short_str: [LxbChar; 17],
}
impl<LxbChar: Copy> Copy for C2rustunnamed17V23<LxbChar> {}
impl<LxbChar: Copy> Clone for C2rustunnamed17V23<LxbChar> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V22<ZendFfiType> {
    pub type_0: *mut ZendFfiType,
}
impl<ZendFfiType> Copy for C2rustunnamed18V22<ZendFfiType> {}
impl<ZendFfiType> Clone for C2rustunnamed18V22<ZendFfiType> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V22<Str, Hash: Copy> {
    pub member: *mut Str,
    pub coordinates: *mut Hash,
}
impl<Str, Hash: Copy> Copy for C2rustunnamed19V22<Str, Hash> {}
impl<Str, Hash: Copy> Clone for C2rustunnamed19V22<Str, Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V14<MysqlndCharset> {
    pub find_charset_by_nr:
        OptRustFn1<core::ffi::c_uint, *const MysqlndCharset>,
    pub find_charset_by_name:
        OptRustFn1<*const core::ffi::c_char, *const MysqlndCharset>,
    pub escape_quotes: OptRustFn4<*const MysqlndCharset, *mut core::ffi::c_char, *const core::ffi::c_char, usize, u64>,
    pub escape_slashes: OptRustFn4<*const MysqlndCharset, *mut core::ffi::c_char, *const core::ffi::c_char, usize, u64>,
}
impl<MysqlndCharset> Copy for C2rustunnamed1V14<MysqlndCharset> {}
impl<MysqlndCharset> Clone for C2rustunnamed1V14<MysqlndCharset> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V13<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V13<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V13<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed25V10<SyscallSlong: Copy> {
    pub ru_isrss: core::ffi::c_long,
    pub __ru_isrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed25V10<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed25V10<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed27V6<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> {
    pub user: *mut PhpOutputHandlerUserFunc,
    pub internal: PhpOutputHandlerContextFunc,
}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Copy for C2rustunnamed27V6<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Clone for C2rustunnamed27V6<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V25<Dbc> {
    pub tqe_next: *mut Dbc,
    pub tqe_prev: *mut *mut Dbc,
}
impl<Dbc> Copy for C2rustunnamed15V25<Dbc> {}
impl<Dbc> Clone for C2rustunnamed15V25<Dbc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V25 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed16V25 {}
impl Clone for C2rustunnamed16V25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V24<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed17V24<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed17V24<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V23<Atomic: Copy> {
    pub lock: Atomic,
    pub dummy: [core::ffi::c_char; 16],
}
impl<Atomic: Copy> Copy for C2rustunnamed18V23<Atomic> {}
impl<Atomic: Copy> Clone for C2rustunnamed18V23<Atomic> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V23 {
    pub ttisgmtcnt: u64,
    pub ttisstdcnt: u64,
    pub leapcnt: u64,
    pub timecnt: u64,
    pub typecnt: u64,
    pub charcnt: u64,
}
impl Copy for C2rustunnamed19V23 {}
impl Clone for C2rustunnamed19V23 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed1V15 {
    pub name: *mut core::ffi::c_char,
    pub line: u64,
}
impl Copy for C2rustunnamed1V15 {}
impl Clone for C2rustunnamed1V15 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V14<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V14<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V14<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V11 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed25V11 {}
impl Clone for C2rustunnamed25V11 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed27V7<Sighandler: Copy, Siginfo> {
    pub sa_handler: Sighandler,
    pub sa_sigaction: OptRustFn3<core::ffi::c_int, *mut Siginfo, *mut core::ffi::c_void, ()>,
}
impl<Sighandler: Copy, Siginfo> Copy for C2rustunnamed27V7<Sighandler, Siginfo> {}
impl<Sighandler: Copy, Siginfo> Clone for C2rustunnamed27V7<Sighandler, Siginfo> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V26<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    pub cb: *const LxbCssSyntaxCbBase,
    pub list_rules: *const LxbCssSyntaxCbListRules,
    pub at_rule: *const LxbCssSyntaxCbAtRule,
    pub qualified_rule: *const LxbCssSyntaxCbQualifiedRule,
    pub components: *const LxbCssSyntaxCbComponents,
    pub declarations: *const LxbCssSyntaxCbDeclarations,
    pub func: *const LxbCssSyntaxCbFunction,
    pub block: *const LxbCssSyntaxCbBlock,
    pub pipe: *const LxbCssSyntaxCbPipe,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Copy for C2rustunnamed15V26<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {}
impl<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> Clone for C2rustunnamed15V26<LxbCssSyntaxCbBase, LxbCssSyntaxCbListRules, LxbCssSyntaxCbAtRule, LxbCssSyntaxCbQualifiedRule, LxbCssSyntaxCbComponents, LxbCssSyntaxCbDeclarations, LxbCssSyntaxCbFunction, LxbCssSyntaxCbBlock, LxbCssSyntaxCbPipe> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V26<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed16V26<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed16V26<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V25 {
    pub val: [core::ffi::c_char; 35],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed17V25 {}
impl Clone for C2rustunnamed17V25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V24<Zv> {
    pub ps_open: Zv,
    pub ps_close: Zv,
    pub ps_read: Zv,
    pub ps_write: Zv,
    pub ps_destroy: Zv,
    pub ps_gc: Zv,
    pub ps_create_sid: Zv,
    pub ps_validate_sid: Zv,
    pub ps_update_timestamp: Zv,
}
impl<Zv: Copy> Copy for C2rustunnamed18V24<Zv> {}
impl<Zv: Copy> Clone for C2rustunnamed18V24<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V24 {
    pub offset: i64,
    pub count: i64,
}
impl Copy for C2rustunnamed19V24 {}
impl Clone for C2rustunnamed19V24 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V27 {
    pub val: [core::ffi::c_char; 30],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed15V27 {}
impl Clone for C2rustunnamed15V27 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V27 {
    pub month: core::ffi::c_int,
    pub week: core::ffi::c_int,
    pub dow: core::ffi::c_int,
}
impl Copy for C2rustunnamed16V27 {}
impl Clone for C2rustunnamed16V27 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V26<Str, Hash> {
    pub tag_name: *mut Str,
    pub fields: Hash,
}
impl<Str, Hash: Copy> Copy for C2rustunnamed17V26<Str, Hash> {}
impl<Str, Hash: Copy> Clone for C2rustunnamed17V26<Str, Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V25 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed18V25 {}
impl Clone for C2rustunnamed18V25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V25 {
    pub entity: *const core::ffi::c_char,
    pub second_cp: core::ffi::c_uint,
    pub entity_len: core::ffi::c_ushort,
}
impl Copy for C2rustunnamed19V25 {}
impl Clone for C2rustunnamed19V25 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V15<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V15<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V15<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V15<MysqlndStats, MysqlndString> {
    pub values: *mut MysqlndStats,
    pub names: *const MysqlndString,
}
impl<MysqlndStats, MysqlndString> Copy for C2rustunnamed0V15<MysqlndStats, MysqlndString> {}
impl<MysqlndStats, MysqlndString> Clone for C2rustunnamed0V15<MysqlndStats, MysqlndString> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V11<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> {
    pub number: LxbCssValueNumber,
    pub angle: LxbCssValueAngle,
}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Copy for C2rustunnamed2V11<LxbCssValueNumber, LxbCssValueAngle> {}
impl<LxbCssValueNumber: Copy, LxbCssValueAngle: Copy> Clone for C2rustunnamed2V11<LxbCssValueNumber, LxbCssValueAngle> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_8 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed8V3<Sigval> {
    pub si_tid: core::ffi::c_int,
    pub si_overrun: core::ffi::c_int,
    pub si_sigval: Sigval,
}
impl<Sigval: Copy> Copy for C2rustunnamed8V3<Sigval> {}
impl<Sigval: Copy> Clone for C2rustunnamed8V3<Sigval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_9 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed9V3<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {
    pub undef: *mut LxbCssAtRuleUndef,
    pub custom: *mut LxbCssAtRuleCustom,
    pub font_face: *mut LxbCssAtRuleFontFace,
    pub media: *mut LxbCssAtRuleMedia,
    pub ns: *mut LxbCssAtRuleNamespace,
    pub user: *mut core::ffi::c_void,
}
impl<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> Copy for C2rustunnamed9V3<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {}
impl<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> Clone for C2rustunnamed9V3<LxbCssAtRuleUndef, LxbCssAtRuleCustom, LxbCssAtRuleFontFace, LxbCssAtRuleMedia, LxbCssAtRuleNamespace> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V22<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed20V22<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed20V22<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed26V7<SyscallSlong: Copy> {
    pub ru_idrss: core::ffi::c_long,
    pub __ru_idrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed26V7<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed26V7<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed31V5 {
    pub set: bool,
    pub value: i64,
}
impl Copy for C2rustunnamed31V5 {}
impl Clone for C2rustunnamed31V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed32V5 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed32V5 {}
impl Clone for C2rustunnamed32V5 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed34V6<SyscallSlong: Copy> {
    pub ru_nivcsw: core::ffi::c_long,
    pub __ru_nivcsw_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed34V6<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed34V6<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed35V6<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed35V6<Generator> {}
impl<Generator> Clone for C2rustunnamed35V6<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed36V5<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed36V5<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed36V5<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_37 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed37V3<SyscallSlong: Copy> {
    pub ru_msgrcv: core::ffi::c_long,
    pub __ru_msgrcv_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed37V3<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed37V3<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_38 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed38V2 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed38V2 {}
impl Clone for C2rustunnamed38V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_40 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed40<SyscallSlong: Copy> {
    pub ru_inblock: core::ffi::c_long,
    pub __ru_inblock_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed40<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed40<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V28 {
    pub chain: *mut core::ffi::c_void,
    pub pos_in_chain: usize,
}
impl Copy for C2rustunnamed15V28 {}
impl Clone for C2rustunnamed15V28 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V28<Dbc> {
    pub tqe_next: *mut Dbc,
    pub tqe_prev: *mut *mut Dbc,
}
impl<Dbc> Copy for C2rustunnamed16V28<Dbc> {}
impl<Dbc> Clone for C2rustunnamed16V28<Dbc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V27 {
    pub s: *const core::ffi::c_char,
    pub s_len: usize,
    pub offset: usize,
    pub rm_len: usize,
}
impl Copy for C2rustunnamed17V27 {}
impl Clone for C2rustunnamed17V27 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V26 {
    pub i: u32,
    pub f: core::ffi::c_float,
}
impl Copy for C2rustunnamed18V26 {}
impl Clone for C2rustunnamed18V26 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed19V26<SyscallSlong: Copy> {
    pub ru_msgsnd: core::ffi::c_long,
    pub __ru_msgsnd_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed19V26<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed19V26<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V16<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V16<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V16<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_0 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed0V16 {
    pub class: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
}
impl Copy for C2rustunnamed0V16 {}
impl Clone for C2rustunnamed0V16 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_2 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed2V12<Un: Copy> {
    pub pad: [core::ffi::c_char; 52],
    pub _ext: Un,
}
impl<Un: Copy> Copy for C2rustunnamed2V12<Un> {}
impl<Un: Copy> Clone for C2rustunnamed2V12<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_20 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed20V23<Zv, ZendObject> {
    pub next_slot: core::ffi::c_int,
    pub obj_ptr: [*mut ZendObject; 8],
    pub stack_trace: [Zv; 8],
}
impl<Zv: Copy, ZendObject> Copy for C2rustunnamed20V23<Zv, ZendObject> {}
impl<Zv: Copy, ZendObject> Clone for C2rustunnamed20V23<Zv, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_26 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed26V8 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed26V8 {}
impl Clone for C2rustunnamed26V8 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_31 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed31V6 {
    pub ttisgmtcnt: u64,
    pub ttisstdcnt: u64,
    pub leapcnt: u64,
    pub timecnt: u64,
    pub typecnt: u64,
    pub charcnt: u64,
}
impl Copy for C2rustunnamed31V6 {}
impl Clone for C2rustunnamed31V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_32 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed32V6 {
    pub ttisgmtcnt: u32,
    pub ttisstdcnt: u32,
    pub leapcnt: u32,
    pub timecnt: u32,
    pub typecnt: u32,
    pub charcnt: u32,
}
impl Copy for C2rustunnamed32V6 {}
impl Clone for C2rustunnamed32V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_34 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed34V7<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed34V7<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed34V7<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_35 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed35V7<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub bucket: Bucket,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
    pub str_0: *mut Str,
}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed35V7<Str, Zv, Hash, Bucket, ZendRefcounted> {}
impl<Str, Zv: Copy, Hash: Copy, Bucket: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed35V7<Str, Zv, Hash, Bucket, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_36 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed36V6<Zv: Copy, ZendRefcounted, Bucket> {
    pub zv: *mut Zv,
    pub ref_0: *mut ZendRefcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut core::ffi::c_void,
}
impl<Zv: Copy, ZendRefcounted, Bucket> Copy for C2rustunnamed36V6<Zv, ZendRefcounted, Bucket> {}
impl<Zv: Copy, ZendRefcounted, Bucket> Clone for C2rustunnamed36V6<Zv, ZendRefcounted, Bucket> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_37 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed37V4<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> {
    pub zv: Zv,
    pub ref_0: ZendRefcounted,
    pub ht: Hash,
}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Copy for C2rustunnamed37V4<Zv, Hash, ZendRefcounted> {}
impl<Zv: Copy, Hash: Copy, ZendRefcounted: Copy> Clone for C2rustunnamed37V4<Zv, Hash, ZendRefcounted> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_38 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed38V3<Un, U64> {
    pub flags: U64,
    pub address: U64,
    pub feat: Un,
}
impl<Un: Copy, U64: Copy> Copy for C2rustunnamed38V3<Un, U64> {}
impl<Un: Copy, U64: Copy> Clone for C2rustunnamed38V3<Un, U64> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_40 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed40V2<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> {
    pub pagefault: Un1,
    pub fork: Un2,
    pub remap: Un3,
    pub remove: Un4,
    pub reserved: Un5,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> Copy for C2rustunnamed40V2<Un1, Un2, Un3, Un4, Un5> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> Clone for C2rustunnamed40V2<Un1, Un2, Un3, Un4, Un5> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_41 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed41<SyscallSlong: Copy> {
    pub ru_nswap: core::ffi::c_long,
    pub __ru_nswap_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed41<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed41<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_42 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed42<SyscallSlong: Copy> {
    pub ru_majflt: core::ffi::c_long,
    pub __ru_majflt_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed42<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed42<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_43 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed43<SyscallSlong: Copy> {
    pub ru_minflt: core::ffi::c_long,
    pub __ru_minflt_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed43<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed43<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_44 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed44<SyscallSlong: Copy> {
    pub ru_isrss: core::ffi::c_long,
    pub __ru_isrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed44<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed44<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_45 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed45<SyscallSlong: Copy> {
    pub ru_idrss: core::ffi::c_long,
    pub __ru_idrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed45<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed45<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_46 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed46<SyscallSlong: Copy> {
    pub ru_ixrss: core::ffi::c_long,
    pub __ru_ixrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed46<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed46<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_47 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed47<SyscallSlong: Copy> {
    pub ru_maxrss: core::ffi::c_long,
    pub __ru_maxrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed47<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed47<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V29<Evkeyval> {
    pub tqe_next: *mut Evkeyval,
    pub tqe_prev: *mut *mut Evkeyval,
}
impl<Evkeyval> Copy for C2rustunnamed15V29<Evkeyval> {}
impl<Evkeyval> Clone for C2rustunnamed15V29<Evkeyval> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V29<Un: Copy, Hash: Copy, Xmlhashtable> {
    pub ht: *mut Xmlhashtable,
    pub array: *mut Hash,
    pub c2rust_unnamed: Un,
}
impl<Un: Copy, Hash: Copy, Xmlhashtable> Copy for C2rustunnamed16V29<Un, Hash, Xmlhashtable> {}
impl<Un: Copy, Hash: Copy, Xmlhashtable> Clone for C2rustunnamed16V29<Un, Hash, Xmlhashtable> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V28 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed17V28 {}
impl Clone for C2rustunnamed17V28 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V27 {
    pub month: core::ffi::c_int,
    pub week: core::ffi::c_int,
    pub dow: core::ffi::c_int,
}
impl Copy for C2rustunnamed18V27 {}
impl Clone for C2rustunnamed18V27 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V27<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed19V27<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed19V27<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V17<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V17<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V17<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V30 {
    pub i: u64,
    pub f: core::ffi::c_double,
}
impl Copy for C2rustunnamed15V30 {}
impl Clone for C2rustunnamed15V30 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V30 {
    pub val: [core::ffi::c_char; 29],
    pub align: core::ffi::c_double,
}
impl Copy for C2rustunnamed16V30 {}
impl Clone for C2rustunnamed16V30 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V29<Sockaddr: Copy, SockaddrIn: Copy, SockaddrIn6: Copy> {
    pub common: Sockaddr,
    pub in4: SockaddrIn,
    pub in6: SockaddrIn6,
}
impl<Sockaddr: Copy, SockaddrIn: Copy, SockaddrIn6: Copy> Copy for C2rustunnamed17V29<Sockaddr, SockaddrIn, SockaddrIn6> {}
impl<Sockaddr: Copy, SockaddrIn: Copy, SockaddrIn6: Copy> Clone for C2rustunnamed17V29<Sockaddr, SockaddrIn, SockaddrIn6> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V28<Hash> {
    pub initialized: core::ffi::c_int,
    pub ht: Hash,
}
impl<Hash: Copy> Copy for C2rustunnamed18V28<Hash> {}
impl<Hash: Copy> Clone for C2rustunnamed18V28<Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_19 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed19V28<ZendFunction, ZendClassEntry> {
    pub parent_fn: ZendFunction,
    pub child_fn: ZendFunction,
    pub child_scope: *mut ZendClassEntry,
    pub parent_scope: *mut ZendClassEntry,
}
impl<ZendFunction: Copy, ZendClassEntry> Copy for C2rustunnamed19V28<ZendFunction, ZendClassEntry> {}
impl<ZendFunction: Copy, ZendClassEntry> Clone for C2rustunnamed19V28<ZendFunction, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V18<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V18<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V18<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V31<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> {
    pub enumeration: Un1,
    pub array: Un2,
    pub pointer: Un3,
    pub record: Un4,
    pub func: Un5,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> Copy for C2rustunnamed15V31<Un1, Un2, Un3, Un4, Un5> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, Un5: Copy> Clone for C2rustunnamed15V31<Un1, Un2, Un3, Un4, Un5> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V31 {
    pub i: u32,
    pub f: core::ffi::c_float,
}
impl Copy for C2rustunnamed16V31 {}
impl Clone for C2rustunnamed16V31 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V30<Timeval, Sockaddr, Socklen> {
    pub name: *mut core::ffi::c_char,
    pub namelen: usize,
    pub timeout: *mut Timeval,
    pub addr: *mut Sockaddr,
    pub buf: *mut core::ffi::c_char,
    pub buflen: usize,
    pub addrlen: Socklen,
    pub backlog: core::ffi::c_int,
    pub flags: core::ffi::c_int,
}
impl<Timeval, Sockaddr, Socklen: Copy> Copy for C2rustunnamed17V30<Timeval, Sockaddr, Socklen> {}
impl<Timeval, Sockaddr, Socklen: Copy> Clone for C2rustunnamed17V30<Timeval, Sockaddr, Socklen> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V29 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamed18V29 {}
impl Clone for C2rustunnamed18V29 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V30<Str, Zv> {
    pub flags: i64,
    pub zstr: *mut Str,
    pub zchildren: Zv,
    pub zcache: Zv,
}
impl<Str, Zv: Copy> Copy for C2rustunnamed18V30<Str, Zv> {}
impl<Str, Zv: Copy> Clone for C2rustunnamed18V30<Str, Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V19<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V19<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V19<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_1 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed1V16 {
    pub local_path: *mut XdebugStr,
    pub line_ranges: *mut XdebugVector,
}
impl Copy for C2rustunnamed1V16 {}
impl Clone for C2rustunnamed1V16 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_4 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed4V7<InAddr> {
    pub addr: InAddr,
    pub mask: u32,
}
impl<InAddr: Copy> Copy for C2rustunnamed4V7<InAddr> {}
impl<InAddr: Copy> Clone for C2rustunnamed4V7<InAddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed21V18<SyscallSlong: Copy> {
    pub ru_inblock: core::ffi::c_long,
    pub __ru_inblock_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed21V18<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed21V18<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V32<Un: Copy, ZendFfiDouble: Copy> {
    pub u64_0: u64,
    pub i64_0: i64,
    pub d: ZendFfiDouble,
    pub ch: core::ffi::c_schar,
    pub c2rust_unnamed: Un,
}
impl<Un: Copy, ZendFfiDouble: Copy> Copy for C2rustunnamed15V32<Un, ZendFfiDouble> {}
impl<Un: Copy, ZendFfiDouble: Copy> Clone for C2rustunnamed15V32<Un, ZendFfiDouble> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V32<Hash, ZendFfiType, FfiAbi> {
    pub ret_type: *mut ZendFfiType,
    pub args: *mut Hash,
    pub abi: FfiAbi,
}
impl<Hash: Copy, ZendFfiType, FfiAbi: Copy> Copy for C2rustunnamed16V32<Hash, ZendFfiType, FfiAbi> {}
impl<Hash: Copy, ZendFfiType, FfiAbi: Copy> Clone for C2rustunnamed16V32<Hash, ZendFfiType, FfiAbi> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V31 {
    pub __u6_addr8: [u8; 16],
    pub __u6_addr16: [u16; 8],
    pub __u6_addr32: [u32; 4],
}
impl Copy for C2rustunnamed17V31 {}
impl Clone for C2rustunnamed17V31 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V31<InAddr> {
    pub addr: InAddr,
    pub mask: u32,
}
impl<InAddr: Copy> Copy for C2rustunnamed18V31<InAddr> {}
impl<InAddr: Copy> Clone for C2rustunnamed18V31<InAddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V33<Un: Copy> {
    pub _mask: u64,
    pub _s: Un,
}
impl<Un: Copy> Copy for C2rustunnamed15V33<Un> {}
impl<Un: Copy> Clone for C2rustunnamed15V33<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V33 {
    pub str_0: *const core::ffi::c_char,
    pub len: usize,
}
impl Copy for C2rustunnamed16V33 {}
impl Clone for C2rustunnamed16V33 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V32 {
    pub begin: core::ffi::c_int,
    pub end: core::ffi::c_int,
}
impl Copy for C2rustunnamed17V32 {}
impl Clone for C2rustunnamed17V32 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V32<Un: Copy, EntityMulticodepointRow> {
    pub ent: Un,
    pub multicodepoint_table: *const EntityMulticodepointRow,
}
impl<Un: Copy, EntityMulticodepointRow> Copy for C2rustunnamed18V32<Un, EntityMulticodepointRow> {}
impl<Un: Copy, EntityMulticodepointRow> Clone for C2rustunnamed18V32<Un, EntityMulticodepointRow> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V20<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V20<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V20<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V34<Un1: Copy, Un2: Copy> {
    pub dir: Un1,
    pub file: Un2,
}
impl<Un1: Copy, Un2: Copy> Copy for C2rustunnamed15V34<Un1, Un2> {}
impl<Un1: Copy, Un2: Copy> Clone for C2rustunnamed15V34<Un1, Un2> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V35<PharZipExtraFieldHeader: Copy, PharZipUnix3: Copy, PharZipUnixTime: Copy> {
    pub header: PharZipExtraFieldHeader,
    pub unix3: PharZipUnix3,
    pub time: PharZipUnixTime,
}
impl<PharZipExtraFieldHeader: Copy, PharZipUnix3: Copy, PharZipUnixTime: Copy> Copy for C2rustunnamed15V35<PharZipExtraFieldHeader, PharZipUnix3, PharZipUnixTime> {}
impl<PharZipExtraFieldHeader: Copy, PharZipUnix3: Copy, PharZipUnixTime: Copy> Clone for C2rustunnamed15V35<PharZipExtraFieldHeader, PharZipUnix3, PharZipUnixTime> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V34 {
    pub _count: u32,
    pub _flags: u32,
}
impl Copy for C2rustunnamed16V34 {}
impl Clone for C2rustunnamed16V34 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V33 {
    pub i: u64,
    pub f: core::ffi::c_double,
}
impl Copy for C2rustunnamed17V33 {}
impl Clone for C2rustunnamed17V33 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V33<SyscallSlong: Copy> {
    pub ru_msgrcv: core::ffi::c_long,
    pub __ru_msgrcv_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed18V33<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed18V33<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed18V34<LexborStr: Copy> {
    pub ipv6: [u16; 8],
    pub ipv4: u32,
    pub opaque: LexborStr,
    pub domain: LexborStr,
}
impl<LexborStr: Copy> Copy for C2rustunnamed18V34<LexborStr> {}
impl<LexborStr: Copy> Clone for C2rustunnamed18V34<LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V21<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V21<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V21<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V35 {
    pub _mp_lc: *mut core::ffi::c_void,
}
impl Copy for C2rustunnamed16V35 {}
impl Clone for C2rustunnamed16V35 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V34 {
    pub f: core::ffi::c_float,
    pub i: u32,
}
impl Copy for C2rustunnamed17V34 {}
impl Clone for C2rustunnamed17V34 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V36<Str, Zv, SxeIter> {
    pub name: *mut Str,
    pub nsprefix: *mut Str,
    pub isprefix: core::ffi::c_int,
    pub type_0: SxeIter,
    pub data: Zv,
}
impl<Str, Zv: Copy, SxeIter: Copy> Copy for C2rustunnamed15V36<Str, Zv, SxeIter> {}
impl<Str, Zv: Copy, SxeIter: Copy> Clone for C2rustunnamed15V36<Str, Zv, SxeIter> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V36<Str, PhpStream, Sockaddr, Socklen> {
    pub client: *mut PhpStream,
    pub addr: *mut Sockaddr,
    pub addrlen: Socklen,
    pub textaddr: *mut Str,
    pub error_text: *mut Str,
    pub returncode: core::ffi::c_int,
    pub error_code: core::ffi::c_int,
}
impl<Str, PhpStream, Sockaddr, Socklen: Copy> Copy for C2rustunnamed16V36<Str, PhpStream, Sockaddr, Socklen> {}
impl<Str, PhpStream, Sockaddr, Socklen: Copy> Clone for C2rustunnamed16V36<Str, PhpStream, Sockaddr, Socklen> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V35<MysqlndDebug> {
    pub trace_instance_init:
        OptRustFn1<*mut *const core::ffi::c_char, *mut MysqlndDebug>,
}
impl<MysqlndDebug> Copy for C2rustunnamed17V35<MysqlndDebug> {}
impl<MysqlndDebug> Clone for C2rustunnamed17V35<MysqlndDebug> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V35<Str> {
    pub lineno: core::ffi::c_int,
    pub filename: *mut Str,
    pub function: *mut Str,
}
impl<Str> Copy for C2rustunnamed18V35<Str> {}
impl<Str> Clone for C2rustunnamed18V35<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V37<Sockaddr: Copy, Ifmap: Copy, Caddr: Copy> {
    pub ifru_addr: Sockaddr,
    pub ifru_dstaddr: Sockaddr,
    pub ifru_broadaddr: Sockaddr,
    pub ifru_netmask: Sockaddr,
    pub ifru_hwaddr: Sockaddr,
    pub ifru_flags: core::ffi::c_short,
    pub ifru_ivalue: core::ffi::c_int,
    pub ifru_mtu: core::ffi::c_int,
    pub ifru_map: Ifmap,
    pub ifru_slave: [core::ffi::c_char; 16],
    pub ifru_newname: [core::ffi::c_char; 16],
    pub ifru_data: Caddr,
}
impl<Sockaddr: Copy, Ifmap: Copy, Caddr: Copy> Copy for C2rustunnamed15V37<Sockaddr, Ifmap, Caddr> {}
impl<Sockaddr: Copy, Ifmap: Copy, Caddr: Copy> Clone for C2rustunnamed15V37<Sockaddr, Ifmap, Caddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V37 {
    pub var_hash: *mut core::ffi::c_void,
    pub level: core::ffi::c_uint,
}
impl Copy for C2rustunnamed16V37 {}
impl Clone for C2rustunnamed16V37 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V36<Str, PhpStream, ZendFunction, PhpStreamDirent> {
    pub dirp: *mut PhpStream,
    pub sub_path: *mut Str,
    pub index: core::ffi::c_int,
    pub func_rewind: *mut ZendFunction,
    pub func_next: *mut ZendFunction,
    pub func_valid: *mut ZendFunction,
    pub entry: PhpStreamDirent,
}
impl<Str, PhpStream, ZendFunction, PhpStreamDirent: Copy> Copy for C2rustunnamed17V36<Str, PhpStream, ZendFunction, PhpStreamDirent> {}
impl<Str, PhpStream, ZendFunction, PhpStreamDirent: Copy> Clone for C2rustunnamed17V36<Str, PhpStream, ZendFunction, PhpStreamDirent> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamedV12<EnumFuncStatus> {
    pub plugin_shutdown: OptRustFn1<*mut core::ffi::c_void, EnumFuncStatus>,
}
impl<EnumFuncStatus> Copy for C2rustunnamedV12<EnumFuncStatus> {}
impl<EnumFuncStatus> Clone for C2rustunnamedV12<EnumFuncStatus> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V22<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V22<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V22<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_18 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed18V36<ZendPropertyInfo, PropVariance> {
    pub parent_prop: *const ZendPropertyInfo,
    pub child_prop: *const ZendPropertyInfo,
    pub variance: PropVariance,
}
impl<ZendPropertyInfo, PropVariance: Copy> Copy for C2rustunnamed18V36<ZendPropertyInfo, PropVariance> {}
impl<ZendPropertyInfo, PropVariance: Copy> Clone for C2rustunnamed18V36<ZendPropertyInfo, PropVariance> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_21 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed21V19 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed21V19 {}
impl Clone for C2rustunnamed21V19 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_23 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed23V14 {
    pub response_code: i64,
    pub header_len: usize,
}
impl Copy for C2rustunnamed23V14 {}
impl Clone for C2rustunnamed23V14 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_24 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed24V13 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed24V13 {}
impl Clone for C2rustunnamed24V13 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_25 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed25V12<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    pub base: XdebugBaseSettings,
    pub coverage: XdebugCoverageSettings,
    pub debugger: XdebugDebuggerSettings,
    pub develop: XdebugDevelopSettings,
    pub gc_stats: XdebugGcStatsSettings,
    pub library: XdebugLibrarySettings,
    pub profiler: XdebugProfilerSettings,
    pub tracing: XdebugTracingSettings,
}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Copy for C2rustunnamed25V12<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {}
impl<XdebugBaseSettings: Copy, XdebugCoverageSettings: Copy, XdebugDebuggerSettings: Copy, XdebugDevelopSettings: Copy, XdebugGcStatsSettings: Copy, XdebugLibrarySettings: Copy, XdebugProfilerSettings: Copy, XdebugTracingSettings: Copy> Clone for C2rustunnamed25V12<XdebugBaseSettings, XdebugCoverageSettings, XdebugDebuggerSettings, XdebugDevelopSettings, XdebugGcStatsSettings, XdebugLibrarySettings, XdebugProfilerSettings, XdebugTracingSettings> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_27 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed27V8<SyscallSlong: Copy> {
    pub ru_ixrss: core::ffi::c_long,
    pub __ru_ixrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed27V8<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed27V8<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_28 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed28V4 {
    pub active: bool,
    pub type_0: core::ffi::c_int,
    pub fd: core::ffi::c_int,
    pub msg: *mut core::ffi::c_char,
    pub msglen: core::ffi::c_int,
}
impl Copy for C2rustunnamed28V4 {}
impl Clone for C2rustunnamed28V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_29 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed29V4 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed29V4 {}
impl Clone for C2rustunnamed29V4 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed30V5<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> {
    pub user: *mut PhpOutputHandlerUserFunc,
    pub internal: PhpOutputHandlerContextFunc,
}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Copy for C2rustunnamed30V5<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {}
impl<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc: Copy> Clone for C2rustunnamed30V5<PhpOutputHandlerUserFunc, PhpOutputHandlerContextFunc> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_33 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed33V6 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed33V6 {}
impl Clone for C2rustunnamed33V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_39 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed39V2 {
    pub fd: core::ffi::c_int,
}
impl Copy for C2rustunnamed39V2 {}
impl Clone for C2rustunnamed39V2 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_41 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed41V2<U64> {
    pub reserved1: U64,
    pub reserved2: U64,
    pub reserved3: U64,
}
impl<U64: Copy> Copy for C2rustunnamed41V2<U64> {}
impl<U64: Copy> Clone for C2rustunnamed41V2<U64> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_42 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed42V2<U64> {
    pub start: U64,
    pub end: U64,
}
impl<U64: Copy> Copy for C2rustunnamed42V2<U64> {}
impl<U64: Copy> Clone for C2rustunnamed42V2<U64> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_43 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed43V2<U64> {
    pub from: U64,
    pub to: U64,
    pub len: U64,
}
impl<U64: Copy> Copy for C2rustunnamed43V2<U64> {}
impl<U64: Copy> Clone for C2rustunnamed43V2<U64> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_44 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed44V2<U32> {
    pub ufd: U32,
}
impl<U32: Copy> Copy for C2rustunnamed44V2<U32> {}
impl<U32: Copy> Clone for C2rustunnamed44V2<U32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V38<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendFcallInfoCache: Copy> {
    pub limit: Un1,
    pub caching: Un2,
    pub append: Un3,
    pub regex: Un4,
    pub callback_filter: ZendFcallInfoCache,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendFcallInfoCache: Copy> Copy for C2rustunnamed15V38<Un1, Un2, Un3, Un4, ZendFcallInfoCache> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendFcallInfoCache: Copy> Clone for C2rustunnamed15V38<Un1, Un2, Un3, Un4, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V38 {
    pub f: core::ffi::c_double,
    pub i: u64,
}
impl Copy for C2rustunnamed16V38 {}
impl Clone for C2rustunnamed16V38 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V37 {
    pub enabled: bool,
    pub offset: i64,
    pub count: i64,
}
impl Copy for C2rustunnamed17V37 {}
impl Clone for C2rustunnamed17V37 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamedV13 {
    pub local_path: *mut XdebugStr,
    pub line_ranges: *mut XdebugVector,
}
impl Copy for C2rustunnamedV13 {}
impl Clone for C2rustunnamedV13 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V23<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V23<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V23<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_28 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed28V5<SyscallSlong: Copy> {
    pub ru_maxrss: core::ffi::c_long,
    pub __ru_maxrss_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed28V5<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed28V5<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_29 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed29V5<Un: Copy> {
    pub days: core::ffi::c_int,
    pub mwd: Un,
}
impl<Un: Copy> Copy for C2rustunnamed29V5<Un> {}
impl<Un: Copy> Clone for C2rustunnamed29V5<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_30 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed30V6 {
    pub month: core::ffi::c_int,
    pub week: core::ffi::c_int,
    pub dow: core::ffi::c_int,
}
impl Copy for C2rustunnamed30V6 {}
impl Clone for C2rustunnamed30V6 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_39 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed39V3<U32: Copy> {
    pub ptid: U32,
}
impl<U32: Copy> Copy for C2rustunnamed39V3<U32> {}
impl<U32: Copy> Clone for C2rustunnamed39V3<U32> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V39<SyscallSlong: Copy> {
    pub ru_nivcsw: core::ffi::c_long,
    pub __ru_nivcsw_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed15V39<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed15V39<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V39<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {
    pub ptr: *mut core::ffi::c_char,
    pub otherName: *mut Othername,
    pub rfc822Name: *mut Asn1Ia5string,
    pub dNSName: *mut Asn1Ia5string,
    pub x400Address: *mut Asn1String,
    pub directoryName: *mut X509Name,
    pub ediPartyName: *mut Edipartyname,
    pub uniformResourceIdentifier: *mut Asn1Ia5string,
    pub iPAddress: *mut Asn1OctetString,
    pub registeredID: *mut Asn1Object,
    pub ip: *mut Asn1OctetString,
    pub dirn: *mut X509Name,
    pub ia5: *mut Asn1Ia5string,
    pub rid: *mut Asn1Object,
    pub other: *mut Asn1Type,
}
impl<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> Copy for C2rustunnamed16V39<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {}
impl<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> Clone for C2rustunnamed16V39<Othername, Asn1Ia5string, Asn1String, X509Name, Edipartyname, Asn1OctetString, Asn1Object, Asn1Type> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V38 {
    pub pos: core::ffi::c_uint,
}
impl Copy for C2rustunnamed17V38 {}
impl Clone for C2rustunnamed17V38 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V40 {
    pub size: core::ffi::c_uint,
    pub last_branch_nr: *mut core::ffi::c_int,
}
impl Copy for C2rustunnamed15V40 {}
impl Clone for C2rustunnamed15V40 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V40<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {
    pub stream: *mut PhpStream,
    pub context: *mut PhpStreamContext,
    pub zcontext: *mut Zv,
    pub open_mode: *mut Str,
    pub current_zval: Zv,
    pub current_line: *mut Str,
    pub max_line_len: usize,
    pub current_line_num: i64,
    pub zresource: Zv,
    pub func_getCurr: *mut ZendFunction,
    pub delimiter: core::ffi::c_char,
    pub enclosure: core::ffi::c_char,
    pub escape: core::ffi::c_int,
    pub is_escape_default: bool,
}
impl<Str, Zv: Copy, PhpStream, PhpStreamContext, ZendFunction> Copy for C2rustunnamed16V40<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {}
impl<Str, Zv: Copy, PhpStream, PhpStreamContext, ZendFunction> Clone for C2rustunnamed16V40<Str, Zv, PhpStream, PhpStreamContext, ZendFunction> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V39<Zv> {
    pub ps_open: Zv,
    pub ps_close: Zv,
    pub ps_read: Zv,
    pub ps_write: Zv,
    pub ps_destroy: Zv,
    pub ps_gc: Zv,
    pub ps_create_sid: Zv,
    pub ps_validate_sid: Zv,
    pub ps_update_timestamp: Zv,
}
impl<Zv: Copy> Copy for C2rustunnamed17V39<Zv> {}
impl<Zv: Copy> Clone for C2rustunnamed17V39<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V41<Un: Copy, Hash: Copy> {
    pub tracked_allocs: *mut Hash,
    pub debug: Un,
}
impl<Un: Copy, Hash: Copy> Copy for C2rustunnamed15V41<Un, Hash> {}
impl<Un: Copy, Hash: Copy> Clone for C2rustunnamed15V41<Un, Hash> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V41 {
    pub align: core::ffi::c_double,
    pub buf: [core::ffi::c_uchar; 256],
}
impl Copy for C2rustunnamed16V41 {}
impl Clone for C2rustunnamed16V41 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V40<Un: Copy> {
    pub days: core::ffi::c_int,
    pub mwd: Un,
}
impl<Un: Copy> Copy for C2rustunnamed17V40<Un> {}
impl<Un: Copy> Clone for C2rustunnamed17V40<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V42<ZendSsaPhi> {
    pub use_0: core::ffi::c_int,
    pub phi: *mut ZendSsaPhi,
}
impl<ZendSsaPhi> Copy for C2rustunnamed15V42<ZendSsaPhi> {}
impl<ZendSsaPhi> Clone for C2rustunnamed15V42<ZendSsaPhi> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V42<Redisctxmode: Copy> {
    pub ptr: *mut core::ffi::c_void,
    pub mode: Redisctxmode,
}
impl<Redisctxmode: Copy> Copy for C2rustunnamed16V42<Redisctxmode> {}
impl<Redisctxmode: Copy> Clone for C2rustunnamed16V42<Redisctxmode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V41<Hash: Copy, Sdltypeptr: Copy> {
    pub element: Sdltypeptr,
    pub group: Sdltypeptr,
    pub content: *mut Hash,
    pub group_ref: *mut core::ffi::c_char,
}
impl<Hash: Copy, Sdltypeptr: Copy> Copy for C2rustunnamed17V41<Hash, Sdltypeptr> {}
impl<Hash: Copy, Sdltypeptr: Copy> Clone for C2rustunnamed17V41<Hash, Sdltypeptr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V43<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendClassEntry> {
    pub dependency_ce: *mut ZendClassEntry,
    pub c2rust_unnamed: Un1,
    pub c2rust_unnamed_0: Un2,
    pub c2rust_unnamed_1: Un3,
    pub c2rust_unnamed_2: Un4,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendClassEntry> Copy for C2rustunnamed15V43<Un1, Un2, Un3, Un4, ZendClassEntry> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy, Un4: Copy, ZendClassEntry> Clone for C2rustunnamed15V43<Un1, Un2, Un3, Un4, ZendClassEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V43<TimelibSll> {
    pub type_0: core::ffi::c_uint,
    pub amount: TimelibSll,
}
impl<TimelibSll: Copy> Copy for C2rustunnamed16V43<TimelibSll> {}
impl<TimelibSll: Copy> Clone for C2rustunnamed16V43<TimelibSll> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V42<Caddr: Copy, Ifreq> {
    pub ifcu_buf: Caddr,
    pub ifcu_req: *mut Ifreq,
}
impl<Caddr: Copy, Ifreq> Copy for C2rustunnamed17V42<Caddr, Ifreq> {}
impl<Caddr: Copy, Ifreq> Clone for C2rustunnamed17V42<Caddr, Ifreq> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed15V44<Un: Copy, ZendObject> {
    pub initializer: Un,
    pub instance: *mut ZendObject,
}
impl<Un: Copy, ZendObject> Copy for C2rustunnamed15V44<Un, ZendObject> {}
impl<Un: Copy, ZendObject> Clone for C2rustunnamed15V44<Un, ZendObject> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V44 {
    pub ifrn_name: [core::ffi::c_char; 16],
}
impl Copy for C2rustunnamed16V44 {}
impl Clone for C2rustunnamed16V44 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V43<Zv, ZendObjectIterator> {
    pub zarrayit: Zv,
    pub iterator: *mut ZendObjectIterator,
}
impl<Zv: Copy, ZendObjectIterator> Copy for C2rustunnamed17V43<Zv, ZendObjectIterator> {}
impl<Zv: Copy, ZendObjectIterator> Clone for C2rustunnamed17V43<Zv, ZendObjectIterator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_15 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed15V45<ZendOptimizerPass> {
    pub pass: [ZendOptimizerPass; 32],
    pub last: core::ffi::c_int,
}
impl<ZendOptimizerPass: Copy> Copy for C2rustunnamed15V45<ZendOptimizerPass> {}
impl<ZendOptimizerPass: Copy> Clone for C2rustunnamed15V45<ZendOptimizerPass> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V45<Str, PcreCacheEntry, RegexMode> {
    pub flags: i64,
    pub preg_flags: i64,
    pub pce: *mut PcreCacheEntry,
    pub regex: *mut Str,
    pub mode: RegexMode,
}
impl<Str, PcreCacheEntry, RegexMode: Copy> Copy for C2rustunnamed16V45<Str, PcreCacheEntry, RegexMode> {}
impl<Str, PcreCacheEntry, RegexMode: Copy> Clone for C2rustunnamed16V45<Str, PcreCacheEntry, RegexMode> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V44<SockaddrIn6> {
    pub nscount: u16,
    pub nsmap: [u16; 3],
    pub nssocks: [core::ffi::c_int; 3],
    pub nscount6: u16,
    pub nsinit: u16,
    pub nsaddrs: [*mut SockaddrIn6; 3],
    pub __glibc_reserved: [core::ffi::c_uint; 2],
}
impl<SockaddrIn6> Copy for C2rustunnamed17V44<SockaddrIn6> {}
impl<SockaddrIn6> Clone for C2rustunnamed17V44<SockaddrIn6> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V46<Un: Copy> {
    pub pad: [core::ffi::c_char; 52],
    pub _ext: Un,
}
impl<Un: Copy> Copy for C2rustunnamed16V46<Un> {}
impl<Un: Copy> Clone for C2rustunnamed16V46<Un> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V45<SyscallSlong: Copy> {
    pub ru_nsignals: core::ffi::c_long,
    pub __ru_nsignals_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed17V45<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed17V45<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V47<PhpStreamFilterOps, PhpStreamFilterFactory> {
    pub ops: *const PhpStreamFilterOps,
    pub factory: *const PhpStreamFilterFactory,
}
impl<PhpStreamFilterOps, PhpStreamFilterFactory> Copy for C2rustunnamed16V47<PhpStreamFilterOps, PhpStreamFilterFactory> {}
impl<PhpStreamFilterOps, PhpStreamFilterFactory> Clone for C2rustunnamed16V47<PhpStreamFilterOps, PhpStreamFilterFactory> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V46<Sockaddr> {
    pub ifu_broadaddr: *mut Sockaddr,
    pub ifu_dstaddr: *mut Sockaddr,
}
impl<Sockaddr> Copy for C2rustunnamed17V46<Sockaddr> {}
impl<Sockaddr> Clone for C2rustunnamed17V46<Sockaddr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V48<EntityCharset> {
    pub codeset: *const core::ffi::c_char,
    pub codeset_len: u32,
    pub charset: EntityCharset,
}
impl<EntityCharset: Copy> Copy for C2rustunnamed16V48<EntityCharset> {}
impl<EntityCharset: Copy> Clone for C2rustunnamed16V48<EntityCharset> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V47<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    pub base: XdebugBaseGlobals,
    pub coverage: XdebugCoverageGlobals,
    pub debugger: XdebugDebuggerGlobals,
    pub develop: XdebugDevelopGlobals,
    pub gc_stats: XdebugGcStatsGlobals,
    pub library: XdebugLibraryGlobals,
    pub profiler: XdebugProfilerGlobals,
    pub tracing: XdebugTracingGlobals,
}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Copy for C2rustunnamed17V47<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {}
impl<XdebugBaseGlobals: Copy, XdebugCoverageGlobals: Copy, XdebugDebuggerGlobals: Copy, XdebugDevelopGlobals: Copy, XdebugGcStatsGlobals: Copy, XdebugLibraryGlobals: Copy, XdebugProfilerGlobals: Copy, XdebugTracingGlobals: Copy> Clone for C2rustunnamed17V47<XdebugBaseGlobals, XdebugCoverageGlobals, XdebugDebuggerGlobals, XdebugDevelopGlobals, XdebugGcStatsGlobals, XdebugLibraryGlobals, XdebugProfilerGlobals, XdebugTracingGlobals> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V49<SyscallSlong: Copy> {
    pub ru_nvcsw: core::ffi::c_long,
    pub __ru_nvcsw_word: SyscallSlong,
}
impl<SyscallSlong: Copy> Copy for C2rustunnamed16V49<SyscallSlong> {}
impl<SyscallSlong: Copy> Clone for C2rustunnamed16V49<SyscallSlong> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V48 {
    pub local_path: *mut XdebugStr,
    pub line_ranges: *mut XdebugVector,
}
impl Copy for C2rustunnamed17V48 {}
impl Clone for C2rustunnamed17V48 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V50<Str> {
    pub str_0: *mut Str,
    pub lval: i64,
}
impl<Str> Copy for C2rustunnamed16V50<Str> {}
impl<Str> Clone for C2rustunnamed16V50<Str> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V49 {
    pub _malloc: OptRustFn1<usize, *mut core::ffi::c_void>,
    pub _free: OptRustFn1<*mut core::ffi::c_void, ()>,
    pub _realloc: OptRustFn2<*mut core::ffi::c_void, usize, *mut core::ffi::c_void>,
    pub _gc: OptRustFn0<usize>,
    pub _shutdown: OptRustFn2<bool, bool, ()>,
}
impl Copy for C2rustunnamed17V49 {}
impl Clone for C2rustunnamed17V49 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V24<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> {
    pub utf_8: LxbEncodingCtxUtf8,
    pub gb18030: LxbEncodingCtxGb18030,
    pub lead: core::ffi::c_uint,
    pub euc_jp: LxbEncodingCtxEucJp,
    pub iso_2022_jp: LxbEncodingCtx2022Jp,
}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Copy for C2rustunnamed3V24<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {}
impl<LxbEncodingCtxUtf8: Copy, LxbEncodingCtxGb18030: Copy, LxbEncodingCtxEucJp: Copy, LxbEncodingCtx2022Jp: Copy> Clone for C2rustunnamed3V24<LxbEncodingCtxUtf8, LxbEncodingCtxGb18030, LxbEncodingCtxEucJp, LxbEncodingCtx2022Jp> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V51 {
    pub poison_alloc: bool,
    pub poison_alloc_value: u8,
    pub poison_free: bool,
    pub poison_free_value: u8,
    pub padding: u8,
    pub check_freelists_on_shutdown: bool,
}
impl Copy for C2rustunnamed16V51 {}
impl Clone for C2rustunnamed16V51 {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed17V50<Hash: Copy, Generator> {
    pub ht: *mut Hash,
    pub single: *mut Generator,
}
impl<Hash: Copy, Generator> Copy for C2rustunnamed17V50<Hash, Generator> {}
impl<Hash: Copy, Generator> Clone for C2rustunnamed17V50<Hash, Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V25<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> {
    pub number: LxbCssValueNumber,
    pub length: LxbCssValueLength,
    pub percentage: LxbCssValuePercentage,
}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Copy for C2rustunnamed3V25<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {}
impl<LxbCssValueNumber: Copy, LxbCssValueLength: Copy, LxbCssValuePercentage: Copy> Clone for C2rustunnamed3V25<LxbCssValueNumber, LxbCssValueLength, LxbCssValuePercentage> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed16V52<Generator> {
    pub leaf: *mut Generator,
    pub root: *mut Generator,
}
impl<Generator> Copy for C2rustunnamed16V52<Generator> {}
impl<Generator> Clone for C2rustunnamed16V52<Generator> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_17 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed17V51<Str, ZendClassConstant> {
    pub const_name: *const Str,
    pub parent_const: *const ZendClassConstant,
    pub child_const: *const ZendClassConstant,
}
impl<Str, ZendClassConstant> Copy for C2rustunnamed17V51<Str, ZendClassConstant> {}
impl<Str, ZendClassConstant> Clone for C2rustunnamed17V51<Str, ZendClassConstant> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub union C2rustunnamed3V26<LexborStr: Copy> {
    pub ipv6: [u16; 8],
    pub ipv4: u32,
    pub opaque: LexborStr,
    pub domain: LexborStr,
}
impl<LexborStr: Copy> Copy for C2rustunnamed3V26<LexborStr> {}
impl<LexborStr: Copy> Clone for C2rustunnamed3V26<LexborStr> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V53<ZendPropertyInfo, ZendFunction> {
    pub hooked_prop: *const ZendPropertyInfo,
    pub hook_func: *const ZendFunction,
}
impl<ZendPropertyInfo, ZendFunction> Copy for C2rustunnamed16V53<ZendPropertyInfo, ZendFunction> {}
impl<ZendPropertyInfo, ZendFunction> Clone for C2rustunnamed16V53<ZendPropertyInfo, ZendFunction> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_3 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed3V27<SockaddrIn6> {
    pub nscount: u16,
    pub nsmap: [u16; 3],
    pub nssocks: [core::ffi::c_int; 3],
    pub nscount6: u16,
    pub nsinit: u16,
    pub nsaddrs: [*mut SockaddrIn6; 3],
    pub __glibc_reserved: [core::ffi::c_uint; 2],
}
impl<SockaddrIn6> Copy for C2rustunnamed3V27<SockaddrIn6> {}
impl<SockaddrIn6> Clone for C2rustunnamed3V27<SockaddrIn6> {
    fn clone(&self) -> Self {
        *self
    }
}

/// C2RustUnnamed_16 (shared layout, round 83).
#[repr(C)]
pub struct C2rustunnamed16V54<Zv, ZendFcallInfoCache> {
    pub fcc: ZendFcallInfoCache,
    pub zv: Zv,
}
impl<Zv: Copy, ZendFcallInfoCache: Copy> Copy for C2rustunnamed16V54<Zv, ZendFcallInfoCache> {}
impl<Zv: Copy, ZendFcallInfoCache: Copy> Clone for C2rustunnamed16V54<Zv, ZendFcallInfoCache> {
    fn clone(&self) -> Self {
        *self
    }
}

/// max_align_t (shared layout, round 83).
#[repr(C)]
pub struct MaxAlign<U128> {
    pub __clang_max_align_nonce1: core::ffi::c_longlong,
    pub __clang_max_align_nonce2: U128, 
}
impl<U128: Copy> Copy for MaxAlign<U128> {}
impl<U128: Copy> Clone for MaxAlign<U128> {
    fn clone(&self) -> Self {
        *self
    }
}



/// st_mysqli_warning (shared layout, round 83).
#[repr(C)]
pub struct StMysqliWarningV2<Zv> {
    pub reason: Zv,
    pub sqlstate: Zv,
    pub errorno: core::ffi::c_int,
    pub next: *mut Self,
}
impl<Zv: Copy> Copy for StMysqliWarningV2<Zv> {}
impl<Zv: Copy> Clone for StMysqliWarningV2<Zv> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _realpath_cache_bucket (shared layout, round 83).
#[repr(C)]
pub struct RealpathCacheBucketV2<Time> {
    pub key: u64,
    pub path: *mut core::ffi::c_char,
    pub realpath: *mut core::ffi::c_char,
    pub next: *mut Self,
    pub expires: Time,
    pub path_len: u16,
    pub realpath_len: u16,
    pub is_dir: [u8; 1],
    pub c2rust_padding: [u8; 3],
}
impl<Time: Copy> Copy for RealpathCacheBucketV2<Time> {}
impl<Time: Copy> Clone for RealpathCacheBucketV2<Time> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Time> RealpathCacheBucketV2<Time> {
    pub fn is_dir(&self) -> u8 {
        self.is_dir[0] & 1
    }
    pub const fn set_is_dir(&mut self, value: u8) {
        self.is_dir[0] = (self.is_dir[0] & !1) | (value & 1);
    }
}

/// _php_stream_xport_param (shared layout, round 83).
#[repr(C)]
pub struct PhpStreamXportParamV2<Un1, Un2, Un3> {
    pub op: Un1,
    pub want_addr_want_textaddr_want_errortext_how: [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub inputs: Un2,
    pub outputs: Un3,
}
impl<Un1: Copy, Un2: Copy, Un3: Copy> Copy for PhpStreamXportParamV2<Un1, Un2, Un3> {}
impl<Un1: Copy, Un2: Copy, Un3: Copy> Clone for PhpStreamXportParamV2<Un1, Un2, Un3> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Un1, Un2, Un3> PhpStreamXportParamV2<Un1, Un2, Un3> {
    pub fn want_addr(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 0) & 1) as u32
    }
    pub const fn set_want_addr(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn want_textaddr(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 1) & 1) as u32
    }
    pub const fn set_want_textaddr(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn want_errortext(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 2) & 1) as u32
    }
    pub const fn set_want_errortext(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
    pub fn how(&self) -> u32 {
        ((u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how) >> 3) & 3) as u32
    }
    pub const fn set_how(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.want_addr_want_textaddr_want_errortext_how);
        bits = (bits & !(3 << 3)) | ((value & 3) << 3);
        self.want_addr_want_textaddr_want_errortext_how = bits.to_le_bytes();
    }
}

/// pdo_pgsql_stmt (shared layout, round 83).
#[repr(C)]
pub struct PdoPgsqlStmtV2<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {
    pub H: *mut PdoPgsqlDbHandle,
    pub result: *mut Pgresult,
    pub cols: *mut PdoPgsqlColumn,
    pub cursor_name: *mut core::ffi::c_char,
    pub stmt_name: *mut core::ffi::c_char,
    pub query: *mut Str,
    pub param_values: *mut *mut core::ffi::c_char,
    pub param_lengths: *mut core::ffi::c_int,
    pub param_formats: *mut core::ffi::c_int,
    pub param_types: *mut Oid,
    pub current_row: core::ffi::c_int,
    pub is_prepared: bool,
    pub is_cursor_declared: bool,
    pub is_unbuffered: bool,
    pub is_running_unbuffered: bool,
}
impl<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> Copy for PdoPgsqlStmtV2<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {}
impl<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> Clone for PdoPgsqlStmtV2<Str, PdoPgsqlDbHandle, Pgresult, PdoPgsqlColumn, Oid> {
    fn clone(&self) -> Self {
        *self
    }
}

/// zlog_stream (shared layout, round 83).
#[repr(C)]
pub struct ZlogStreamV3<ZlogStreamBuffer> {
    pub flags: core::ffi::c_int,
    pub use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [u8; 2],
    pub c2rust_padding: [u8; 2],
    pub fd: core::ffi::c_int,
    pub line: core::ffi::c_int,
    pub child_pid: core::ffi::c_int,
    pub function: *const core::ffi::c_char,
    pub buf: ZlogStreamBuffer,
    pub len: usize,
    pub buf_init_size: usize,
    pub prefix_len: usize,
    pub msg_prefix: *mut core::ffi::c_char,
    pub msg_prefix_len: usize,
    pub msg_suffix: *mut core::ffi::c_char,
    pub msg_suffix_len: usize,
    pub msg_final_suffix: *mut core::ffi::c_char,
    pub msg_final_suffix_len: usize,
}
impl<ZlogStreamBuffer: Copy> Copy for ZlogStreamV3<ZlogStreamBuffer> {}
impl<ZlogStreamBuffer: Copy> Clone for ZlogStreamV3<ZlogStreamBuffer> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<ZlogStreamBuffer> ZlogStreamV3<ZlogStreamBuffer> {
    pub fn use_syslog(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 0) & 1) as u32
    }
    pub const fn set_use_syslog(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_fd(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 1) & 1) as u32
    }
    pub const fn set_use_fd(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 2) & 1) as u32
    }
    pub const fn set_use_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_stderr(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 3) & 1) as u32
    }
    pub const fn set_use_stderr(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn prefix_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 4) & 1) as u32
    }
    pub const fn set_prefix_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn finished(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 5) & 1) as u32
    }
    pub const fn set_finished(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn full(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 6) & 1) as u32
    }
    pub const fn set_full(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn wrap(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 7) & 1) as u32
    }
    pub const fn set_wrap(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn msg_quote(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 8) & 1) as u32
    }
    pub const fn set_msg_quote(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn decorate(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 9) & 1) as u32
    }
    pub const fn set_decorate(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn is_stdout(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 10) & 1) as u32
    }
    pub const fn set_is_stdout(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 10)) | ((value & 1) << 10);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn over_limit(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 11) & 1) as u32
    }
    pub const fn set_over_limit(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 11)) | ((value & 1) << 11);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_external_logger(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 12) & 1) as u32
    }
    pub const fn set_use_external_logger(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 12)) | ((value & 1) << 12);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
}




/// _php_output_buffer (shared layout, round 83).
#[repr(C)]
pub struct PhpOutputBufferV3 {
    pub data: *mut core::ffi::c_char,
    pub size: usize,
    pub used: usize,
    pub free__reserved: [u8; 4],
    pub c2rust_padding: [u8; 4],
}
impl Copy for PhpOutputBufferV3 {}
impl Clone for PhpOutputBufferV3 {
    fn clone(&self) -> Self {
        *self
    }
}
impl PhpOutputBufferV3 {
    pub fn free(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 0) & 1) as u32
    }
    pub const fn set_free(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.free__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> u32 {
        ((u32::from_le_bytes(self.free__reserved) >> 1) & 2147483647) as u32
    }
    pub const fn set__reserved(&mut self, value: u32) {
        let value = value as u32;
        let mut bits = u32::from_le_bytes(self.free__reserved);
        bits = (bits & !(2147483647 << 1)) | ((value & 2147483647) << 1);
        self.free__reserved = bits.to_le_bytes();
    }
}

/// _zend_accel_hash (shared layout, round 83).
#[repr(C)]
pub struct ZendAccelHash<Uintptr, ZendAccelHashEntry> {
    
    pub hash_table: *mut Uintptr,
    pub hash_entries: *mut ZendAccelHashEntry,
    pub num_entries: u32,
    pub max_num_entries: u32,
    pub num_direct_entries: u32,
}
impl<Uintptr, ZendAccelHashEntry> Copy for ZendAccelHash<Uintptr, ZendAccelHashEntry> {}
impl<Uintptr, ZendAccelHashEntry> Clone for ZendAccelHash<Uintptr, ZendAccelHashEntry> {
    fn clone(&self) -> Self {
        *self
    }
}

/// _zend_accel_hash_entry (shared layout, round 83).
#[repr(C)]
pub struct ZendAccelHashEntry<Str, Uintptr> {
    pub hash_value: u64,
    pub key: *mut Str,
    pub next: *mut Self,
    
    pub data: Uintptr,
}
impl<Str, Uintptr: Copy> Copy for ZendAccelHashEntry<Str, Uintptr> {}
impl<Str, Uintptr: Copy> Clone for ZendAccelHashEntry<Str, Uintptr> {
    fn clone(&self) -> Self {
        *self
    }
}


/// pdo_mysql_db_handle (shared layout, round 83).
#[repr(C)]
pub struct PdoMysqlDbHandleV2<Mysqlnd, PdoMysqlErrorInfo> {
    pub server: *mut Mysqlnd,
                            pub assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile:
        [u8; 1],
        pub c2rust_padding: [u8; 7],
    pub einfo: PdoMysqlErrorInfo,
}
impl<Mysqlnd, PdoMysqlErrorInfo: Copy> Copy for PdoMysqlDbHandleV2<Mysqlnd, PdoMysqlErrorInfo> {}
impl<Mysqlnd, PdoMysqlErrorInfo: Copy> Clone for PdoMysqlDbHandleV2<Mysqlnd, PdoMysqlErrorInfo> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Mysqlnd, PdoMysqlErrorInfo> PdoMysqlDbHandleV2<Mysqlnd, PdoMysqlErrorInfo> {
    pub fn assume_national_character_set_strings(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 0) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_assume_national_character_set_strings(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 0)) | ((value as u8 & 1) << 0);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
    pub fn attached(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 1) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_attached(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 1)) | ((value as u8 & 1) << 1);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
    pub fn buffered(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 2) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_buffered(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 2)) | ((value as u8 & 1) << 2);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
    pub fn emulate_prepare(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 3) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_emulate_prepare(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 3)) | ((value as u8 & 1) << 3);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
    pub fn fetch_table_names(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 4) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_fetch_table_names(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 4)) | ((value as u8 & 1) << 4);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
    pub fn local_infile(&self) -> ::core::ffi::c_uint {
        ((u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile) >> 5) & 1) as ::core::ffi::c_uint
    }
    pub const fn set_local_infile(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u8::from_le_bytes(self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile);
        bits = (bits & !(1 << 5)) | ((value as u8 & 1) << 5);
        self.assume_national_character_set_strings_attached_buffered_emulate_prepare_fetch_table_names_local_infile = bits.to_le_bytes();
    }
}


/// Nominal core cluster (transition round 107): concrete,
/// non-generic instantiations of the mutually recursive Zend
/// core types, defined once here so translated TUs alias to a
/// single nominal type instead of keeping per-TU anchor
/// definitions of _zval_struct / _zend_function /
/// _zend_object_handlers (519 copies each) plus generic
/// instantiations over TU-local names. Layouts are identical
/// to the canonical TU definitions by construction; the
/// const assertions below pin sizes against the generic forms.
pub type NominalZendValue = ZendValue<
    ZendRefcounted, ZendString, NominalArray, NominalObject,
    ZendResource, NominalReference, ZendAstRef, NominalZval,
    NominalClassEntry, NominalFunction,
>;
/// zval, nominal form (breaks the alias cycle).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalZval {
    pub value: NominalZendValue,
    pub u1: ZvalU1,
    pub u2: ZvalU2,
}
/// Bucket, nominal form.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalBucket {
    pub val: NominalZval,
    pub h: u64,
    pub key: *mut ZendString,
}
pub type NominalArrayData = ZendArrayData<NominalBucket, NominalZval>;
/// zend_array / HashTable, nominal form.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalArray {
    pub gc: ZendRefcountedH,
    pub u: ZendArrayU,
    pub nTableMask: u32,
    pub c2rust_unnamed: NominalArrayData,
    pub nNumUsed: u32,
    pub nNumOfElements: u32,
    pub nTableSize: u32,
    pub nInternalPointer: u32,
    pub nNextFreeElement: i64,
    pub pDestructor: OptRustFn1<*mut NominalZval, ()>,
}
/// zend_object, nominal form.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalObject {
    pub gc: ZendRefcountedH,
    pub handle: u32,
    pub extra_flags: u32,
    pub ce: *mut NominalClassEntry,
    pub handlers: *const NominalHandlers,
    pub properties: *mut NominalArray,
    pub properties_table: [NominalZval; 1],
}
pub type NominalPropertyInfoSourceList =
    ZendPropertyInfoSourceList<NominalPropertyInfo>;
pub type NominalReference =
    ZendReference<NominalZval, NominalPropertyInfoSourceList>;
pub type NominalPropertyInfo = ZendPropertyInfo<
    ZendString, NominalArray, NominalClassEntry, ZendType, NominalFunction,
>;
pub type NominalClassMutableData =
    ZendClassMutableData<NominalZval, NominalArray>;
pub type NominalErrorInfo = ZendErrorInfo<ZendString>;
pub type NominalClassIteratorFuncs = ZendClassIteratorFuncs<NominalFunction>;
pub type NominalClassArrayAccessFuncs =
    ZendClassArrayAccessFuncs<NominalFunction>;
pub type NominalClassName = ZendClassName<ZendString>;
pub type NominalTraitAlias = ZendTraitAlias<ZendString>;
pub type NominalTraitPrecedence = ZendTraitPrecedence<ZendString>;
pub type NominalTraitMethodReference = ZendTraitMethodReference<ZendString>;
pub type NominalInheritanceCacheEntry =
    ZendInheritanceCacheEntry<NominalClassEntry, ZendString, NominalErrorInfo>;
pub type NominalClassDependency =
    ZendClassDependency<ZendString, NominalClassEntry>;
pub type NominalObjectIterator = ZendObjectIterator<
    NominalObject, NominalZval, NominalObjectIteratorFuncs,
>;
pub type NominalObjectIteratorFuncs = ZendObjectIteratorFuncs<
    NominalObject, NominalZval, NominalArray, core::ffi::c_int,
>;
pub type NominalInternalArgInfo = ZendInternalArgInfo<ZendType>;
pub type NominalArgInfo = ZendArgInfo<ZendString, ZendType>;
pub type NominalFunctionEntry = ZendFunctionEntry<
    NominalZifHandler, NominalInternalArgInfo, ZendFramelessFunctionInfo,
>;
pub type NominalIniEntry = ZendIniEntry<ZendString>;
pub type NominalIniEntryDef = ZendIniEntryDef<NominalIniEntry, ZendString>;
pub type NominalModuleEntry = ZendModuleEntry<
    NominalIniEntry, ZendModuleDep, NominalFunctionEntry, core::ffi::c_int,
>;
pub type NominalOp = ZendOp<*const core::ffi::c_void, ZnodeOp>;
pub type NominalExecuteData =
    ZendExecuteData<NominalOp, NominalZval, NominalFunction, NominalArray>;
pub type NominalZifHandler =
    Option<unsafe fn(*mut NominalExecuteData, *mut NominalZval)>;
pub type NominalDtorFunc = OptRustFn1<*mut NominalZval, ()>;
pub type NominalFunctionCommon = ZendFunctionCommon<
    ZendString, NominalClassEntry, NominalFunction, NominalArgInfo,
    NominalArray, NominalPropertyInfo,
>;
pub type NominalOpArray = ZendOpArray<
    ZendString, NominalClassEntry, NominalFunction, NominalArgInfo,
    NominalArray, NominalPropertyInfo, NominalOp, ZendLiveRange,
    ZendTryCatchElement, NominalZval,
>;
pub type NominalInternalFunction = ZendInternalFunction<
    ZendString, NominalClassEntry, NominalFunction,
    NominalInternalArgInfo, NominalArray, NominalPropertyInfo,
    NominalZifHandler, NominalModuleEntry, ZendFramelessFunctionInfo,
>;
pub type NominalClassParent = ZendClassParent<NominalClassEntry, ZendString>;
pub type NominalClassCreateObject =
    ZendClassCreateObject<NominalClassEntry, NominalObject>;
pub type NominalClassInterfaces =
    ZendClassInterfaces<NominalClassEntry, NominalClassName>;
pub type NominalClassInfoUser = ZendClassInfoUser<ZendString>;
pub type NominalClassInfoInternal =
    ZendClassInfoInternal<NominalFunctionEntry, NominalModuleEntry>;
pub type NominalClassInfo =
    ZendClassInfo<NominalClassInfoUser, NominalClassInfoInternal>;
/// zend_class_entry, nominal form (concrete struct so embedded
/// views use nominal types throughout).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalClassEntry {
    pub type_0: core::ffi::c_char,
    pub name: *mut ZendString,
    pub c2rust_unnamed: NominalClassParent,
    pub refcount: core::ffi::c_int,
    pub ce_flags: u32,
    pub default_properties_count: core::ffi::c_int,
    pub default_static_members_count: core::ffi::c_int,
    pub default_properties_table: *mut NominalZval,
    pub default_static_members_table: *mut NominalZval,
    pub static_members_table__ptr: *mut NominalZval,
    pub function_table: NominalArray,
    pub properties_info: NominalArray,
    pub constants_table: NominalArray,
    pub mutable_data__ptr: *mut NominalClassMutableData,
    pub inheritance_cache: *mut NominalInheritanceCacheEntry,
    pub properties_info_table: *mut *mut NominalPropertyInfo,
    pub constructor: *mut NominalFunction,
    pub destructor: *mut NominalFunction,
    pub clone: *mut NominalFunction,
    pub __get: *mut NominalFunction,
    pub __set: *mut NominalFunction,
    pub __unset: *mut NominalFunction,
    pub __isset: *mut NominalFunction,
    pub __call: *mut NominalFunction,
    pub __callstatic: *mut NominalFunction,
    pub __tostring: *mut NominalFunction,
    pub __debugInfo: *mut NominalFunction,
    pub __serialize: *mut NominalFunction,
    pub __unserialize: *mut NominalFunction,
    pub default_object_handlers: *const NominalHandlers,
    pub iterator_funcs_ptr: *mut NominalClassIteratorFuncs,
    pub arrayaccess_funcs_ptr: *mut NominalClassArrayAccessFuncs,
    pub c2rust_unnamed_0: NominalClassCreateObject,
    pub get_iterator: OptRustFn3<*mut Self, *mut NominalZval, core::ffi::c_int, *mut NominalObjectIterator>,
    pub get_static_method:
        OptRustFn2<*mut Self, *mut ZendString, *mut NominalFunction>,
    pub serialize: OptRustFn4<*mut NominalZval, *mut *mut core::ffi::c_uchar, *mut usize, *mut ZendSerializeData, core::ffi::c_int>,
    pub unserialize: OptRustFn5<*mut NominalZval, *mut Self, *const core::ffi::c_uchar, usize, *mut ZendUnserializeData, core::ffi::c_int>,
    pub num_interfaces: u32,
    pub num_traits: u32,
    pub num_hooked_props: u32,
    pub num_hooked_prop_variance_checks: u32,
    pub c2rust_unnamed_1: NominalClassInterfaces,
    pub trait_names: *mut NominalClassName,
    pub trait_aliases: *mut *mut NominalTraitAlias,
    pub trait_precedences: *mut *mut NominalTraitPrecedence,
    pub attributes: *mut NominalArray,
    pub enum_backing_type: u32,
    pub backed_enum_table: *mut NominalArray,
    pub doc_comment: *mut ZendString,
    pub info: NominalClassInfo,
}

/// zend_function union, nominal form.
#[derive(Copy, Clone)]
#[repr(C)]
pub union NominalFunction {
    pub type_0: u8,
    pub quick_arg_flags: u32,
    pub common: NominalFunctionCommon,
    pub op_array: NominalOpArray,
    pub internal_function: NominalInternalFunction,
}

pub type NominalObjectFreeObj =
    OptRustFn1<*mut NominalObject, ()>;
pub type NominalObjectDtorObj =
    OptRustFn1<*mut NominalObject, ()>;
pub type NominalObjectCloneObj =
    OptRustFn1<*mut NominalObject, *mut NominalObject>;
pub type NominalObjectCloneObjWith = OptRustFn3<*mut NominalObject, *const NominalClassEntry, *const NominalArray, *mut NominalObject>;
pub type NominalObjectReadProperty = OptRustFn5<*mut NominalObject, *mut ZendString, core::ffi::c_int, *mut *mut core::ffi::c_void, *mut NominalZval, *mut NominalZval>;
pub type NominalObjectWriteProperty = OptRustFn4<*mut NominalObject, *mut ZendString, *mut NominalZval, *mut *mut core::ffi::c_void, *mut NominalZval>;
pub type NominalObjectReadDimension = OptRustFn4<*mut NominalObject, *mut NominalZval, core::ffi::c_int, *mut NominalZval, *mut NominalZval>;
pub type NominalObjectWriteDimension = Option<
    unsafe fn(
        *mut NominalObject,
        *mut NominalZval,
        *mut NominalZval,
    ),
>;
pub type NominalObjectGetPropertyPtrPtr = OptRustFn4<*mut NominalObject, *mut ZendString, core::ffi::c_int, *mut *mut core::ffi::c_void, *mut NominalZval>;
pub type NominalObjectHasProperty = OptRustFn4<*mut NominalObject, *mut ZendString, core::ffi::c_int, *mut *mut core::ffi::c_void, core::ffi::c_int>;
pub type NominalObjectUnsetProperty = Option<
    unsafe fn(
        *mut NominalObject,
        *mut ZendString,
        *mut *mut core::ffi::c_void,
    ),
>;
pub type NominalObjectHasDimension = OptRustFn3<*mut NominalObject, *mut NominalZval, core::ffi::c_int, core::ffi::c_int>;
pub type NominalObjectUnsetDimension = Option<
    unsafe fn(*mut NominalObject, *mut NominalZval),
>;
pub type NominalObjectGetProperties =
    OptRustFn1<*mut NominalObject, *mut NominalArray>;
pub type NominalObjectGetMethod = OptRustFn3<*mut *mut NominalObject, *mut ZendString, *const NominalZval, *mut NominalFunction>;
pub type NominalObjectGetConstructor =
    OptRustFn1<*mut NominalObject, *mut NominalFunction>;
pub type NominalObjectGetClassName =
    OptRustFn1<*const NominalObject, *mut ZendString>;
pub type NominalObjectCastObject = OptRustFn3<*mut NominalObject, *mut NominalZval, core::ffi::c_int, core::ffi::c_int>;
pub type NominalObjectCountElements = OptRustFn2<*mut NominalObject, *mut i64, core::ffi::c_int>;
pub type NominalObjectGetDebugInfo = OptRustFn2<*mut NominalObject, *mut core::ffi::c_int, *mut NominalArray>;
pub type NominalObjectGetClosure = OptRustFn5<*mut NominalObject, *mut *mut NominalClassEntry, *mut *mut NominalFunction, *mut *mut NominalObject, bool, core::ffi::c_int>;
pub type NominalObjectGetGc = OptRustFn3<*mut NominalObject, *mut *mut NominalZval, *mut core::ffi::c_int, *mut NominalArray>;
pub type NominalObjectDoOperation = OptRustFn4<u8, *mut NominalZval, *mut NominalZval, *mut NominalZval, core::ffi::c_int>;
pub type NominalObjectCompare = OptRustFn2<*mut NominalZval, *mut NominalZval, core::ffi::c_int>;
pub type NominalObjectGetPropertiesFor = OptRustFn2<*mut NominalObject, core::ffi::c_uint, *mut NominalArray>;

/// zend_object_handlers, nominal form.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalHandlers {
    pub offset: core::ffi::c_int,
    pub free_obj: NominalObjectFreeObj,
    pub dtor_obj: NominalObjectDtorObj,
    pub clone_obj: NominalObjectCloneObj,
    pub clone_obj_with: NominalObjectCloneObjWith,
    pub read_property: NominalObjectReadProperty,
    pub write_property: NominalObjectWriteProperty,
    pub read_dimension: NominalObjectReadDimension,
    pub write_dimension: NominalObjectWriteDimension,
    pub get_property_ptr_ptr: NominalObjectGetPropertyPtrPtr,
    pub has_property: NominalObjectHasProperty,
    pub unset_property: NominalObjectUnsetProperty,
    pub has_dimension: NominalObjectHasDimension,
    pub unset_dimension: NominalObjectUnsetDimension,
    pub get_properties: NominalObjectGetProperties,
    pub get_method: NominalObjectGetMethod,
    pub get_constructor: NominalObjectGetConstructor,
    pub get_class_name: NominalObjectGetClassName,
    pub cast_object: NominalObjectCastObject,
    pub count_elements: NominalObjectCountElements,
    pub get_debug_info: NominalObjectGetDebugInfo,
    pub get_closure: NominalObjectGetClosure,
    pub get_gc: NominalObjectGetGc,
    pub do_operation: NominalObjectDoOperation,
    pub compare: NominalObjectCompare,
    pub get_properties_for: NominalObjectGetPropertiesFor,
}

/// VM variant of the nominal cluster (round 108): the
/// executor TU keeps opcode handlers as real function
/// pointers instead of the c_void handler field used by
/// every other TU, so its op/execute_data get VM nominal
/// forms with identical layout.
pub type NominalVmOpcodeHandler = OptRustFn2<*mut NominalVmExecuteData, *const NominalVmOp, *const NominalVmOp>;
/// zend_op, VM nominal form (fn-pointer handler).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalVmOp {
    pub handler: NominalVmOpcodeHandler,
    pub op1: ZnodeOp,
    pub op2: ZnodeOp,
    pub result: ZnodeOp,
    pub extended_value: u32,
    pub lineno: u32,
    pub opcode: u8,
    pub op1_type: u8,
    pub op2_type: u8,
    pub result_type: u8,
}
pub type NominalVmExecuteData =
    ZendExecuteData<NominalVmOp, NominalZval, NominalFunction, NominalArray>;

const _: () = {
    assert!(core::mem::size_of::<NominalZval>() == 16);
    assert!(core::mem::size_of::<NominalArray>() == 56);
    assert!(core::mem::size_of::<NominalObject>() == 56);
    assert!(core::mem::size_of::<NominalHandlers>() == 208);
    assert!(core::mem::size_of::<NominalVmOp>() == core::mem::size_of::<NominalOp>());
    assert!(core::mem::offset_of!(NominalVmOp, opcode) == 28);
    assert!(core::mem::offset_of!(NominalHandlers, free_obj) == 8);
    assert!(core::mem::size_of::<NominalClassEntry>() == 520);
    assert!(core::mem::offset_of!(NominalClassEntry, function_table) == 64);
    assert!(core::mem::offset_of!(NominalClassEntry, info) == 504);
    assert!(
        core::mem::size_of::<NominalFunction>()
            == core::mem::size_of::<NominalOpArray>()
    );
};

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type FuncMysqlndConnClose<MYSQLND, EnumConnectionCloseType, EnumFuncStatus> = OptRustFn2<*mut MYSQLND, EnumConnectionCloseType, EnumFuncStatus>;
pub type FuncMysqlndConnDtor<MYSQLND> = OptRustFn1<*mut MYSQLND, ()>;
pub type FuncMysqlndConnCloneObject<MYSQLND> = OptRustFn1<*mut MYSQLND, *mut MYSQLND>;
pub type FuncMysqlndDataConnect<MYSQLND, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn8<*mut MYSQLND, MYSQLNDCSTRING, MYSQLNDCSTRING, MYSQLNDCSTRING, MYSQLNDCSTRING, core::ffi::c_uint, MYSQLNDCSTRING, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndConnDataGetScheme<MYSQLNDCONNDATA, MYSQLNDCSTRING, MYSQLNDSTRING> = OptRustFn6<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, *mut MYSQLNDCSTRING, core::ffi::c_uint, *mut bool, *mut bool, MYSQLNDSTRING>;
pub type FuncMysqlndConnDataGetClientApiCapabilities<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, usize>;
pub type FuncMysqlndConnDataNegotiateClientApiCapabilities<MYSQLNDCONNDATA> = OptRustFn2<*mut MYSQLNDCONNDATA, usize, usize>;
pub type FuncMysqlndConnDataSetClientOption2d<MYSQLNDCONNDATA, EnumMysqlndClientOption, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDCONNDATA, EnumMysqlndClientOption, *const core::ffi::c_char, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataFetchAuthPluginByName<StMysqlndAuthenticationPlugin> = OptRustFn1<*const core::ffi::c_char, *mut StMysqlndAuthenticationPlugin>;
pub type FuncAuthPluginHandleServerResponse<StMysqlndAuthenticationPlugin, MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn10<*mut StMysqlndAuthenticationPlugin, *mut MYSQLNDCONNDATA, *const core::ffi::c_uchar, usize, *const core::ffi::c_char, usize, *mut *mut core::ffi::c_char, *mut usize, *mut *mut core::ffi::c_uchar, *mut usize, EnumFuncStatus>;
pub type FuncAuthPluginGetAuthData<StMysqlndAuthenticationPlugin, MYSQLNDCONNDATA, MYSQLNDSESSIONOPTIONS, MYSQLNDPFCDATA> = OptRustFn11<*mut StMysqlndAuthenticationPlugin, *mut usize, *mut MYSQLNDCONNDATA, *const core::ffi::c_char, *const core::ffi::c_char, usize, *mut core::ffi::c_uchar, usize, *const MYSQLNDSESSIONOPTIONS, *const MYSQLNDPFCDATA, u64, *mut core::ffi::c_uchar>;
pub type FuncMysqlndPfcFreeContents<MYSQLNDPFC> = OptRustFn1<*mut MYSQLNDPFC, ()>;
pub type FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer<MYSQLNDPFC, MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDPFC, *mut MYSQLNDVIO, usize, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, EnumFuncStatus>;
pub type FuncMysqlndErrorInfoSetClientError<MYSQLNDERRORINFO> = OptRustFn4<*mut MYSQLNDERRORINFO, core::ffi::c_uint, *const core::ffi::c_char, *const core::ffi::c_char, ()>;
pub type FuncMysqlndErrorInfoReset<MYSQLNDERRORINFO> = OptRustFn1<*mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndVioFreeContents<MYSQLNDVIO> = OptRustFn1<*mut MYSQLNDVIO, ()>;
pub type FuncMysqlndVioConsumeUneatenData<MYSQLNDVIO, PhpMysqlndServerCommand> = OptRustFn2<*mut MYSQLNDVIO, PhpMysqlndServerCommand, usize>;
pub type FuncMysqlndVioNetworkWrite<MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn5<*mut MYSQLNDVIO, *const core::ffi::c_uchar, usize, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, isize>;
pub type FuncMysqlndVioNetworkRead<MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDVIO, *mut core::ffi::c_uchar, usize, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, EnumFuncStatus>;
pub type FuncMysqlndVioDisableSsl<MYSQLNDVIO, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDVIO, EnumFuncStatus>;
pub type FuncMysqlndVioEnableSsl<MYSQLNDVIO, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDVIO, EnumFuncStatus>;
pub type FuncMysqlndVioPostConnectSetOpt<MYSQLNDVIO, MYSQLNDCSTRING, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn4<*mut MYSQLNDVIO, MYSQLNDCSTRING, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndVioSetClientOption<MYSQLNDVIO, EnumMysqlndClientOption, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDVIO, EnumMysqlndClientOption, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndVioGetOpenStream<MYSQLNDVIO, MYSQLNDCSTRING, MYSQLNDERRORINFO, FuncMysqlndVioOpenStream> = OptRustFn3<*mut MYSQLNDVIO, MYSQLNDCSTRING, *mut MYSQLNDERRORINFO, FuncMysqlndVioOpenStream>;
pub type FuncMysqlndVioOpenStream<MYSQLNDVIO, MYSQLNDCSTRING, MYSQLNDSTATS, MYSQLNDERRORINFO, PhpStream> = OptRustFn5<*mut MYSQLNDVIO, MYSQLNDCSTRING, bool, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, *mut PhpStream>;
pub type FuncMysqlndVioHasValidStream<MYSQLNDVIO> = OptRustFn1<*const MYSQLNDVIO, bool>;
pub type FuncMysqlndVioSetStream<MYSQLNDVIO, PhpStream, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDVIO, *mut PhpStream, EnumFuncStatus>;
pub type FuncMysqlndVioGetStream<MYSQLNDVIO, PhpStream> = OptRustFn1<*const MYSQLNDVIO, *mut PhpStream>;
pub type FuncMysqlndVioCloseStream<MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDVIO, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndVioConnect<MYSQLNDVIO, MYSQLNDCSTRING, MYSQLNDSTATS, MYSQLNDERRORINFO, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDVIO, MYSQLNDCSTRING, bool, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, EnumFuncStatus>;
pub type FuncMysqlndVioDtor<MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDVIO, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndVioInit<MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDVIO, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndPfcReceive<MYSQLNDPFC, MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO, EnumFuncStatus> = OptRustFn6<*mut MYSQLNDPFC, *mut MYSQLNDVIO, *mut core::ffi::c_uchar, usize, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, EnumFuncStatus>;
pub type FuncMysqlndPfcSend<MYSQLNDPFC, MYSQLNDVIO, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn6<*mut MYSQLNDPFC, *mut MYSQLNDVIO, *mut core::ffi::c_uchar, usize, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, usize>;
pub type FuncMysqlndPfcEncode<EnumFuncStatus> = OptRustFn4<*mut core::ffi::c_uchar, *mut usize, *const core::ffi::c_uchar, usize, EnumFuncStatus>;
pub type FuncMysqlndPfcDecode<EnumFuncStatus> = OptRustFn4<*mut core::ffi::c_uchar, usize, *const core::ffi::c_uchar, usize, EnumFuncStatus>;
pub type FuncMysqlndPfcSetClientOption<MYSQLNDPFC, EnumMysqlndClientOption, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDPFC, EnumMysqlndClientOption, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndPfcReset<MYSQLNDPFC, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDPFC, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndPfcDtor<MYSQLNDPFC, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDPFC, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndPfcInit<MYSQLNDPFC, MYSQLNDSTATS, MYSQLNDERRORINFO> = OptRustFn3<*mut MYSQLNDPFC, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, ()>;
pub type FuncMysqlndConnDataConnectHandshake<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn6<*mut MYSQLNDCONNDATA, *const MYSQLNDCSTRING, *const MYSQLNDCSTRING, *const MYSQLNDCSTRING, *const MYSQLNDCSTRING, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndConnDataGetUpdatedConnectFlags<MYSQLNDCONNDATA> = OptRustFn2<*mut MYSQLNDCONNDATA, core::ffi::c_uint, core::ffi::c_uint>;
pub type FuncMysqlndConnDataExecuteInitCommands<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxSavepointRelease<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxSavepoint<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxCorOptionsToString<MYSQLNDCONNDATA, SmartStr> = OptRustFn3<*const MYSQLNDCONNDATA, *mut SmartStr, core::ffi::c_uint, ()>;
pub type FuncMysqlndConnDataTxCommitOrRollback<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDCONNDATA, bool, core::ffi::c_uint, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxBegin<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, core::ffi::c_uint, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxRollback<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataTxCommit<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataSetAutocommit<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndConnDataResultInit<MYSQLNDRES> = OptRustFn1<core::ffi::c_uint, *mut MYSQLNDRES>;
pub type FuncMysqlndResResultMetaInit<MYSQLNDRES, MYSQLNDRESMETADATA> = OptRustFn2<*mut MYSQLNDRES, core::ffi::c_uint, *mut MYSQLNDRESMETADATA>;
pub type FuncMysqlndResMetaFreeMetadata<MYSQLNDRESMETADATA> = OptRustFn1<*mut MYSQLNDRESMETADATA, ()>;
pub type FuncMysqlndResMetaCloneMetadata<MYSQLNDRES, MYSQLNDRESMETADATA> = OptRustFn2<*mut MYSQLNDRES, *const MYSQLNDRESMETADATA, *mut MYSQLNDRESMETADATA>;
pub type FuncMysqlndResMetaReadMetadata<MYSQLNDRESMETADATA, MYSQLNDCONNDATA, MYSQLNDRES, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDRESMETADATA, *mut MYSQLNDCONNDATA, *mut MYSQLNDRES, EnumFuncStatus>;
pub type FuncMysqlndResMetaFieldSeek<MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET> = OptRustFn2<*mut MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET, MYSQLNDFIELDOFFSET>;
pub type FuncMysqlndResMetaFieldTell<MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET> = OptRustFn1<*const MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET>;
pub type FuncMysqlndResMetaFetchFields<MYSQLNDRESMETADATA, MYSQLNDFIELD> = OptRustFn1<*mut MYSQLNDRESMETADATA, *const MYSQLNDFIELD>;
pub type FuncMysqlndResMetaFetchFieldDirect<MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET, MYSQLNDFIELD> = OptRustFn2<*const MYSQLNDRESMETADATA, MYSQLNDFIELDOFFSET, *const MYSQLNDFIELD>;
pub type FuncMysqlndResMetaFetchField<MYSQLNDRESMETADATA, MYSQLNDFIELD> = OptRustFn1<*mut MYSQLNDRESMETADATA, *const MYSQLNDFIELD>;
pub type FuncMysqlndResFreeResultContents<MYSQLNDRES> = OptRustFn1<*mut MYSQLNDRES, ()>;
pub type FuncMysqlndResFreeResult<MYSQLNDRES, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDRES, bool, EnumFuncStatus>;
pub type FuncMysqlndResFreeResultBuffers<MYSQLNDRES> = OptRustFn1<*mut MYSQLNDRES, ()>;
pub type FuncMysqlndResStoreResultFetchData<MYSQLNDCONNDATA, MYSQLNDRES, MYSQLNDRESMETADATA, MYSQLNDROWBUFFER, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDCONNDATA, *mut MYSQLNDRES, *mut MYSQLNDRESMETADATA, *mut *mut MYSQLNDROWBUFFER, bool, EnumFuncStatus>;
pub type FuncMysqlndResFetchLengths<MYSQLNDRES> = OptRustFn1<*const MYSQLNDRES, *const usize>;
pub type FuncMysqlndResReadResultMetadata<MYSQLNDRES, MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDRES, *mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndResFetchFields<MYSQLNDRES, MYSQLNDFIELD> = OptRustFn1<*mut MYSQLNDRES, *const MYSQLNDFIELD>;
pub type FuncMysqlndResFetchFieldDirect<MYSQLNDRES, MYSQLNDFIELDOFFSET, MYSQLNDFIELD> = OptRustFn2<*mut MYSQLNDRES, MYSQLNDFIELDOFFSET, *const MYSQLNDFIELD>;
pub type FuncMysqlndResFetchField<MYSQLNDRES, MYSQLNDFIELD> = OptRustFn1<*mut MYSQLNDRES, *const MYSQLNDFIELD>;
pub type FuncMysqlndResFieldTell<MYSQLNDRES, MYSQLNDFIELDOFFSET> = OptRustFn1<*const MYSQLNDRES, MYSQLNDFIELDOFFSET>;
pub type FuncMysqlndResSeekField<MYSQLNDRES, MYSQLNDFIELDOFFSET> = OptRustFn2<*mut MYSQLNDRES, MYSQLNDFIELDOFFSET, MYSQLNDFIELDOFFSET>;
pub type FuncMysqlndResSeekData<MYSQLNDRES, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDRES, u64, EnumFuncStatus>;
pub type FuncMysqlndResSkipResult<MYSQLNDRES> = OptRustFn1<*mut MYSQLNDRES, ()>;
pub type FuncMysqlndResNumFields<MYSQLNDRES> = OptRustFn1<*const MYSQLNDRES, core::ffi::c_uint>;
pub type FuncMysqlndResNumRows<MYSQLNDRES> = OptRustFn1<*const MYSQLNDRES, u64>;
pub type FuncMysqlndResFetchRowC<MYSQLNDRES, MYSQLNDROWC> = OptRustFn1<*mut MYSQLNDRES, MYSQLNDROWC>;
pub type FuncMysqlndResFetchInto<MYSQLNDRES, Zval> = OptRustFn3<*mut MYSQLNDRES, core::ffi::c_uint, *mut Zval, ()>;
pub type FuncMysqlndResStoreResult<MYSQLNDRES, MYSQLNDCONNDATA, MYSQLNDSTMTDATA> = OptRustFn3<*mut MYSQLNDRES, *mut MYSQLNDCONNDATA, *mut MYSQLNDSTMTDATA, *mut MYSQLNDRES>;
pub type MysqlndStmtUseOrStoreFunc<MYSQLNDSTMT, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRES>;
pub type FuncMysqlndStmtFreeStmtResult<MYSQLNDSTMT> = OptRustFn1<*mut MYSQLNDSTMT, ()>;
pub type FuncMysqlndStmtFlush<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtFreeStmtContent<MYSQLNDSTMT> = OptRustFn1<*mut MYSQLNDSTMT, ()>;
pub type FuncMysqlndStmtParseExecuteResponse<MYSQLNDSTMT, EnumMysqlndParseExecResponseType, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, EnumMysqlndParseExecResponseType, EnumFuncStatus>;
pub type FuncMysqlndStmtGenerateExecuteRequest<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDSTMT, *mut *mut core::ffi::c_uchar, *mut usize, *mut bool, EnumFuncStatus>;
pub type FuncMysqlndStmtServerStatus<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, core::ffi::c_uint>;
pub type FuncMysqlndStmtFreeResultBind<MYSQLNDSTMT, MYSQLNDRESULTBIND> = OptRustFn2<*mut MYSQLNDSTMT, *mut MYSQLNDRESULTBIND, ()>;
pub type FuncMysqlndStmtFreeParameterBind<MYSQLNDSTMT, MYSQLNDPARAMBIND> = OptRustFn2<*mut MYSQLNDSTMT, *mut MYSQLNDPARAMBIND, ()>;
pub type FuncMysqlndStmtAllocResultBind<MYSQLNDSTMT, MYSQLNDRESULTBIND> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRESULTBIND>;
pub type FuncMysqlndStmtAllocParamBind<MYSQLNDSTMT, MYSQLNDPARAMBIND> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDPARAMBIND>;
pub type FuncMysqlndStmtSetAttribute<MYSQLNDSTMT, MysqlndStmtAttr, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDSTMT, MysqlndStmtAttr, *const core::ffi::c_void, EnumFuncStatus>;
pub type FuncMysqlndStmtGetAttribute<MYSQLNDSTMT, MysqlndStmtAttr, EnumFuncStatus> = OptRustFn3<*const MYSQLNDSTMT, MysqlndStmtAttr, *mut core::ffi::c_void, EnumFuncStatus>;
pub type FuncMysqlndStmtGetSqlstate<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, *const core::ffi::c_char>;
pub type FuncMysqlndStmtGetErrorStr<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, *const core::ffi::c_char>;
pub type FuncMysqlndStmtGetErrorNo<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, core::ffi::c_uint>;
pub type FuncMysqlndStmtGetWarningCount<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, core::ffi::c_uint>;
pub type FuncMysqlndStmtGetFieldCount<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, core::ffi::c_uint>;
pub type FuncMysqlndStmtGetParamCount<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, core::ffi::c_uint>;
pub type FuncMysqlndStmtGetNumRows<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, u64>;
pub type FuncMysqlndStmtGetAffectedRows<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, u64>;
pub type FuncMysqlndStmtGetLastInsertId<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, u64>;
pub type FuncMysqlndStmtGetResultMetadata<MYSQLNDSTMT, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRES>;
pub type FuncMysqlndStmtSendLongData<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDSTMT, core::ffi::c_uint, *const core::ffi::c_char, u64, EnumFuncStatus>;
pub type FuncMysqlndStmtBindOneResult<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndStmtBindResult<MYSQLNDSTMT, MYSQLNDRESULTBIND, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, *mut MYSQLNDRESULTBIND, EnumFuncStatus>;
pub type FuncMysqlndStmtRefreshBindParam<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtBindOneParameter<MYSQLNDSTMT, Zval, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDSTMT, core::ffi::c_uint, *mut Zval, core::ffi::c_uchar, EnumFuncStatus>;
pub type FuncMysqlndStmtBindParameters<MYSQLNDSTMT, MYSQLNDPARAMBIND, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, *mut MYSQLNDPARAMBIND, EnumFuncStatus>;
pub type FuncMysqlndStmtFetch<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, *mut bool, EnumFuncStatus>;
pub type FuncMysqlndStmtDtor<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, bool, EnumFuncStatus>;
pub type FuncMysqlndStmtCloseOnServer<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDSTMT, bool, EnumFuncStatus>;
pub type FuncMysqlndStmtReset<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtSeekData<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*const MYSQLNDSTMT, u64, EnumFuncStatus>;
pub type FuncMysqlndStmtFreeResult<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtNextResult<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtMoreResults<MYSQLNDSTMT> = OptRustFn1<*const MYSQLNDSTMT, bool>;
pub type FuncMysqlndStmtGetResult<MYSQLNDSTMT, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRES>;
pub type FuncMysqlndStmtStoreResult<MYSQLNDSTMT, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRES>;
pub type FuncMysqlndStmtUseResult<MYSQLNDSTMT, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDSTMT, *mut MYSQLNDRES>;
pub type FuncMysqlndStmtExecute<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndStmtSendExecute<MYSQLNDSTMT, EnumMysqlndSendExecuteType, Zval, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDSTMT, EnumMysqlndSendExecuteType, *mut Zval, *mut Zval, EnumFuncStatus>;
pub type FuncMysqlndStmtPrepare<MYSQLNDSTMT, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDSTMT, *const core::ffi::c_char, usize, EnumFuncStatus>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type FuncMysqlndUpsertStatusSetAffectedRowsToError<MYSQLNDUPSERTSTATUS> = OptRustFn1<*mut MYSQLNDUPSERTSTATUS, ()>;
pub type FuncMysqlndUpsertStatusReset<MYSQLNDUPSERTSTATUS> = OptRustFn1<*mut MYSQLNDUPSERTSTATUS, ()>;
pub type FuncMysqlndResUseResult<MYSQLNDRES, MYSQLNDSTMTDATA> = OptRustFn2<*mut MYSQLNDRES, *mut MYSQLNDSTMTDATA, *mut MYSQLNDRES>;
pub type MysqlndFetchRowFunc<MYSQLNDRES, Zval, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDRES, *mut *mut Zval, core::ffi::c_uint, *mut bool, EnumFuncStatus>;
pub type FuncMysqlndResultUnbufferedFreeResult<MYSQLNDRESUNBUFFERED, MYSQLNDSTATS> = OptRustFn2<*mut MYSQLNDRESUNBUFFERED, *mut MYSQLNDSTATS, ()>;
pub type FuncMysqlndResultUnbufferedFetchLengths<MYSQLNDRESUNBUFFERED> = OptRustFn1<*const MYSQLNDRESUNBUFFERED, *const usize>;
pub type FuncMysqlndResultUnbufferedNumRows<MYSQLNDRESUNBUFFERED> = OptRustFn1<*const MYSQLNDRESUNBUFFERED, u64>;
pub type FuncMysqlndResRowDecoder<MYSQLNDROWBUFFER, Zval, MYSQLNDFIELD, MYSQLNDSTATS, EnumFuncStatus> = OptRustFn6<*mut MYSQLNDROWBUFFER, *mut Zval, core::ffi::c_uint, *const MYSQLNDFIELD, bool, *mut MYSQLNDSTATS, EnumFuncStatus>;
pub type FuncMysqlndResultBufferedFreeResult<MYSQLNDRESBUFFERED> = OptRustFn1<*mut MYSQLNDRESBUFFERED, ()>;
pub type FuncMysqlndResultBufferedDataSeek<MYSQLNDRESBUFFERED, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDRESBUFFERED, u64, EnumFuncStatus>;
pub type FuncMysqlndResultBufferedFetchLengths<MYSQLNDRESBUFFERED> = OptRustFn1<*const MYSQLNDRESBUFFERED, *const usize>;
pub type FuncMysqlndResultBufferedNumRows<MYSQLNDRESBUFFERED> = OptRustFn1<*const MYSQLNDRESBUFFERED, u64>;
pub type FuncMysqlndConnDataSslSet<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn6<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, *const core::ffi::c_char, *const core::ffi::c_char, *const core::ffi::c_char, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataSendClose<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataEndPsession<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, ()>;
pub type FuncMysqlndConnDataRestartPsession<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, ()>;
pub type FuncMysqlndConnDataFreeReference<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataGetReference<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, *mut MYSQLNDCONNDATA>;
pub type FuncMysqlndConnDataQueryReadResultSetHeader<MYSQLNDCONNDATA, MYSQLNDSTMT, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *mut MYSQLNDSTMT, EnumFuncStatus>;
pub type FuncMysqlndConnDataDtor<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, ()>;
pub type FuncMysqlndConnDataFreeOptions<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, ()>;
pub type FuncMysqlndConnDataFreeContents<MYSQLNDCONNDATA> = OptRustFn1<*mut MYSQLNDCONNDATA, ()>;
pub type FuncMysqlndConnDataSetClientOption<MYSQLNDCONNDATA, EnumMysqlndClientOption, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, EnumMysqlndClientOption, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataSetServerOption<MYSQLNDCONNDATA, EnumMysqlndServerOption, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, EnumMysqlndServerOption, EnumFuncStatus>;
pub type FuncMysqlndConnDataGetServerStatus<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, core::ffi::c_uint>;
pub type FuncMysqlndConnDataGetFieldCount<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, core::ffi::c_uint>;
pub type FuncMysqlndConnDataGetWarningCount<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, core::ffi::c_uint>;
pub type FuncMysqlndConnDataGetAffectedRows<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, u64>;
pub type FuncMysqlndConnDataGetLastInsertId<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, u64>;
pub type FuncMysqlndConnDataListMethod<MYSQLNDCONNDATA, MYSQLNDRES> = OptRustFn4<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, *const core::ffi::c_char, *const core::ffi::c_char, *mut MYSQLNDRES>;
pub type FuncMysqlndConnDataCharsetName<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetLastMessage<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetProtocolInformation<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, core::ffi::c_uint>;
pub type FuncMysqlndConnDataGetHostInformation<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetServerStatistics<MYSQLNDCONNDATA, ZendString, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *mut *mut ZendString, EnumFuncStatus>;
pub type FuncMysqlndConnDataGetServerInformation<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetServerVersion<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, u64>;
pub type FuncMysqlndConnDataGetStatistics<MYSQLNDCONNDATA, Zval> = OptRustFn2<*const MYSQLNDCONNDATA, *mut Zval, ()>;
pub type FuncMysqlndConnDataGetThreadId<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, u64>;
pub type FuncMysqlndConnDataGetSqlstate<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetErrorStr<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, *const core::ffi::c_char>;
pub type FuncMysqlndConnDataGetErrorNo<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, core::ffi::c_uint>;
pub type FuncMysqlndConnDataChangeUser<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn6<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, *const core::ffi::c_char, *const core::ffi::c_char, bool, usize, EnumFuncStatus>;
pub type FuncMysqlndConnDataServerDumpDebugInformation<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataSelectDb<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, usize, EnumFuncStatus>;
pub type FuncMysqlndConnDataKillConnection<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndConnDataPing<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataRefreshServer<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, u8, EnumFuncStatus>;
pub type FuncMysqlndConnDataStmtInit<MYSQLNDCONNDATA, MYSQLNDSTMT> = OptRustFn1<*mut MYSQLNDCONNDATA, *mut MYSQLNDSTMT>;
pub type FuncMysqlndConnDataMoreResults<MYSQLNDCONNDATA> = OptRustFn1<*const MYSQLNDCONNDATA, bool>;
pub type FuncMysqlndConnDataNextResult<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataStoreResult<MYSQLNDCONNDATA, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDCONNDATA, *mut MYSQLNDRES>;
pub type FuncMysqlndConnDataUseResult<MYSQLNDCONNDATA, MYSQLNDRES> = OptRustFn1<*mut MYSQLNDCONNDATA, *mut MYSQLNDRES>;
pub type FuncMysqlndConnDataReapQuery<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndConnDataSendQuery<MYSQLNDCONNDATA, Zval, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, usize, *mut Zval, *mut Zval, EnumFuncStatus>;
pub type FuncMysqlndConnDataQuery<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, usize, EnumFuncStatus>;
pub type FuncMysqlndConnDataSetCharset<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *const core::ffi::c_char, EnumFuncStatus>;
pub type FuncMysqlndConnDataEscapeString<MYSQLNDCONNDATA> = OptRustFn4<*mut MYSQLNDCONNDATA, *mut core::ffi::c_char, *const core::ffi::c_char, usize, u64>;
pub type FuncMysqlndConnDataConnect<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn8<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, MYSQLNDCSTRING, MYSQLNDCSTRING, MYSQLNDCSTRING, core::ffi::c_uint, MYSQLNDCSTRING, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndExecuteComHandshake<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, MYSQLNDCSTRING, MYSQLNDCSTRING, usize, EnumFuncStatus>;
pub type FuncMysqlndExecuteComEnableSsl<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn4<*mut MYSQLNDCONNDATA, usize, usize, core::ffi::c_uint, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtClose<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, u64, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtSendLongData<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtReset<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, u64, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtFetch<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtExecute<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStmtPrepare<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComReapResult<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndExecuteComChangeUser<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, bool, EnumFuncStatus>;
pub type FuncMysqlndExecuteComQuery<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComQuit<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndExecuteComRefresh<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, u8, EnumFuncStatus>;
pub type FuncMysqlndExecuteComProcessKill<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDCONNDATA, core::ffi::c_uint, bool, EnumFuncStatus>;
pub type FuncMysqlndExecuteComStatistics<MYSQLNDCONNDATA, ZendString, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, *mut *mut ZendString, EnumFuncStatus>;
pub type FuncMysqlndExecuteComPing<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndExecuteComInitDb<MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, MYSQLNDCSTRING, EnumFuncStatus>;
pub type FuncMysqlndExecuteComDebug<MYSQLNDCONNDATA, EnumFuncStatus> = OptRustFn1<*mut MYSQLNDCONNDATA, EnumFuncStatus>;
pub type FuncMysqlndExecuteComSetOption<MYSQLNDCONNDATA, EnumMysqlndServerOption, EnumFuncStatus> = OptRustFn2<*mut MYSQLNDCONNDATA, EnumMysqlndServerOption, EnumFuncStatus>;
pub type FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory<MYSQLNDCONNDATA, MYSQLNDPROTOCOLPAYLOADDECODERFACTORY> = OptRustFn2<*mut MYSQLNDCONNDATA, bool, *mut MYSQLNDPROTOCOLPAYLOADDECODERFACTORY>;
pub type FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEOF<MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, MYSQLNDERRORINFO, MYSQLNDUPSERTSTATUS, EnumFuncStatus> = OptRustFn3<*mut MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, *mut MYSQLNDERRORINFO, *mut MYSQLNDUPSERTSTATUS, EnumFuncStatus>;
pub type FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOK<MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, MYSQLNDERRORINFO, MYSQLNDUPSERTSTATUS, MYSQLNDSTRING, EnumFuncStatus> = OptRustFn5<*mut MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, *mut MYSQLNDERRORINFO, *mut MYSQLNDUPSERTSTATUS, bool, *mut MYSQLNDSTRING, EnumFuncStatus>;
pub type FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse<MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, MysqlndPacketType, PhpMysqlndServerCommand, MYSQLNDERRORINFO, MYSQLNDUPSERTSTATUS, MYSQLNDSTRING, EnumFuncStatus> = OptRustFn8<*mut MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, MysqlndPacketType, bool, PhpMysqlndServerCommand, bool, *mut MYSQLNDERRORINFO, *mut MYSQLNDUPSERTSTATUS, *mut MYSQLNDSTRING, EnumFuncStatus>;
pub type FuncMysqlndProtocolPayloadDecoderFactorySendCommand<MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, PhpMysqlndServerCommand, MYSQLNDCONNECTIONSTATE, MYSQLNDERRORINFO, MYSQLNDUPSERTSTATUS, MYSQLNDSTATS, FuncMysqlndConnDataSendClose, EnumFuncStatus> = OptRustFn11<*mut MYSQLNDPROTOCOLPAYLOADDECODERFACTORY, PhpMysqlndServerCommand, *const core::ffi::c_uchar, usize, bool, *mut MYSQLNDCONNECTIONSTATE, *mut MYSQLNDERRORINFO, *mut MYSQLNDUPSERTSTATUS, *mut MYSQLNDSTATS, FuncMysqlndConnDataSendClose, *mut core::ffi::c_void, EnumFuncStatus>;
pub type FuncMysqlndConnectionStateSet<MYSQLNDCONNECTIONSTATE, MysqlndConnectionState> = OptRustFn2<*mut MYSQLNDCONNECTIONSTATE, MysqlndConnectionState, ()>;
pub type FuncMysqlndConnectionStateGet<MYSQLNDCONNECTIONSTATE, MysqlndConnectionState> = OptRustFn1<*const MYSQLNDCONNECTIONSTATE, MysqlndConnectionState>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket<StMysqlndPacketCachedSha2Result> = OptRustFn1<*mut StMysqlndPacketCachedSha2Result, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket<StMysqlndPacketSha256PkRequestResponse> = OptRustFn1<*mut StMysqlndPacketSha256PkRequestResponse, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket<StMysqlndPacketSha256PkRequest> = OptRustFn1<*mut StMysqlndPacketSha256PkRequest, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket<StMysqlndPacketChgUserResp> = OptRustFn1<*mut StMysqlndPacketChgUserResp, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket<StMysqlndPacketPrepareResponse> = OptRustFn1<*mut StMysqlndPacketPrepareResponse, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket<StMysqlndPacketStats> = OptRustFn1<*mut StMysqlndPacketStats, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket<StMysqlndPacketRow> = OptRustFn1<*mut StMysqlndPacketRow, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket<StMysqlndPacketResField> = OptRustFn1<*mut StMysqlndPacketResField, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket<StMysqlndPacketRsetHeader> = OptRustFn1<*mut StMysqlndPacketRsetHeader, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket<StMysqlndPacketEof> = OptRustFn1<*mut StMysqlndPacketEof, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket<StMysqlndPacketCommand> = OptRustFn1<*mut StMysqlndPacketCommand, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket<StMysqlndPacketOk> = OptRustFn1<*mut StMysqlndPacketOk, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket<StMysqlndPacketChangeAuthResponse> = OptRustFn1<*mut StMysqlndPacketChangeAuthResponse, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket<StMysqlndPacketAuthResponse> = OptRustFn1<*mut StMysqlndPacketAuthResponse, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket<StMysqlndPacketAuth> = OptRustFn1<*mut StMysqlndPacketAuth, ()>;
pub type FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket<StMysqlndPacketGreet> = OptRustFn1<*mut StMysqlndPacketGreet, ()>;
pub type FuncMysqlndObjectFactoryGetVio<MYSQLNDSTATS, MYSQLNDERRORINFO, MYSQLNDVIO> = OptRustFn3<bool, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, *mut MYSQLNDVIO>;
pub type FuncMysqlndObjectFactoryGetPfc<MYSQLNDSTATS, MYSQLNDERRORINFO, MYSQLNDPFC> = OptRustFn3<bool, *mut MYSQLNDSTATS, *mut MYSQLNDERRORINFO, *mut MYSQLNDPFC>;
pub type FuncMysqlndObjectFactoryGetPreparedStatement<MYSQLNDCONNDATA, MYSQLNDSTMT> = OptRustFn1<*mut MYSQLNDCONNDATA, *mut MYSQLNDSTMT>;
pub type FuncMysqlndObjectFactoryCloneConnectionObject<MYSQLND> = OptRustFn1<*mut MYSQLND, *mut MYSQLND>;
pub type FuncMysqlndObjectFactoryGetConnection<StMysqlndObjectFactoryMethods, MYSQLND> = OptRustFn2<*mut StMysqlndObjectFactoryMethods, bool, *mut MYSQLND>;
pub type FuncMysqlndLocalInfileEnd = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type FuncMysqlndLocalInfileError = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_char, core::ffi::c_uint, core::ffi::c_int>;
pub type FuncMysqlndLocalInfileRead = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_uchar, core::ffi::c_uint, core::ffi::c_int>;
pub type FuncMysqlndLocalInfileInit = OptRustFn2<*mut *mut core::ffi::c_void, *const core::ffi::c_char, core::ffi::c_int>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type ZendObjectGetPropertiesForT<ZendObject, ZendArray> = OptRustFn2<*mut ZendObject, core::ffi::c_uint, *mut ZendArray>;
pub type ZendObjectCompareT<Zval> = OptRustFn2<*mut Zval, *mut Zval, core::ffi::c_int>;
pub type ZendObjectDoOperationT<Zval> = OptRustFn4<u8, *mut Zval, *mut Zval, *mut Zval, core::ffi::c_int>;
pub type ZendObjectGetDebugInfoT<ZendObject, HashTable> = OptRustFn2<*mut ZendObject, *mut core::ffi::c_int, *mut HashTable>;
pub type ZendObjectCountElementsT<ZendObject> = OptRustFn2<*mut ZendObject, *mut i64, core::ffi::c_int>;
pub type ZendObjectCastT<ZendObject, Zval> = OptRustFn3<*mut ZendObject, *mut Zval, core::ffi::c_int, core::ffi::c_int>;
pub type ZendObjectGetClassNameT<ZendObject, ZendString> = OptRustFn1<*const ZendObject, *mut ZendString>;
pub type ZendObjectGetConstructorT<ZendObject, ZendFunction> = OptRustFn1<*mut ZendObject, *mut ZendFunction>;
pub type ZendObjectGetPropertiesT<ZendObject, HashTable> = OptRustFn1<*mut ZendObject, *mut HashTable>;
pub type ZendObjectUnsetDimensionT<ZendObject, Zval> = OptRustFn2<*mut ZendObject, *mut Zval, ()>;
pub type ZendObjectWriteDimensionT<ZendObject, Zval> = OptRustFn3<*mut ZendObject, *mut Zval, *mut Zval, ()>;
pub type ZendObjectCloneObjT<ZendObject> = OptRustFn1<*mut ZendObject, *mut ZendObject>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type LxbDomNodeCbSetValueF<LxbDomNodeT, LxbCharT, LxbStatusT> = OptRustFn3<*mut LxbDomNodeT, *const LxbCharT, usize, LxbStatusT>;
pub type LxbDomNodeCbDestroyF<LxbDomNodeT, LxbStatusT> = OptRustFn1<*mut LxbDomNodeT, LxbStatusT>;
pub type LxbDomNodeCbRemoveF<LxbDomNodeT, LxbStatusT> = OptRustFn1<*mut LxbDomNodeT, LxbStatusT>;
pub type LxbDomNodeCbInsertF<LxbDomNodeT, LxbStatusT> = OptRustFn1<*mut LxbDomNodeT, LxbStatusT>;
pub type LxbDomInterfaceDestroyF = OptRustFn1<*mut core::ffi::c_void, *mut core::ffi::c_void>;
pub type LxbDomInterfaceCloneF<LxbDomDocumentT> = OptRustFn2<*mut LxbDomDocumentT, *const core::ffi::c_void, *mut core::ffi::c_void>;
pub type LxbDomInterfaceCreateF<LxbDomDocumentT, LxbTagIdT, LxbNsIdT> = OptRustFn3<*mut LxbDomDocumentT, LxbTagIdT, LxbNsIdT, *mut core::ffi::c_void>;
pub type ZendStringInitInternedFuncT<ZendString> = OptRustFn3<*const core::ffi::c_char, usize, bool, *mut ZendString>;
pub type LxbHtmlDocumentDoneCbF<LxbHtmlDocumentT, LxbStatusT> = OptRustFn1<*mut LxbHtmlDocumentT, LxbStatusT>;
pub type LxbHtmlDocumentParseCbF<LxbHtmlTreeT, LxbDomNodeT, LxbStatusT> = OptRustFn2<*mut LxbHtmlTreeT, *mut LxbDomNodeT, LxbStatusT>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type PhpStreamNotificationFunc<PhpStreamContext> = OptRustFn8<*mut PhpStreamContext, core::ffi::c_int, core::ffi::c_int, *mut core::ffi::c_char, core::ffi::c_int, usize, usize, *mut core::ffi::c_void, ()>;
pub type LlistDtorFuncT = OptRustFn1<*mut core::ffi::c_void, ()>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type ZendIniParserCbT<Zval> = OptRustFn5<*mut Zval, *mut Zval, *mut Zval, core::ffi::c_int, *mut core::ffi::c_void, ()>;
pub type ZendStreamFsizerT = OptRustFn1<*mut core::ffi::c_void, usize>;
pub type ZendStreamCloserT = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type LxbHtmlTokenizerTokenF<LxbHtmlTokenizerT, LxbHtmlTokenT> = OptRustFn3<*mut LxbHtmlTokenizerT, *mut LxbHtmlTokenT, *mut core::ffi::c_void, *mut LxbHtmlTokenT>;
pub type LxbHtmlTokenizerStateF<LxbHtmlTokenizerT, LxbCharT> = OptRustFn3<*mut LxbHtmlTokenizerT, *const LxbCharT, *const LxbCharT, *const LxbCharT>;
pub type XdebugLlistDtor = OptRustFn2<*mut core::ffi::c_void, *mut core::ffi::c_void, ()>;
pub type UserOpcodeHandlerT<ZendExecuteData> = OptRustFn1<*mut ZendExecuteData, core::ffi::c_int>;
pub type XdebugHashDtorT = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type XdebugHashApplySorterT = OptRustFn2<*const core::ffi::c_void, *const core::ffi::c_void, core::ffi::c_int>;
pub type XdebugVectorDtor = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type LxbHtmlTreeAppendAttrF<LxbHtmlTreeT, LxbDomAttrT, LxbStatusT> = OptRustFn3<*mut LxbHtmlTreeT, *mut LxbDomAttrT, *mut core::ffi::c_void, LxbStatusT>;
pub type LxbHtmlTreeInsertionModeF<LxbHtmlTreeT, LxbHtmlTokenT> = OptRustFn2<*mut LxbHtmlTreeT, *mut LxbHtmlTokenT, bool>;
pub type XmlFreeFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type ZendFiberClean<ZendFiberContext> = OptRustFn1<*mut ZendFiberContext, ()>;
pub type ZendFiberCoroutine<ZendFiberTransfer> = OptRustFn1<*mut ZendFiberTransfer, ()>;
pub type MbCutFn<ZendString> = OptRustFn4<*mut core::ffi::c_uchar, usize, usize, *mut core::ffi::c_uchar, *mut ZendString>;
pub type MbCheckFn = OptRustFn2<*mut core::ffi::c_uchar, usize, bool>;
pub type MbFromWcharFn<MbConvertBuf> = OptRustFn4<*mut u32, usize, *mut MbConvertBuf, bool, ()>;
pub type MbToWcharFn = OptRustFn5<*mut *mut core::ffi::c_uchar, *mut usize, *mut u32, usize, *mut core::ffi::c_uint, usize>;
pub type FlushFunctionT = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type OutputFunctionT = OptRustFn2<core::ffi::c_int, *mut core::ffi::c_void, core::ffi::c_int>;
pub type FilterFlushT<MbflConvertFilter> = OptRustFn1<*mut MbflConvertFilter, core::ffi::c_int>;
pub type SighandlerT = OptRustFn1<core::ffi::c_int, ()>;
pub type ZendStreamReaderT = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_char, usize, isize>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type PdoStmtCursorCloserFunc<PdoStmtT> = OptRustFn1<*mut PdoStmtT, core::ffi::c_int>;
pub type PdoStmtNextRowsetFunc<PdoStmtT> = OptRustFn1<*mut PdoStmtT, core::ffi::c_int>;
pub type PdoStmtGetColumnMetaFunc<PdoStmtT, Zval> = OptRustFn3<*mut PdoStmtT, i64, *mut Zval, core::ffi::c_int>;
pub type PdoStmtGetAttrFunc<PdoStmtT, Zval> = OptRustFn3<*mut PdoStmtT, i64, *mut Zval, core::ffi::c_int>;
pub type PdoStmtSetAttrFunc<PdoStmtT, Zval> = OptRustFn3<*mut PdoStmtT, i64, *mut Zval, core::ffi::c_int>;
pub type PdoStmtParamHookFunc<PdoStmtT, PdoBoundParamData, PdoParamEvent> = OptRustFn3<*mut PdoStmtT, *mut PdoBoundParamData, PdoParamEvent, core::ffi::c_int>;
pub type PdoStmtGetColDataFunc<PdoStmtT, Zval, PdoParamType> = OptRustFn4<*mut PdoStmtT, core::ffi::c_int, *mut Zval, *mut PdoParamType, core::ffi::c_int>;
pub type PdoStmtDescribeColFunc<PdoStmtT> = OptRustFn2<*mut PdoStmtT, core::ffi::c_int, core::ffi::c_int>;
pub type PdoStmtExecuteFunc<PdoStmtT> = OptRustFn1<*mut PdoStmtT, core::ffi::c_int>;
pub type PdoStmtDtorFunc<PdoStmtT> = OptRustFn1<*mut PdoStmtT, core::ffi::c_int>;
pub type PdoDbhSqlScanner<PdoScannerT> = OptRustFn1<*mut PdoScannerT, core::ffi::c_int>;
pub type PdoDbhGetGcFunc<PdoDbhT, ZendGetGcBuffer> = OptRustFn2<*mut PdoDbhT, *mut ZendGetGcBuffer, ()>;
pub type PdoDbhTxnFunc<PdoDbhT> = OptRustFn1<*mut PdoDbhT, bool>;
pub type PdoDbhRequestShutdown<PdoDbhT> = OptRustFn1<*mut PdoDbhT, ()>;
pub type PdoDbhCheckLivenessFunc<PdoDbhT> = OptRustFn1<*mut PdoDbhT, core::ffi::c_int>;
pub type PdoDbhGetAttrFunc<PdoDbhT, Zval> = OptRustFn3<*mut PdoDbhT, i64, *mut Zval, core::ffi::c_int>;
pub type PdoDbhFetchErrorFunc<PdoDbhT, PdoStmtT, Zval> = OptRustFn3<*mut PdoDbhT, *mut PdoStmtT, *mut Zval, ()>;
pub type PdoDbhLastIdFunc<PdoDbhT, ZendString> = OptRustFn2<*mut PdoDbhT, *const ZendString, *mut ZendString>;
pub type PdoDbhSetAttrFunc<PdoDbhT, Zval> = OptRustFn3<*mut PdoDbhT, i64, *mut Zval, bool>;
pub type PdoDbhDoFunc<PdoDbhT, ZendString> = OptRustFn2<*mut PdoDbhT, *const ZendString, i64>;
pub type PdoDbhCloseFunc<PdoDbhT> = OptRustFn1<*mut PdoDbhT, ()>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type LxbCssParserStateF<LxbCssParserT, LxbCssSyntaxTokenT> = OptRustFn3<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, bool>;
pub type LxbCssSyntaxCbDoneF<LxbCssParserT, LxbCssSyntaxTokenT, LxbStatusT> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, bool, LxbStatusT>;
pub type LxbCssSyntaxBeginQualifiedRuleF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxCbQualifiedRuleT> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, *mut *mut core::ffi::c_void, *const LxbCssSyntaxCbQualifiedRuleT>;
pub type LxbCssSyntaxBeginBlockF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxCbBlockT> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, *mut *mut core::ffi::c_void, *const LxbCssSyntaxCbBlockT>;
pub type LxbCssSyntaxBeginDeclarationsF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxCbDeclarationsT> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, *mut *mut core::ffi::c_void, *const LxbCssSyntaxCbDeclarationsT>;
pub type LxbCssSyntaxDeclarationEndF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxDeclarationOffsetT, LxbStatusT> = OptRustFn7<*mut LxbCssParserT, *mut core::ffi::c_void, *mut core::ffi::c_void, *const LxbCssSyntaxTokenT, *mut LxbCssSyntaxDeclarationOffsetT, bool, bool, LxbStatusT>;
pub type LxbCssSyntaxDeclarationNameF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssParserStateF> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, *mut *mut core::ffi::c_void, LxbCssParserStateF>;
pub type LxbCssSyntaxBeginAtRuleF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxCbAtRuleT> = OptRustFn4<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut core::ffi::c_void, *mut *mut core::ffi::c_void, *const LxbCssSyntaxCbAtRuleT>;
pub type LxbCssSyntaxStateF<LxbCssParserT, LxbCssSyntaxTokenT, LxbCssSyntaxRuleT> = OptRustFn3<*mut LxbCssParserT, *const LxbCssSyntaxTokenT, *mut LxbCssSyntaxRuleT, *const LxbCssSyntaxTokenT>;
pub type UriFuncFree<UriMemoryManagerStruct> = OptRustFn2<*mut UriMemoryManagerStruct, *mut core::ffi::c_void, ()>;
pub type UriFuncReallocarray<UriMemoryManagerStruct> = OptRustFn4<*mut UriMemoryManagerStruct, *mut core::ffi::c_void, usize, usize, *mut core::ffi::c_void>;
pub type UriFuncRealloc<UriMemoryManagerStruct> = OptRustFn3<*mut UriMemoryManagerStruct, *mut core::ffi::c_void, usize, *mut core::ffi::c_void>;
pub type UriFuncMalloc<UriMemoryManagerStruct> = OptRustFn2<*mut UriMemoryManagerStruct, usize, *mut core::ffi::c_void>;
pub type CopyCtorFuncT<Zval> = OptRustFn1<*mut Zval, ()>;
pub type UriFuncCalloc<UriMemoryManagerStruct> = OptRustFn3<*mut UriMemoryManagerStruct, usize, usize, *mut core::ffi::c_void>;
pub type PhpHashSerializeFuncT<PhpHashcontextObject, Zval, HashSpecResult> = OptRustFn3<*const PhpHashcontextObject, *mut i64, *mut Zval, HashSpecResult>;
pub type PhpHashCopyFuncT = OptRustFn3<*const core::ffi::c_void, *const core::ffi::c_void, *mut core::ffi::c_void, core::ffi::c_int>;
pub type PhpHashFinalFuncT = OptRustFn2<*mut core::ffi::c_uchar, *mut core::ffi::c_void, ()>;
pub type PhpHashInitFuncT<HashTable> = OptRustFn2<*mut core::ffi::c_void, *mut HashTable, ()>;
pub type CompareFuncT = OptRustFn2<*const core::ffi::c_void, *const core::ffi::c_void, core::ffi::c_int>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type ApplyFuncArgT<Zval> = OptRustFn2<*mut Zval, *mut core::ffi::c_void, core::ffi::c_int>;
pub type XmlCharEncodingOutputFunc = OptRustFn4<*mut core::ffi::c_uchar, *mut core::ffi::c_int, *const core::ffi::c_uchar, *mut core::ffi::c_int, core::ffi::c_int>;
pub type XmlCharEncodingInputFunc = OptRustFn4<*mut core::ffi::c_uchar, *mut core::ffi::c_int, *const core::ffi::c_uchar, *mut core::ffi::c_int, core::ffi::c_int>;
pub type PhpHashUnserializeFuncT<PhpHashcontextObject, Zval, HashSpecResult> = OptRustFn3<*mut PhpHashcontextObject, i64, *const Zval, HashSpecResult>;
pub type PhpHashUpdateFuncT = OptRustFn3<*mut core::ffi::c_void, *const core::ffi::c_uchar, usize, ()>;
pub type RsrcDtorFuncT<ZendResource> = OptRustFn1<*mut ZendResource, ()>;
pub type LexborSerializeCbF<LxbCharT, LxbStatusT> = OptRustFn3<*const LxbCharT, usize, *mut core::ffi::c_void, LxbStatusT>;
pub type SwapFuncT = OptRustFn2<*mut core::ffi::c_void, *mut core::ffi::c_void, ()>;
pub type XmlStructuredErrorFunc<XmlErrorPtr> = OptRustFn2<*mut core::ffi::c_void, XmlErrorPtr, ()>;
pub type OpArrayPersistFuncT<ZendOpArray> = OptRustFn2<*mut ZendOpArray, *mut core::ffi::c_void, usize>;
pub type OpArrayPersistCalcFuncT<ZendOpArray> = OptRustFn1<*mut ZendOpArray, usize>;
pub type OpArrayDtorFuncT<ZendOpArray> = OptRustFn1<*mut ZendOpArray, ()>;
pub type OpArrayCtorFuncT<ZendOpArray> = OptRustFn1<*mut ZendOpArray, ()>;
pub type FcallEndHandlerFuncT<ZendExecuteData> = OptRustFn1<*mut ZendExecuteData, ()>;
pub type FcallBeginHandlerFuncT<ZendExecuteData> = OptRustFn1<*mut ZendExecuteData, ()>;
pub type StatementHandlerFuncT<ZendExecuteData> = OptRustFn1<*mut ZendExecuteData, ()>;
pub type OpArrayHandlerFuncT<ZendOpArray> = OptRustFn1<*mut ZendOpArray, ()>;
pub type MessageHandlerFuncT = OptRustFn2<core::ffi::c_int, *mut core::ffi::c_void, ()>;
pub type DeactivateFuncT = OptRustFn0<()>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type ActivateFuncT = OptRustFn0<()>;
pub type ShutdownFuncT<ZendExtension> = OptRustFn1<*mut ZendExtension, ()>;
pub type StartupFuncT<ZendExtension> = OptRustFn1<*mut ZendExtension, core::ffi::c_int>;
pub type PhpUriPropertyHandlerWrite<Zval> = OptRustFn3<*mut core::ffi::c_void, *mut Zval, *mut Zval, core::ffi::c_int>;
pub type PhpUriPropertyHandlerRead<PhpUriComponentReadMode, Zval> = OptRustFn3<*mut core::ffi::c_void, PhpUriComponentReadMode, *mut Zval, core::ffi::c_int>;
pub type PdoStmtFetchFunc<PdoStmtT, PdoFetchOrientation> = OptRustFn3<*mut PdoStmtT, PdoFetchOrientation, i64, core::ffi::c_int>;
pub type PdoDbhGetDriverMethodsFunc<PdoDbhT, ZendFunctionEntry> = OptRustFn2<*mut PdoDbhT, core::ffi::c_int, *const ZendFunctionEntry>;
pub type PdoDbhQuoteFunc<PdoDbhT, ZendString, PdoParamType> = OptRustFn3<*mut PdoDbhT, *const ZendString, PdoParamType, *mut ZendString>;
pub type PdoDbhPrepareFunc<PdoDbhT, ZendString, PdoStmtT, Zval> = OptRustFn4<*mut PdoDbhT, *mut ZendString, *mut PdoStmtT, *mut Zval, bool>;
pub type ApplyFuncT<Zval> = OptRustFn1<*mut Zval, core::ffi::c_int>;
pub type LxbEncodingDecodeSingleF<LxbEncodingDecodeT, LxbCharT, LxbCodepointT> = OptRustFn3<*mut LxbEncodingDecodeT, *mut *const LxbCharT, *const LxbCharT, LxbCodepointT>;
pub type LxbEncodingEncodeSingleF<LxbEncodingEncodeT, LxbCharT, LxbCodepointT> = OptRustFn4<*mut LxbEncodingEncodeT, *mut *mut LxbCharT, *const LxbCharT, LxbCodepointT, i8>;
pub type LxbEncodingDecodeF<LxbEncodingDecodeT, LxbCharT, LxbStatusT> = OptRustFn3<*mut LxbEncodingDecodeT, *mut *const LxbCharT, *const LxbCharT, LxbStatusT>;
pub type LxbEncodingEncodeF<LxbEncodingEncodeT, LxbCodepointT, LxbStatusT> = OptRustFn3<*mut LxbEncodingEncodeT, *mut *const LxbCodepointT, *const LxbCodepointT, LxbStatusT>;
pub type SortFuncT<CompareFuncT, SwapFuncT> = OptRustFn5<*mut core::ffi::c_void, usize, usize, CompareFuncT, SwapFuncT, ()>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type BucketCompareFuncT<Bucket> = OptRustFn2<*mut Bucket, *mut Bucket, core::ffi::c_int>;
pub type RedisCmdCtxDtor = unsafe extern "C" fn(*mut core::ffi::c_void) -> ();
pub type FailableResultCallback<ZendExecuteData, Zval, RedisSock, RedisCmdCtx> = OptRustFn5<*mut ZendExecuteData, *mut Zval, *mut RedisSock, *mut Zval, RedisCmdCtx, core::ffi::c_int>;
pub type ZendNewInternedStringFuncT<ZendString> = OptRustFn1<*mut ZendString, *mut ZendString>;
pub type XmlInputCloseCallback = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type XmlInputReadCallback = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_char, core::ffi::c_int, core::ffi::c_int>;
pub type ZendWriteFuncT = OptRustFn2<*const core::ffi::c_char, usize, usize>;
pub type PhpdbgCommandHandlerT<PhpdbgParamT> = OptRustFn1<*const PhpdbgParamT, core::ffi::c_int>;
pub type ApcSerializeT<Zval> = OptRustFn4<*mut *mut core::ffi::c_uchar, *mut usize, *const Zval, *mut core::ffi::c_void, core::ffi::c_int>;
pub type ApcUnserializeT<Zval> = OptRustFn4<*mut Zval, *mut core::ffi::c_uchar, usize, *mut core::ffi::c_void, core::ffi::c_int>;
pub type XmlOutputCloseCallback = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type XmlOutputWriteCallback = OptRustFn3<*mut core::ffi::c_void, *const core::ffi::c_char, core::ffi::c_int, core::ffi::c_int>;
pub type ZendEncodingFilter = OptRustFn4<*mut *mut core::ffi::c_uchar, *mut usize, *const core::ffi::c_uchar, usize, usize>;
pub type XmlParserInputDeallocate<XmlChar> = OptRustFn1<*mut XmlChar, ()>;
pub type XmlValidityWarningFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type XmlValidityErrorFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type EndElementNsSAX2Func<XmlChar> = OptRustFn4<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, ()>;
pub type StartElementNsSAX2Func<XmlChar> = OptRustFn9<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, core::ffi::c_int, *mut *const XmlChar, core::ffi::c_int, core::ffi::c_int, *mut *const XmlChar, ()>;
pub type ExternalSubsetSAXFunc<XmlChar> = OptRustFn4<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, ()>;
pub type CdataBlockSAXFunc<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, core::ffi::c_int, ()>;
pub type GetParameterEntitySAXFunc<XmlChar, XmlEntityPtr> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, XmlEntityPtr>;
pub type FatalErrorSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type ErrorSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type WarningSAXFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type CommentSAXFunc<XmlChar> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, ()>;
pub type ProcessingInstructionSAXFunc<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, ()>;
pub type IgnorableWhitespaceSAXFunc<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, core::ffi::c_int, ()>;
pub type CharactersSAXFunc<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, core::ffi::c_int, ()>;
pub type ReferenceSAXFunc<XmlChar> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, ()>;
pub type EndElementSAXFunc<XmlChar> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, ()>;
pub type StartElementSAXFunc<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, *mut *const XmlChar, ()>;
pub type EndDocumentSAXFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type StartDocumentSAXFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type SetDocumentLocatorSAXFunc<XmlSAXLocatorPtr> = OptRustFn2<*mut core::ffi::c_void, XmlSAXLocatorPtr, ()>;
pub type UnparsedEntityDeclSAXFunc<XmlChar> = OptRustFn5<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, *const XmlChar, ()>;
pub type ElementDeclSAXFunc<XmlChar, XmlElementContentPtr> = OptRustFn4<*mut core::ffi::c_void, *const XmlChar, core::ffi::c_int, XmlElementContentPtr, ()>;
pub type AttributeDeclSAXFunc<XmlChar, XmlEnumerationPtr> = OptRustFn7<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, core::ffi::c_int, core::ffi::c_int, *const XmlChar, XmlEnumerationPtr, ()>;
pub type NotationDeclSAXFunc<XmlChar> = OptRustFn4<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, ()>;
pub type EntityDeclSAXFunc<XmlChar> = OptRustFn6<*mut core::ffi::c_void, *const XmlChar, core::ffi::c_int, *const XmlChar, *const XmlChar, *mut XmlChar, ()>;
pub type GetEntitySAXFunc<XmlChar, XmlEntityPtr> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, XmlEntityPtr>;
pub type ResolveEntitySAXFunc<XmlChar, XmlParserInputPtr> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, XmlParserInputPtr>;
pub type HasExternalSubsetSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type HasInternalSubsetSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type IsStandaloneSAXFunc = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type InternalSubsetSAXFunc<XmlChar> = OptRustFn4<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, *const XmlChar, ()>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type LlistApplyFuncT = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type LlistApplyWithArgFuncT = OptRustFn2<*mut core::ffi::c_void, *mut core::ffi::c_void, ()>;
pub type BinaryOpType<Zval> = OptRustFn3<*mut Zval, *mut Zval, *mut Zval, core::ffi::c_int>;
pub type ApcSmaExpungeF<ZendBool> = OptRustFn2<*mut core::ffi::c_void, usize, ZendBool>;
pub type XmlMallocFunc = OptRustFn1<usize, *mut core::ffi::c_void>;
pub type XmlXPathFuncLookupFunc<XmlChar, XmlXPathFunction> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, XmlXPathFunction>;
pub type XmlXPathFunction<XmlXPathParserContextPtr> = OptRustFn2<XmlXPathParserContextPtr, core::ffi::c_int, ()>;
pub type XmlXPathVariableLookupFunc<XmlChar, XmlXPathObjectPtr> = OptRustFn3<*mut core::ffi::c_void, *const XmlChar, *const XmlChar, XmlXPathObjectPtr>;
pub type XmlXPathAxisFunc<XmlXPathParserContextPtr, XmlXPathObjectPtr> = OptRustFn2<XmlXPathParserContextPtr, XmlXPathObjectPtr, XmlXPathObjectPtr>;
pub type XmlXPathConvertFunc<XmlXPathObjectPtr> = OptRustFn2<XmlXPathObjectPtr, core::ffi::c_int, core::ffi::c_int>;
pub type PhpEventBreakLoopCleanup = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type PemPasswordCb = unsafe extern "C" fn(*mut core::ffi::c_char, core::ffi::c_int, core::ffi::c_int, *mut core::ffi::c_void,) -> core::ffi::c_int;
pub type LxbCssStyleSerializeF<LexborSerializeCbF, LxbStatusT> = OptRustFn3<*const core::ffi::c_void, LexborSerializeCbF, *mut core::ffi::c_void, LxbStatusT>;
pub type VerifyPathFunc<CwdState> = OptRustFn1<*const CwdState, core::ffi::c_int>;
pub type ZendAutoGlobalCallback<ZendString> = OptRustFn1<*mut ZendString, bool>;
pub type ComparFnT = OptRustFn2<*const core::ffi::c_void, *const core::ffi::c_void, core::ffi::c_int>;
pub type PhpOutputHandlerContextFuncT<PhpOutputContext> = OptRustFn2<*mut *mut core::ffi::c_void, *mut PhpOutputContext, core::ffi::c_int>;
pub type LexborHashCmpF<LxbCharT> = OptRustFn3<*const LxbCharT, *const LxbCharT, usize, bool>;
pub type LexborHashIdF<LxbCharT> = OptRustFn2<*const LxbCharT, usize, u32>;
pub type LexborHashCopyF<LexborHashT, LexborHashEntryT, LxbCharT, LxbStatusT> = OptRustFn4<*mut LexborHashT, *mut LexborHashEntryT, *const LxbCharT, usize, LxbStatusT>;
pub type LxbCssStyleCreateF<LxbCssMemoryT> = OptRustFn1<*mut LxbCssMemoryT, *mut core::ffi::c_void>;
pub type LxbCssStyleDestroyF<LxbCssMemoryT> = OptRustFn3<*mut LxbCssMemoryT, *mut core::ffi::c_void, bool, *mut core::ffi::c_void>;
pub type PhpStreamTransportFactoryFunc<Timeval, PhpStreamContext, PhpStream> = unsafe extern "C" fn(*const core::ffi::c_char, usize, *const core::ffi::c_char, usize, *const core::ffi::c_char, core::ffi::c_int, core::ffi::c_int, *mut Timeval, *mut PhpStreamContext,) -> *mut PhpStream;
pub type ClusterCb<ZendExecuteData, Zval, RedisCluster, RedisCmdCtx> = OptRustFn4<*mut ZendExecuteData, *mut Zval, *mut RedisCluster, RedisCmdCtx, ()>;
pub type TimelibTzGetWrapper<TimelibTzdb, TimelibTzinfo> = OptRustFn3<*const core::ffi::c_char, *const TimelibTzdb, *mut core::ffi::c_int, *mut TimelibTzinfo>;
pub type XmlGenericErrorFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type PhpOutputHandlerAliasCtorT<PhpOutputHandler> = OptRustFn4<*const core::ffi::c_char, usize, usize, core::ffi::c_int, *mut PhpOutputHandler>;
pub type LxbUnicodeCoHandlerF<LxbUnicodeBufferT> = OptRustFn3<*mut LxbUnicodeBufferT, *mut LxbUnicodeBufferT, *mut LxbUnicodeBufferT, ()>;
pub type LxbUnicodeDeHandlerF<LxbUnicodeNormalizerT, LxbCodepointT, LxbUnicodeBufferT> = OptRustFn4<*mut LxbUnicodeNormalizerT, LxbCodepointT, *mut *mut LxbUnicodeBufferT, *mut *const LxbUnicodeBufferT, *mut LxbUnicodeBufferT>;
pub type ZendEncodingFetcher<ZendEncoding> = OptRustFn1<*const core::ffi::c_char, *const ZendEncoding>;
pub type ZendEncodingNameGetter<ZendEncoding> = OptRustFn1<*const ZendEncoding, *const core::ffi::c_char>;
pub type ZendEncodingLexerCompatibilityChecker<ZendEncoding> = OptRustFn1<*const ZendEncoding, bool>;
pub type ZendEncodingDetector<ZendEncoding> = OptRustFn4<*const core::ffi::c_uchar, usize, *mut *const ZendEncoding, usize, *const ZendEncoding>;
pub type ZendEncodingConverter<ZendEncoding> = OptRustFn6<*mut *mut core::ffi::c_uchar, *mut usize, *const core::ffi::c_uchar, usize, *const ZendEncoding, *const ZendEncoding, usize>;
pub type ZendEncodingListParser<ZendEncoding> = OptRustFn5<*const core::ffi::c_char, usize, *mut *mut *const ZendEncoding, *mut usize, bool, core::ffi::c_int>;
pub type ZendEncodingInternalEncodingGetter<ZendEncoding> = OptRustFn0<*const ZendEncoding>;
pub type ZendEncodingInternalEncodingSetter<ZendEncoding> = OptRustFn1<*const ZendEncoding, core::ffi::c_int>;
pub type CreateSegmentsT<ZendSharedSegment> = OptRustFn4<usize, *mut *mut *mut ZendSharedSegment, *mut core::ffi::c_int, *mut *const core::ffi::c_char, core::ffi::c_int>;
pub type DetachSegmentT<ZendSharedSegment> = OptRustFn1<*mut ZendSharedSegment, core::ffi::c_int>;
pub type ZendObserverFcallBeginHandler<ZendExecuteData> = OptRustFn1<*mut ZendExecuteData, ()>;
pub type ZendObserverFiberSwitchHandler<ZendFiberContext> = OptRustFn2<*mut ZendFiberContext, *mut ZendFiberContext, ()>;
pub type UnaryOpType<Zval> = OptRustFn2<*mut Zval, *mut Zval, core::ffi::c_int>;
pub type ApcSmaMallocInitF = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type PhpLibxmlExportNode<Zval> = OptRustFn1<*mut Zval, *mut core::ffi::c_void>;
pub type PhpDomXpathCallbacksProxyFactory<XmlNodePtr, Zval, DomObject, XmlXPathParserContextPtr> = OptRustFn4<XmlNodePtr, *mut Zval, *mut DomObject, XmlXPathParserContextPtr, ()>;
pub type PhpDomXpathCallbacksRegisterFuncCtx<ZendString> = OptRustFn3<*mut core::ffi::c_void, *const ZendString, *const ZendString, ()>;
pub type PhpOutputHandlerConflictCheckT = OptRustFn2<*const core::ffi::c_char, usize, core::ffi::c_int>;
pub type ZendStringInitExistingInternedFuncT<ZendString> = OptRustFn3<*const core::ffi::c_char, usize, bool, *mut ZendString>;
pub type ZifHandler<ZendExecuteData, Zval> = Option<unsafe fn(*mut ZendExecuteData, *mut Zval)>;
pub type LxbDomNodeSimpleWalkerF<LxbDomNodeT, LexborActionT> = OptRustFn2<*mut LxbDomNodeT, *mut core::ffi::c_void, LexborActionT>;

/// Fn-typedef nominal cluster (round 109): duplicated
/// callback typedefs, anchored types as parameters.
pub type LexborSerializeCbCpF<LxbCodepointT, LxbStatusT> = OptRustFn3<*const LxbCodepointT, usize, *mut core::ffi::c_void, LxbStatusT>;
pub type PsFieldFetchFunc<Zval, MYSQLNDFIELD> = OptRustFn4<*mut Zval, *const MYSQLNDFIELD, core::ffi::c_uint, *mut *const core::ffi::c_uchar, ()>;
pub type OPENSSLSkFreefunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type Sqlite3DestructorType = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type SplForeignCloneT<SplFilesystemObject> = OptRustFn2<*mut SplFilesystemObject, *mut SplFilesystemObject, ()>;
pub type SplForeignDtorT<SplFilesystemObject> = OptRustFn1<*mut SplFilesystemObject, ()>;
pub type RedisKwCmdCb<ZendExecuteData, Zval, RedisSock, RedisCmd> = unsafe extern "C" fn(*mut ZendExecuteData, *mut Zval, *mut RedisSock, *const core::ffi::c_char, usize,) -> *mut RedisCmd;
pub type ZendObserverFcallEndHandler<ZendExecuteData, Zval> = OptRustFn2<*mut ZendExecuteData, *mut Zval, ()>;
pub type ZendObserverFcallInit<ZendExecuteData, ZendObserverFcallHandlers> = OptRustFn1<*mut ZendExecuteData, ZendObserverFcallHandlers>;
pub type ZendAstProcessT<ZendAst> = OptRustFn1<*mut ZendAst, ()>;
pub type ApcSmaMoveF<ZendBool> = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void, ZendBool>;
pub type ApcCacheAtomicUpdaterT<ApcCacheT, ZendBool> = OptRustFn3<*mut ApcCacheT, *mut i64, *mut core::ffi::c_void, ZendBool>;
pub type LxbSelectorsCbF<XmlNode, LxbCssSelectorSpecificityT, LxbStatusT> = OptRustFn3<*const XmlNode, LxbCssSelectorSpecificityT, *mut core::ffi::c_void, LxbStatusT>;
pub type LxbSelectorsStateCbF<LxbSelectorsT, LxbSelectorsEntryT> = OptRustFn2<*mut LxbSelectorsT, *mut LxbSelectorsEntryT, *mut LxbSelectorsEntryT>;
pub type XmlRelaxNGValidityErrorFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type XmlRelaxNGValidityWarningFunc = Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_char, ...) -> ()>;
pub type XmlHashScanner<XmlChar> = OptRustFn3<*mut core::ffi::c_void, *mut core::ffi::c_void, *const XmlChar, ()>;
pub type LexborLibxml2BridgeTokenizerErrorReporter<LxbHtmlTokenizerErrorT> = OptRustFn3<*mut core::ffi::c_void, *mut LxbHtmlTokenizerErrorT, usize, ()>;
pub type LexborLibxml2BridgeTreeErrorReporter<LxbHtmlTreeErrorT> = OptRustFn5<*mut core::ffi::c_void, *mut LxbHtmlTreeErrorT, usize, usize, usize, ()>;
pub type SSLVerifyCb<X509STORECTX> = OptRustFn2<core::ffi::c_int, *mut X509STORECTX, core::ffi::c_int>;
pub type CRYPTOEXNew<CRYPTOEXDATA> = unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut CRYPTOEXDATA, core::ffi::c_int, core::ffi::c_long, *mut core::ffi::c_void,) -> ();
pub type CRYPTOEXFree<CRYPTOEXDATA> = unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut CRYPTOEXDATA, core::ffi::c_int, core::ffi::c_long, *mut core::ffi::c_void,) -> ();
pub type CRYPTOEXDup<CRYPTOEXDATA> = unsafe extern "C" fn(*mut CRYPTOEXDATA, *const CRYPTOEXDATA, *mut *mut core::ffi::c_void, core::ffi::c_int, core::ffi::c_long, *mut core::ffi::c_void,) -> core::ffi::c_int;
pub type PhpEventPropGetPtrPtrT<Zval> = OptRustFn1<*mut core::ffi::c_void, *mut Zval>;
pub type PhpEventPropWriteT<Zval> = OptRustFn2<*mut core::ffi::c_void, *mut Zval, core::ffi::c_int>;
pub type PhpEventPropReadT<Zval> = OptRustFn2<*mut core::ffi::c_void, *mut Zval, *mut Zval>;
pub type LlistCompareFuncT<ZendLlistElement> = OptRustFn2<*mut *const ZendLlistElement, *mut *const ZendLlistElement, core::ffi::c_int>;
pub type FcgiApplyFunc = OptRustFn5<*const core::ffi::c_char, core::ffi::c_uint, *mut core::ffi::c_char, core::ffi::c_uint, *mut core::ffi::c_void, ()>;
pub type ApcRegisterSerializerT<ApcSerializeT, ApcUnserializeT> = OptRustFn4<*const core::ffi::c_char, ApcSerializeT, ApcUnserializeT, *mut core::ffi::c_void, core::ffi::c_int>;
pub type MagickProgressMonitor<MagickOffsetType, MagickSizeType, MagickBooleanType> = OptRustFn4<*const core::ffi::c_char, MagickOffsetType, MagickSizeType, *mut core::ffi::c_void, MagickBooleanType>;
pub type StreamHandler<Image> = OptRustFn3<*const Image, *const core::ffi::c_void, usize, usize>;
pub type CollatorCompareFuncT<Zval> = OptRustFn3<*mut Zval, *mut Zval, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncObjectEndT<PhpJsonParser, Zval> = OptRustFn2<*mut PhpJsonParser, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncObjectStartT<PhpJsonParser> = OptRustFn1<*mut PhpJsonParser, core::ffi::c_int>;
pub type PhpJsonParserFuncObjectUpdateT<PhpJsonParser, Zval, ZendString> = OptRustFn4<*mut PhpJsonParser, *mut Zval, *mut ZendString, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncObjectCreateT<PhpJsonParser, Zval> = OptRustFn2<*mut PhpJsonParser, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncArrayEndT<PhpJsonParser, Zval> = OptRustFn2<*mut PhpJsonParser, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncArrayStartT<PhpJsonParser> = OptRustFn1<*mut PhpJsonParser, core::ffi::c_int>;
pub type PhpJsonParserFuncArrayAppendT<PhpJsonParser, Zval> = OptRustFn3<*mut PhpJsonParser, *mut Zval, *mut Zval, core::ffi::c_int>;
pub type PhpJsonParserFuncArrayCreateT<PhpJsonParser, Zval> = OptRustFn2<*mut PhpJsonParser, *mut Zval, core::ffi::c_int>;
pub type LexborCallbackF<LxbCharT, LxbStatusT> = OptRustFn3<*const LxbCharT, usize, *mut core::ffi::c_void, LxbStatusT>;
pub type LexborMemoryMallocF = OptRustFn1<usize, *mut core::ffi::c_void>;
pub type LexborMemoryReallocF = OptRustFn2<*mut core::ffi::c_void, usize, *mut core::ffi::c_void>;
pub type LexborMemoryCallocF = OptRustFn2<usize, usize, *mut core::ffi::c_void>;
pub type LexborMemoryFreeF = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type LxbPunycodeEncodeCbF<LxbCharT, LxbStatusT> = OptRustFn4<*const LxbCharT, usize, *mut core::ffi::c_void, bool, LxbStatusT>;
pub type PhpImageGetInfo<PhpStream, PhpGfxinfo> = OptRustFn1<*mut PhpStream, *mut PhpGfxinfo>;
pub type PhpImageIdentify<PhpStream> = OptRustFn1<*mut PhpStream, core::ffi::c_int>;
pub type PhpOutputHandlerFuncT = OptRustFn5<*mut core::ffi::c_char, usize, *mut *mut core::ffi::c_char, *mut usize, core::ffi::c_int, ()>;
pub type PhpRfc1867EncodingTranslationT = OptRustFn0<core::ffi::c_int>;
pub type PhpRfc1867GetDetectOrderT<ZendEncoding> = OptRustFn2<*mut *mut *const ZendEncoding, *mut usize, ()>;
pub type PhpRfc1867SetInputEncodingT<ZendEncoding> = OptRustFn1<*const ZendEncoding, ()>;
pub type PhpRfc1867GetwordT<ZendEncoding> = OptRustFn3<*const ZendEncoding, *mut *mut core::ffi::c_char, core::ffi::c_char, *mut core::ffi::c_char>;
pub type PhpRfc1867GetwordConfT<ZendEncoding> = OptRustFn2<*const ZendEncoding, *mut core::ffi::c_char, *mut core::ffi::c_char>;
pub type PhpRfc1867BasenameT<ZendEncoding> = OptRustFn2<*const ZendEncoding, *mut core::ffi::c_char, *mut core::ffi::c_char>;
pub type BlacklistApplyFuncArgT<ZendBlacklistEntry, Zval> = OptRustFn2<*mut ZendBlacklistEntry, *mut Zval, core::ffi::c_int>;
pub type SkX509Freefunc<X509> = OptRustFn1<*mut X509, ()>;
pub type X509V3EXTR2I<V3ExtMethod, V3ExtCtx> = OptRustFn3<*const V3ExtMethod, *mut V3ExtCtx, *const core::ffi::c_char, *mut core::ffi::c_void>;
pub type X509V3EXTI2R<V3ExtMethod, BIO> = OptRustFn4<*const V3ExtMethod, *mut core::ffi::c_void, *mut BIO, core::ffi::c_int, core::ffi::c_int>;
pub type X509V3EXTV2I<V3ExtMethod, V3ExtCtx, StackStCONFVALUE> = OptRustFn3<*const V3ExtMethod, *mut V3ExtCtx, *mut StackStCONFVALUE, *mut core::ffi::c_void>;
pub type X509V3EXTI2V<V3ExtMethod, StackStCONFVALUE> = OptRustFn3<*const V3ExtMethod, *mut core::ffi::c_void, *mut StackStCONFVALUE, *mut StackStCONFVALUE>;
pub type X509V3EXTS2I<V3ExtMethod, V3ExtCtx> = OptRustFn3<*const V3ExtMethod, *mut V3ExtCtx, *const core::ffi::c_char, *mut core::ffi::c_void>;
pub type X509V3EXTI2S<V3ExtMethod> = OptRustFn2<*const V3ExtMethod, *mut core::ffi::c_void, *mut core::ffi::c_char>;
pub type X509V3EXTI2D = OptRustFn2<*const core::ffi::c_void, *mut *mut core::ffi::c_uchar, core::ffi::c_int>;
pub type X509V3EXTD2I = OptRustFn3<*mut core::ffi::c_void, *mut *const core::ffi::c_uchar, core::ffi::c_long, *mut core::ffi::c_void>;
pub type X509V3EXTFREE = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type X509V3EXTNEW = OptRustFn0<*mut core::ffi::c_void>;
pub type ASN1ITEMEXP<ASN1ITEM> = unsafe extern "C" fn() -> *const ASN1ITEM;
pub type SkGENERALNAMEFreefunc<GENERALNAME> = OptRustFn1<*mut GENERALNAME, ()>;
pub type Sigfunc<SiginfoT> = unsafe extern "C" fn(core::ffi::c_int, *mut SiginfoT, *mut core::ffi::c_void,) -> ();
pub type EHANDLEFUNC<DBPROCESS> = OptRustFn6<*mut DBPROCESS, core::ffi::c_int, core::ffi::c_int, core::ffi::c_int, *mut core::ffi::c_char, *mut core::ffi::c_char, core::ffi::c_int>;
pub type MHANDLEFUNC<DBPROCESS, DBINT> = OptRustFn8<*mut DBPROCESS, DBINT, core::ffi::c_int, core::ffi::c_int, *mut core::ffi::c_char, *mut core::ffi::c_char, *mut core::ffi::c_char, core::ffi::c_int, core::ffi::c_int>;
pub type PQnoticeProcessor = OptRustFn2<*mut core::ffi::c_void, *const core::ffi::c_char, ()>;
pub type PdoSqliteCreateCollationCallback = unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int, *const core::ffi::c_void, core::ffi::c_int, *const core::ffi::c_void,) -> core::ffi::c_int;
pub type PhpdbgParseVarFunc<HashTable, Zval> = OptRustFn6<*mut core::ffi::c_char, usize, *mut core::ffi::c_char, usize, *mut HashTable, *mut Zval, core::ffi::c_int>;
pub type ZendMmChunkExtendT<ZendMmStorage> = OptRustFn4<*mut ZendMmStorage, *mut core::ffi::c_void, usize, usize, bool>;
pub type ZendMmChunkTruncateT<ZendMmStorage> = OptRustFn4<*mut ZendMmStorage, *mut core::ffi::c_void, usize, usize, bool>;
pub type ZendMmChunkFreeT<ZendMmStorage> = OptRustFn3<*mut ZendMmStorage, *mut core::ffi::c_void, usize, ()>;
pub type ZendMmChunkAllocT<ZendMmStorage> = OptRustFn3<*mut ZendMmStorage, usize, usize, *mut core::ffi::c_void>;
pub type PhpdbgParseVarWithArgFunc<HashTable, Zval> = OptRustFn7<*mut core::ffi::c_char, usize, *mut core::ffi::c_char, usize, *mut HashTable, *mut Zval, *mut core::ffi::c_void, core::ffi::c_int>;
pub type RlCompletionFuncT = unsafe extern "C" fn(*const core::ffi::c_char, core::ffi::c_int, core::ffi::c_int,) -> *mut *mut core::ffi::c_char;
pub type RlCompentryFuncT = unsafe extern "C" fn(*const core::ffi::c_char, core::ffi::c_int,) -> *mut core::ffi::c_char;
pub type SuccessCallback<RedisSock> = OptRustFn1<*mut RedisSock, ()>;
pub type RedisCmdCb<ZendExecuteData, Zval, RedisSock, RedisCmd> = unsafe extern "C" fn(*mut ZendExecuteData, *mut Zval, *mut RedisSock,) -> *mut RedisCmd;
pub type FromZvalWriteField<Zval, SerContext> = unsafe extern "C" fn(*const Zval, *mut core::ffi::c_char, *mut SerContext,) -> ();
pub type ToZvalReadField<Zval, ResContext> = unsafe extern "C" fn(*const core::ffi::c_char, *mut Zval, *mut ResContext,) -> ();
pub type CalculateReqSpace<Zval, SerContext> = unsafe extern "C" fn(*const Zval, *mut SerContext,) -> usize;
pub type ReadStreamT = OptRustFn2<*mut core::ffi::c_void, usize, *const u8>;
pub type SkipStreamT = OptRustFn2<*mut core::ffi::c_void, usize, ()>;
pub type ApplyFuncArgsT<Zval, ZendHashKey> = Option<unsafe extern "C" fn(*mut Zval, core::ffi::c_int, ::core::ffi::VaList, *mut ZendHashKey,) -> core::ffi::c_int>;
pub type XMLEndNamespaceDeclHandler<XMLChar> = OptRustFn2<*mut core::ffi::c_void, *const XMLChar, ()>;
pub type XMLStartNamespaceDeclHandler<XMLChar> = OptRustFn3<*mut core::ffi::c_void, *const XMLChar, *const XMLChar, ()>;
pub type XMLExternalEntityRefHandler<XMLParser, XMLChar> = OptRustFn5<XMLParser, *const XMLChar, *const XMLChar, *const XMLChar, *const XMLChar, core::ffi::c_int>;
pub type XMLNotationDeclHandler<XMLChar> = OptRustFn5<*mut core::ffi::c_void, *const XMLChar, *const XMLChar, *const XMLChar, *const XMLChar, ()>;
pub type XMLUnparsedEntityDeclHandler<XMLChar> = OptRustFn6<*mut core::ffi::c_void, *const XMLChar, *const XMLChar, *const XMLChar, *const XMLChar, *const XMLChar, ()>;
pub type XMLDefaultHandler<XMLChar> = OptRustFn3<*mut core::ffi::c_void, *const XMLChar, core::ffi::c_int, ()>;
pub type XMLCommentHandler<XMLChar> = OptRustFn2<*mut core::ffi::c_void, *const XMLChar, ()>;
pub type XMLProcessingInstructionHandler<XMLChar> = OptRustFn3<*mut core::ffi::c_void, *const XMLChar, *const XMLChar, ()>;
pub type XMLCharacterDataHandler<XMLChar> = OptRustFn3<*mut core::ffi::c_void, *const XMLChar, core::ffi::c_int, ()>;
pub type XMLEndElementHandler<XMLChar> = OptRustFn2<*mut core::ffi::c_void, *const XMLChar, ()>;
pub type XMLStartElementHandler<XMLChar> = OptRustFn3<*mut core::ffi::c_void, *const XMLChar, *mut *const XMLChar, ()>;
pub type XsltElemPreCompDeallocator<XsltElemPreCompPtr> = OptRustFn1<XsltElemPreCompPtr, ()>;
pub type XsltTransformFunction<XsltTransformContextPtr, XmlNodePtr, XsltElemPreCompPtr> = OptRustFn4<XsltTransformContextPtr, XmlNodePtr, XmlNodePtr, XsltElemPreCompPtr, ()>;
pub type XsltGenSortKeyFunc<XmlChar> = OptRustFn2<*mut core::ffi::c_void, *const XmlChar, *mut XmlChar>;
pub type XsltFreeLocaleFunc = OptRustFn1<*mut core::ffi::c_void, ()>;
pub type XsltNewLocaleFunc<XmlChar> = OptRustFn2<*const XmlChar, core::ffi::c_int, *mut core::ffi::c_void>;
pub type XsltSortFunc<XsltTransformContextPtr, XmlNodePtr> = OptRustFn3<XsltTransformContextPtr, *mut XmlNodePtr, core::ffi::c_int, ()>;
pub type ZendObserverClassLinkedCb<ZendClassEntry, ZendString> = OptRustFn2<*mut ZendClassEntry, *mut ZendString, ()>;
pub type ZendObserverFunctionDeclaredCb<ZendOpArray, ZendString> = OptRustFn2<*mut ZendOpArray, *mut ZendString, ()>;
pub type ZendObserverFiberDestroyHandler<ZendFiberContext> = OptRustFn1<*mut ZendFiberContext, ()>;
pub type ZendObserverFiberInitHandler<ZendFiberContext> = OptRustFn1<*mut ZendFiberContext, ()>;
pub type ZendOptimizerPassT<ZendScript> = OptRustFn2<*mut ZendScript, *mut core::ffi::c_void, ()>;
pub type AllocFunc<Voidpf, UInt> = OptRustFn3<Voidpf, UInt, UInt, Voidpf>;
pub type FreeFunc<Voidpf> = OptRustFn2<Voidpf, Voidpf, ()>;
pub type ZendAstApplyFunc<ZendAst> = OptRustFn2<*mut *mut ZendAst, *mut core::ffi::c_void, ()>;
pub type ZendOpArrayFuncT<ZendOpArray> = OptRustFn2<*mut ZendOpArray, *mut core::ffi::c_void, ()>;
pub type LlistApplyWithArgsFuncT = Option<unsafe extern "C" fn(*mut core::ffi::c_void, core::ffi::c_int, ::core::ffi::VaList) -> ()>;
pub type ZendNeedsLiveRangeCb<ZendOpArray, ZendOp> = OptRustFn2<*mut ZendOpArray, *mut ZendOp, bool>;

/// Nominal _mbfl_convert_filter (round 160): breaks the alias cycle
/// filter -> encoding -> vtbl -> filter, which only passes through
/// pointers and fn pointers, by making the filter node a real struct.
#[repr(C)]
pub struct NominalMbflConvertFilter<NoEnc, ToWchar, FromWchar, Check, Cut> {
    pub filter_dtor: OptRustFn1<*mut Self, ()>,
    pub filter_copy: OptRustFn2<*mut Self, *mut Self, ()>,
    pub filter_function: OptRustFn2<core::ffi::c_int, *mut Self, core::ffi::c_int>,
    pub filter_flush: FilterFlushT<Self>,
    pub output_function: OutputFunctionT,
    pub flush_function: FlushFunctionT,
    pub data: *mut core::ffi::c_void,
    pub status: core::ffi::c_int,
    pub cache: core::ffi::c_int,
    pub from: *const MbflEncoding<NoEnc, MbflConvertVtbl<NoEnc, Self>, ToWchar, FromWchar, Check, Cut>,
    pub to: *const MbflEncoding<NoEnc, MbflConvertVtbl<NoEnc, Self>, ToWchar, FromWchar, Check, Cut>,
    pub illegal_mode: core::ffi::c_int,
    pub illegal_substchar: u32,
    pub num_illegalchar: usize,
    pub opaque: *mut core::ffi::c_void,
}
impl<NoEnc, ToWchar, FromWchar, Check, Cut> Copy
    for NominalMbflConvertFilter<NoEnc, ToWchar, FromWchar, Check, Cut>
{
}
impl<NoEnc, ToWchar, FromWchar, Check, Cut> Clone
    for NominalMbflConvertFilter<NoEnc, ToWchar, FromWchar, Check, Cut>
{
    fn clone(&self) -> Self {
        *self
    }
}
const _: () = assert!(core::mem::size_of::<NominalMbflConvertFilter<core::ffi::c_int, MbToWcharFn, MbFromWcharFn<MbConvertBuf<ZendString>>, MbCheckFn, MbCutFn<ZendString>>>() == 104);

/// Nominal php_dom_obj_map_handler (round 160): breaks the alias cycle
/// handler -> dom_nnodemap_object -> handler (pointer/fn-pointer only).
#[repr(C)]
pub struct NominalPhpDomObjMapHandler<Str, Zv, Un, DomObject, CacheTag, Dict, XmlNodePtr, Iter> {
    pub length: OptRustFn1<*mut DomNnodemapObject<Un, DomObject, CacheTag, Dict, Self>, i64>,
    pub get_item: OptRustFn3<*mut DomNnodemapObject<Un, DomObject, CacheTag, Dict, Self>, i64, *mut Zv, ()>,
    pub get_ns_named_item: OptRustFn3<*mut DomNnodemapObject<Un, DomObject, CacheTag, Dict, Self>, *const Str, *const core::ffi::c_char, XmlNodePtr>,
    pub has_ns_named_item: OptRustFn3<*mut DomNnodemapObject<Un, DomObject, CacheTag, Dict, Self>, *const Str, *const core::ffi::c_char, bool>,
    pub collection_named_item_iter: OptRustFn2<*mut DomNnodemapObject<Un, DomObject, CacheTag, Dict, Self>, *mut Iter, ()>,
    pub use_cache: bool,
    pub nameless: bool,
}
impl<Str, Zv, Un, DomObject, CacheTag, Dict, XmlNodePtr, Iter> Copy
    for NominalPhpDomObjMapHandler<Str, Zv, Un, DomObject, CacheTag, Dict, XmlNodePtr, Iter>
{
}
impl<Str, Zv, Un, DomObject, CacheTag, Dict, XmlNodePtr, Iter> Clone
    for NominalPhpDomObjMapHandler<Str, Zv, Un, DomObject, CacheTag, Dict, XmlNodePtr, Iter>
{
    fn clone(&self) -> Self {
        *self
    }
}
const _: () = assert!(core::mem::size_of::<NominalPhpDomObjMapHandler<ZendString, NominalZval, u64, u64, u64, *mut core::ffi::c_void, *mut core::ffi::c_void, u64>>() == 48);

/// Nominal RedisSock (round 161): breaks RedisSock->fold_item->
/// FailableResultCallback<RedisSock> alias cycle via Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalRedisSock<Str, Hash, Stream, Exec, Zval, Ctx> {
    pub type_0: core::ffi::c_uint,
    pub stream: *mut Stream,
    pub host: *mut Str,
    pub port: core::ffi::c_int,
    pub user: *mut Str,
    pub pass: *mut Str,
    pub context: *mut Hash,
    pub timeout: core::ffi::c_double,
    pub read_timeout: core::ffi::c_double,
    pub retry_interval: core::ffi::c_long,
    pub max_retries: core::ffi::c_int,
    pub backoff: Redisbackoff,
    pub status: core::ffi::c_int,
    pub persistent: bool,
    pub watching: bool,
    pub persistent_id: *mut Str,
    pub subs: [*mut Hash; 3],
    pub serializer: core::ffi::c_uint,
    pub pack_ignore_numbers: bool,
    pub compression: core::ffi::c_int,
    pub compression_level: core::ffi::c_int,
    pub dbNumber: core::ffi::c_long,
    pub prefix: *mut Str,
    pub hello: Redishello<Str>,
    pub mode: core::ffi::c_short,
    pub reply_callback: *mut FoldItem<FailableResultCallback<Exec, Zval, Self, Ctx>, Ctx>,
    pub reply_callback_count: usize,
    pub reply_callback_capacity: usize,
    pub pipeline_cmd: SmartString,
    pub err: *mut Str,
    pub scan: core::ffi::c_int,
    pub readonly: bool,
    pub reply_literal: bool,
    pub null_mbulk_as_null: bool,
    pub tcp_keepalive: bool,
    pub txBytes: usize,
    pub rxBytes: usize,
    pub flags: u8,
}
/// Nominal dba_info (round 161): breaks dba_info->dba_handler<dba_info> cycle.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalDbaInfo<Str, Stream, Result> {
    pub dbf: *mut core::ffi::c_void,
    pub path: *mut Str,
    pub mode: core::ffi::c_uint,
    pub fp: *mut Stream,
    pub fd: core::ffi::c_int,
    pub file_permission: core::ffi::c_int,
    pub map_size: i64,
    pub driver_flags: i64,
    pub flags: core::ffi::c_int,
    pub hnd: *const DbaHandler<Str, Self, Result>,
    pub lock: DbaLock<Stream>,
}
/// Nominal UriMemoryManagerStruct (round 161): fn fields take Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalUriMemoryManager {
    pub malloc: UriFuncMalloc<Self>,
    pub calloc: UriFuncCalloc<Self>,
    pub realloc: UriFuncRealloc<Self>,
    pub reallocarray: UriFuncReallocarray<Self>,
    pub free: UriFuncFree<Self>,
    pub userData: *mut core::ffi::c_void,
}
/// Nominal _php_hashcontext_object (round 161): serialize fn takes Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalPhpHashcontextObject<Hash, Zval, Spec> {
    pub ops: *const PhpHashOps<PhpHashInitFuncT<Hash>, PhpHashUpdateFuncT, PhpHashFinalFuncT, PhpHashCopyFuncT, PhpHashSerializeFuncT<Self, Zval, Spec>, PhpHashUnserializeFuncT<Self, Zval, Spec>>,
    pub context: *mut core::ffi::c_void,
    pub options: i64,
    pub key: *mut core::ffi::c_uchar,
    pub std: NominalObject,
}

/// Nominal phpdbg watch collision (round 161): breaks watchpoint<->collision alias cycle.
#[repr(C)]
pub struct NominalPhpdbgWatchCollision<U34, U33, Hash, Watchtype, Ref> {
    pub ref_0: PhpdbgWatchpoint<U34, U33, Hash, Watchtype, Ref, Self>,
    pub reference: PhpdbgWatchpoint<U34, U33, Hash, Watchtype, Ref, Self>,
    pub parents: Hash,
}

impl<U34: Copy, U33: Copy, Hash: Copy, Watchtype: Copy, Ref: Copy> Copy for NominalPhpdbgWatchCollision<U34, U33, Hash, Watchtype, Ref> {}
impl<U34: Copy, U33: Copy, Hash: Copy, Watchtype: Copy, Ref: Copy> Clone for NominalPhpdbgWatchCollision<U34, U33, Hash, Watchtype, Ref> {
    fn clone(&self) -> Self { *self }
}

/// Nominal redis cluster fold item (round 161): breaks cluster<->fold alias cycle.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalClusterFoldItem<Str, Zv, Hash, Sock, Node, Reply, Redir, Obj, Exec, Ctx> {
    pub callback: ClusterCb<Exec, Zv, Rediscluster<Str, Zv, Hash, Sock, Node, Self, Reply, Redir, Obj>, Ctx>,
    pub slot: ::core::ffi::c_ushort,
    pub ctx: Ctx,
    pub next: *mut Self,
    pub flags: u8,
}

/// Nominal _zend_fiber_context (round 162): cleanup fn takes Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalZendFiberContext<Stack, Zval, Exec> {
    pub handle: *mut core::ffi::c_void,
    pub kind: *mut core::ffi::c_void,
    pub function: ZendFiberCoroutine<ZendFiberTransfer<Zval, Self>>,
    pub cleanup: ZendFiberClean<Self>,
    pub stack: *mut Stack,
    pub status: core::ffi::c_uint,
    pub top_observed_frame: *mut Exec,
    pub reserved: [*mut core::ffi::c_void; 6],
}
/// Nominal _zend_extension (round 162): startup/shutdown fns take Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalZendExtension<Exec, OpArray> {
    pub name: *const core::ffi::c_char,
    pub version: *const core::ffi::c_char,
    pub author: *const core::ffi::c_char,
    pub URL: *const core::ffi::c_char,
    pub copyright: *const core::ffi::c_char,
    pub startup: StartupFuncT<Self>,
    pub shutdown: ShutdownFuncT<Self>,
    pub activate: ActivateFuncT,
    pub deactivate: ActivateFuncT,
    pub message_handler: MessageHandlerFuncT,
    pub op_array_handler: OpArrayHandlerFuncT<OpArray>,
    pub statement_handler: StatementHandlerFuncT<Exec>,
    pub fcall_begin_handler: FcallBeginHandlerFuncT<Exec>,
    pub fcall_end_handler: FcallBeginHandlerFuncT<Exec>,
    pub op_array_ctor: OpArrayCtorFuncT<OpArray>,
    pub op_array_dtor: OpArrayCtorFuncT<OpArray>,
    pub api_no_check: OptRustFn1<core::ffi::c_int, core::ffi::c_int>,
    pub build_id_check: OptRustFn1<*const core::ffi::c_char, core::ffi::c_int>,
    pub op_array_persist_calc: OpArrayPersistCalcFuncT<OpArray>,
    pub op_array_persist: OpArrayPersistFuncT<OpArray>,
    pub reserved5: *mut core::ffi::c_void,
    pub reserved6: *mut core::ffi::c_void,
    pub reserved7: *mut core::ffi::c_void,
    pub reserved8: *mut core::ffi::c_void,
    pub handle: *mut core::ffi::c_void,
    pub resource_number: core::ffi::c_int,
}

/// Nominal _pdo_dbh_t (round 162): methods/driver constructed with Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalPdoDbh<Hash, ClassEntry, Zval, Object, Str, Scanner, Column, Fetch> {
    pub methods: *const PdoDbhMethods<PdoDbhCloseFunc<Self>, PdoDbhPrepareFunc<Self, Str, NominalPdoStmt<Hash, Column, Fetch, Object, Self, Str, Zval>, Zval>, PdoDbhDoFunc<Self, Str>, PdoDbhQuoteFunc<Self, Str, core::ffi::c_uint>, PdoDbhTxnFunc<Self>, PdoDbhSetAttrFunc<Self, Zval>, PdoDbhLastIdFunc<Self, Str>, PdoDbhFetchErrorFunc<Self, NominalPdoStmt<Hash, Column, Fetch, Object, Self, Str, Zval>, Zval>, PdoDbhGetAttrFunc<Self, Zval>, PdoDbhCheckLivenessFunc<Self>, PdoDbhGetDriverMethodsFunc<Self, NominalFunctionEntry>, PdoDbhRequestShutdown<Self>, PdoDbhGetGcFunc<Self, ZendGetGcBuffer<Zval>>, PdoDbhSqlScanner<Scanner>>,
    pub driver_data: *mut core::ffi::c_void,
    pub username: *mut core::ffi::c_char,
    pub password: *mut core::ffi::c_char,
    pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: u8,
    pub error_mode: u8,
    pub oracle_nulls: u8,
    pub native_case: u8,
    pub desired_case: u8,
    pub max_escaped_char_length: u8,
    pub data_source: *const core::ffi::c_char,
    pub data_source_len: usize,
    pub error_code: [core::ffi::c_char; 6],
    pub default_fetch_type: u16,
    pub persistent_id: *const core::ffi::c_char,
    pub persistent_id_len: usize,
    pub refcount: u32,
    pub cls_methods: [*mut Hash; 2],
    pub driver: *mut PdoDriver<Zval, Self>,
    pub def_stmt_ce: *mut ClassEntry,
    pub def_stmt_ctor_args: Zval,
    pub query_stmt: *mut NominalPdoStmt<Hash, Column, Fetch, Object, Self, Str, Zval>,
    pub query_stmt_obj: *mut Object,
}
/// Nominal _pdo_stmt_t (round 162): methods constructed with Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalPdoStmt<Hash, Column, Fetch, Object, Dbh, Str, Zval> {
    pub methods: *const PdoStmtMethods<PdoStmtDtorFunc<Self>, PdoStmtExecuteFunc<Self>, PdoStmtFetchFunc<Self, core::ffi::c_uint>, PdoStmtDescribeColFunc<Self>, PdoStmtGetColDataFunc<Self, Zval, core::ffi::c_uint>, PdoStmtParamHookFunc<Self, PdoBoundParamData<Str, Zval, Self, core::ffi::c_uint>, core::ffi::c_uint>, PdoStmtSetAttrFunc<Self, Zval>, PdoStmtGetAttrFunc<Self, Zval>, PdoStmtGetColumnMetaFunc<Self, Zval>, PdoStmtNextRowsetFunc<Self>, PdoStmtCursorCloserFunc<Self>>,
    pub driver_data: *mut core::ffi::c_void,
    pub error_code: [core::ffi::c_char; 6],
    pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut Hash,
    pub bound_param_map: *mut Hash,
    pub bound_columns: *mut Hash,
    pub columns: *mut Column,
    pub column_count: i32,
    pub default_fetch_type: core::ffi::c_uint,
    pub fetch: Fetch,
    pub lazy_object_ref: *mut Object,
    pub dbh: *mut Dbh,
    pub database_object_handle: *mut Object,
    pub row_count: i64,
    pub query_string: *mut Str,
    pub active_query_string: *mut Str,
    pub named_rewrite_template: *const core::ffi::c_char,
    pub std: Object,
}

impl<Hash, ClassEntry, Zval, Object, Str, Scanner, Column, Fetch> NominalPdoDbh<Hash, ClassEntry, Zval, Object, Str, Scanner, Column, Fetch> {
    pub fn is_persistent(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 0) & 1) != 0
    }
    pub fn set_is_persistent(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 0)) | ((value as u8 & 1) << 0);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn auto_commit(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 1) & 1) != 0
    }
    pub fn set_auto_commit(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 1)) | ((value as u8 & 1) << 1);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn is_closed(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 2) & 1) != 0
    }
    pub fn set_is_closed(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 2)) | ((value as u8 & 1) << 2);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn alloc_own_columns(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 3) & 1) != 0
    }
    pub fn set_alloc_own_columns(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 3)) | ((value as u8 & 1) << 3);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn in_txn(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 4) & 1) != 0
    }
    pub fn set_in_txn(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 4)) | ((value as u8 & 1) << 4);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
    pub fn stringify(&self) -> bool {
        ((u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify) >> 5) & 1) != 0
    }
    pub fn set_stringify(&mut self, value: bool) {
        let mut bits = u8::from_le_bytes(self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify);
        bits = (bits & !(1 << 5)) | ((value as u8 & 1) << 5);
        self.is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify = bits.to_le_bytes();
    }
}
impl<Hash, Column, Fetch, Object, Dbh, Str, Zval> NominalPdoStmt<Hash, Column, Fetch, Object, Dbh, Str, Zval> {
    pub fn executed(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 0) & 1) as u16
    }
    pub fn set_executed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 0)) | ((value as u16 & 1) << 0);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_fetch(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 1) & 1) as u16
    }
    pub fn set_in_fetch(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 1)) | ((value as u16 & 1) << 1);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn supports_placeholders(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 2) & 3) as u16
    }
    pub fn set_supports_placeholders(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(3 << 2)) | ((value as u16 & 3) << 2);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn in_param_event(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 4) & 1) as u16
    }
    pub fn set_in_param_event(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 4)) | ((value as u16 & 1) << 4);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn execute_incomplete(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 5) & 1) as u16
    }
    pub fn set_execute_incomplete(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1 << 5)) | ((value as u16 & 1) << 5);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
    pub fn reserved(&self) -> u16 {
        ((u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved) >> 6) & 1023) as u16
    }
    pub fn set_reserved(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved);
        bits = (bits & !(1023 << 6)) | ((value as u16 & 1023) << 6);
        self.executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved = bits.to_le_bytes();
    }
}

/// Nominal st_mysqlnd_conn_methods (round 162).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndConnMethods<Conn, Cstring, CloseType, Status> {
    pub connect: FuncMysqlndDataConnect<Conn, Cstring, Status>,
    pub clone_object: FuncMysqlndConnCloneObject<Conn>,
    pub dtor: FuncMysqlndConnDtor<Conn>,
    pub close: FuncMysqlndConnClose<Conn, CloseType, Status>,
}
/// Nominal st_mysqlnd_connection (round 162): methods constructed with Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndConnection<Data, Cstring, CloseType, Status> {
    pub data: *mut Data,
    pub persistent: bool,
    pub m: *mut NominalMysqlndConnMethods<Self, Cstring, CloseType, Status>,
}

/// Nominal st_mysqlnd_error_info (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndErrorInfo<Llist> {
    pub error: [core::ffi::c_char; 513],
    pub sqlstate: [core::ffi::c_char; 6],
    pub error_no: core::ffi::c_uint,
    pub error_list: Llist,
    pub persistent: bool,
    pub m: *mut StMysqlndErrorInfoMethods<FuncMysqlndErrorInfoReset<Self>, FuncMysqlndErrorInfoSetClientError<Self>>,
}
/// Nominal st_mysqlnd_upsert_status (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndUpsertStatus {
    pub warning_count: core::ffi::c_uint,
    pub server_status: core::ffi::c_uint,
    pub affected_rows: u64,
    pub last_insert_id: u64,
    pub m: *mut StMysqlndUpsertStatusMethods<FuncMysqlndUpsertStatusReset<Self>, FuncMysqlndUpsertStatusSetAffectedRowsToError<Self>>,
}
/// Nominal st_mysqlnd_connection_state (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndConnectionState {
    pub state: core::ffi::c_uint,
    pub m: *mut StMysqlndConnectionStateMethods<FuncMysqlndConnectionStateGet<Self, core::ffi::c_uint>, FuncMysqlndConnectionStateSet<Self, core::ffi::c_uint>>,
}
/// Nominal st_mysqlnd_memory_pool (round 163): get_chunk takes Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndMemoryPool<Arena> {
    pub arena: *mut Arena,
    pub checkpoint: *mut core::ffi::c_void,
    pub get_chunk: OptRustFn2<*mut Self, usize, *mut core::ffi::c_void>,
}
/// Nominal st_mysqlnd_vio (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndVio<Data> {
    pub data: *mut Data,
    pub persistent: bool,
}
/// Nominal st_mysqlnd_stmt (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndStmt<Zval, Conn, StmtState, Res, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer> {
    pub data: *mut StMysqlndStmtData<Zval, Conn, StmtState, Res, ParamBind, ResultBind, Upsert, ErrorInfo, MysqlndStmtUseOrStoreFunc<Self, Res>, CmdBuffer>,
    pub m: *mut StMysqlndStmtMethods<
        FuncMysqlndStmtPrepare<Self, core::ffi::c_uint>,
        FuncMysqlndStmtSendExecute<Self, core::ffi::c_uint, Zval, core::ffi::c_uint>,
        FuncMysqlndStmtExecute<Self, core::ffi::c_uint>,
        FuncMysqlndStmtUseResult<Self, Res>,
        FuncMysqlndStmtStoreResult<Self, Res>,
        FuncMysqlndStmtGetResult<Self, Res>,
        FuncMysqlndStmtMoreResults<Self>,
        FuncMysqlndStmtNextResult<Self, core::ffi::c_uint>,
        FuncMysqlndStmtFreeResult<Self, core::ffi::c_uint>,
        FuncMysqlndStmtSeekData<Self, core::ffi::c_uint>,
        FuncMysqlndStmtReset<Self, core::ffi::c_uint>,
        FuncMysqlndStmtCloseOnServer<Self, core::ffi::c_uint>,
        FuncMysqlndStmtDtor<Self, core::ffi::c_uint>,
        FuncMysqlndStmtFetch<Self, core::ffi::c_uint>,
        FuncMysqlndStmtBindParameters<Self, ParamBind, core::ffi::c_uint>,
        FuncMysqlndStmtBindOneParameter<Self, Zval, core::ffi::c_uint>,
        FuncMysqlndStmtRefreshBindParam<Self, core::ffi::c_uint>,
        FuncMysqlndStmtBindResult<Self, ResultBind, core::ffi::c_uint>,
        FuncMysqlndStmtBindOneResult<Self, core::ffi::c_uint>,
        FuncMysqlndStmtSendLongData<Self, core::ffi::c_uint>,
        FuncMysqlndStmtGetResultMetadata<Self, Res>,
        FuncMysqlndStmtGetLastInsertId<Self>,
        FuncMysqlndStmtGetAffectedRows<Self>,
        FuncMysqlndStmtGetNumRows<Self>,
        FuncMysqlndStmtGetParamCount<Self>,
        FuncMysqlndStmtGetFieldCount<Self>,
        FuncMysqlndStmtGetWarningCount<Self>,
        FuncMysqlndStmtGetErrorNo<Self>,
        FuncMysqlndStmtGetErrorStr<Self>,
        FuncMysqlndStmtGetSqlstate<Self>,
        FuncMysqlndStmtGetAttribute<Self, core::ffi::c_uint, core::ffi::c_uint>,
        FuncMysqlndStmtSetAttribute<Self, core::ffi::c_uint, core::ffi::c_uint>,
        FuncMysqlndStmtAllocParamBind<Self, ParamBind>,
        FuncMysqlndStmtAllocResultBind<Self, ResultBind>,
        FuncMysqlndStmtFreeParameterBind<Self, ParamBind>,
        FuncMysqlndStmtFreeResultBind<Self, ResultBind>,
        FuncMysqlndStmtServerStatus<Self>,
        FuncMysqlndStmtGenerateExecuteRequest<Self, core::ffi::c_uint>,
        FuncMysqlndStmtParseExecuteResponse<Self, core::ffi::c_uint, core::ffi::c_uint>,
        FuncMysqlndStmtFreeStmtContent<Self>,
        FuncMysqlndStmtFlush<Self, core::ffi::c_uint>,
        FuncMysqlndStmtFreeStmtResult<Self>,
    >,
}
/// Nominal st_mysqlnd_result_metadata (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndResultMetadata<Field, Res, ConnData, FieldOffset, FuncStatus> {
    pub fields: *mut Field,
    pub m: *mut StMysqlndResMetaMethods<FuncMysqlndResMetaFetchField<Self, Field>, FuncMysqlndResMetaFetchFieldDirect<Self, FieldOffset, Field>, FuncMysqlndResMetaFetchFields<Self, Field>, FuncMysqlndResMetaFieldTell<Self, FieldOffset>, FuncMysqlndResMetaFieldSeek<Self, FieldOffset>, FuncMysqlndResMetaReadMetadata<Self, ConnData, Res, FuncStatus>, FuncMysqlndResMetaCloneMetadata<Res, Self>, FuncMysqlndResMetaFreeMetadata<Self>>,
    pub current_field: core::ffi::c_uint,
    pub field_count: core::ffi::c_uint,
}

/// Nominal fpm_child_s full variant (round 163): wp constructed with Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalFpmChild<Config, AddrDomain, Uid, Gid, Scoreboard, ZlogBuffer> {
    pub prev: *mut Self,
    pub next: *mut Self,
    pub started: Timeval,
    pub wp: *mut FpmWorkerPoolSV2<Config, AddrDomain, Uid, Gid, Self, Scoreboard, FpmEventS<Timeval>>,
    pub ev_stdout: FpmEventS<Timeval>,
    pub ev_stderr: FpmEventS<Timeval>,
    pub ev_free: FpmEventS<Timeval>,
    pub shm_slot_i: core::ffi::c_int,
    pub fd_stdout: core::ffi::c_int,
    pub fd_stderr: core::ffi::c_int,
    pub tracer: OptRustFn1<*mut Self, ()>,
    pub slow_logged: Timeval,
    pub idle_kill: bool,
    pub postponed_free: bool,
    pub pid: core::ffi::c_int,
    pub scoreboard_i: core::ffi::c_int,
    pub log_stream: *mut ZlogStreamV3<ZlogBuffer>,
}
/// Nominal lxb_encoding_data (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbEncodingData<Encode, Decode> {
    pub encoding: core::ffi::c_uint,
    pub encode: LxbEncodingEncodeF<Encode, u32, core::ffi::c_uint>,
    pub decode: LxbEncodingDecodeF<Decode, core::ffi::c_uchar, core::ffi::c_uint>,
    pub encode_single: LxbEncodingEncodeSingleF<Encode, core::ffi::c_uchar, u32>,
    pub decode_single: LxbEncodingDecodeSingleF<Decode, core::ffi::c_uchar, u32>,
    pub name: *mut core::ffi::c_uchar,
}
/// Nominal lxb_dom_document_type full variant (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbDomDocumentType<Node, Str> {
    pub node: Node,
    pub name: usize,
    pub public_id: Str,
    pub system_id: Str,
}
/// Nominal lxb_css_rule (round 163).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssRule<Memory> {
    pub type_0: core::ffi::c_uint,
    pub next: *mut Self,
    pub prev: *mut Self,
    pub parent: *mut Self,
    pub memory: *mut Memory,
    pub ref_count: usize,
}

/// Nominal lxb_css_syntax_rule (round 164): state fn types
/// constructed with Self breaking the alias cycle.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssSyntaxRule<Parser, Token, Cbx, BlockEnd> {
    pub phase: LxbCssSyntaxStateF<Parser, Token, Self>,
    pub state: LxbCssParserStateF<Parser, Token>,
    pub back: LxbCssSyntaxStateF<Parser, Token, Self>,
    pub back_state: LxbCssParserStateF<Parser, Token>,
    pub context: *mut core::ffi::c_void,
    pub context_old: *mut core::ffi::c_void,
    pub returned: *mut core::ffi::c_void,
    pub cbx: Cbx,
    pub offset: usize,
    pub deep: usize,
    pub begin: usize,
    pub block_end: BlockEnd,
    pub nested: bool,
    pub skip_consume: bool,
    pub important: bool,
    pub failed: bool,
}
/// Nominal lxb_css_syntax_cb_block (round 164).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssSyntaxCbBlock<Cb, Parser, Token, AtRule, Decl, Qual> {
    pub cb: Cb,
    pub next: LxbCssParserStateF<Parser, Token>,
    pub at_rule: LxbCssSyntaxBeginAtRuleF<Parser, Token, AtRule>,
    pub declarations: LxbCssSyntaxBeginDeclarationsF<Parser, Token, Decl>,
    pub qualified_rule: LxbCssSyntaxBeginQualifiedRuleF<Parser, Token, Qual>,
}
/// Nominal lxb_css_parser (round 164).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalLxbCssParser<Tkz, Selectors, Memory, Rule, State, Type, Token, Str, Log, Stage, Offset, Status> {
    pub tkz: *mut Tkz,
    pub selectors: *mut Selectors,
    pub memory: *mut Memory,
    pub rules_begin: *mut Rule,
    pub rules_end: *mut Rule,
    pub rules: *mut Rule,
    pub states_begin: *mut State,
    pub states_end: *mut State,
    pub states: *mut State,
    pub types_begin: *mut Type,
    pub types_end: *mut Type,
    pub types_pos: *mut Type,
    pub token_end: Token,
    pub str_0: Str,
    pub str_size: usize,
    pub log: *mut Log,
    pub stage: Stage,
    pub offset: Offset,
    pub loop_0: bool,
    pub fake_null: bool,
    pub my_tkz: bool,
    pub status: Status,
}
/// Nominal st_mysqlnd_debug (round 164): methods with Self.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndDebug<Stream, Stack, Hash, Status> {
    pub stream: *mut Stream,
    pub flags: core::ffi::c_uint,
    pub nest_level_limit: core::ffi::c_uint,
    pub pid: core::ffi::c_int,
    pub file_name: *mut core::ffi::c_char,
    pub call_stack: Stack,
    pub call_time_stack: Stack,
    pub not_filtered_functions: Hash,
    pub function_profiles: Hash,
    pub m: *mut StMysqlndDebugMethods<Self, Status>,
    pub skip_functions: *mut *const core::ffi::c_char,
}
/// Nominal st_mysqlnd_protocol_frame_codec (round 164).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndProtocolFrameCodec<CmdBuffer, Data> {
    pub cmd_buffer: CmdBuffer,
    pub data: *mut Data,
    pub persistent: bool,
}
/// Nominal st_mysqlnd_authentication_plugin (round 164).
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalMysqlndAuthenticationPlugin<Header, Conn, Options, PfcData> {
    pub plugin_header: Header,
    pub methods: C2rustunnamed15V3<FuncAuthPluginGetAuthData<Self, Conn, Options, PfcData>, FuncAuthPluginHandleServerResponse<Self, Conn, core::ffi::c_uint>>,
}
/// Nominal st_mysqlnd_plugin_core (round 184).
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndPluginCore<Header> {
    pub plugin_header: Header,
}

/// Nominal mysqlnd st_* anchors (round 165): embedded types
/// as generic params, breaking per-TU alias cycles.
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndVioData<Stream, Options, Llist> {
    pub stream: *mut Stream, pub ssl: bool, pub options: Options,
    pub unused_pad1: u8, pub persistent: bool,
    pub m: StMysqlndVioMethods<
        FuncMysqlndVioInit<NominalMysqlndVio<Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndVioDtor<NominalMysqlndVio<Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndVioConnect<NominalMysqlndVio<Self>, StMysqlndConstString, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, core::ffi::c_uint>,
        FuncMysqlndVioCloseStream<NominalMysqlndVio<Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndVioOpenStream<NominalMysqlndVio<Self>, StMysqlndConstString, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, Stream>,
        FuncMysqlndVioGetStream<NominalMysqlndVio<Self>, Stream>,
        FuncMysqlndVioSetStream<NominalMysqlndVio<Self>, Stream, core::ffi::c_uint>,
        FuncMysqlndVioHasValidStream<NominalMysqlndVio<Self>>,
        FuncMysqlndVioGetOpenStream<NominalMysqlndVio<Self>, StMysqlndConstString, NominalMysqlndErrorInfo<Llist>, FuncMysqlndVioOpenStream<NominalMysqlndVio<Self>, StMysqlndConstString, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, Stream>>,
        FuncMysqlndVioSetClientOption<NominalMysqlndVio<Self>, core::ffi::c_uint, core::ffi::c_uint>,
        FuncMysqlndVioPostConnectSetOpt<NominalMysqlndVio<Self>, StMysqlndConstString, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndVioEnableSsl<NominalMysqlndVio<Self>, core::ffi::c_uint>,
        FuncMysqlndVioDisableSsl<NominalMysqlndVio<Self>, core::ffi::c_uint>,
        FuncMysqlndVioNetworkRead<NominalMysqlndVio<Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, core::ffi::c_uint>,
        FuncMysqlndVioNetworkWrite<NominalMysqlndVio<Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndVioConsumeUneatenData<NominalMysqlndVio<Self>, core::ffi::c_uint>,
        FuncMysqlndVioFreeContents<NominalMysqlndVio<Self>>,
    >,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndProtocolFrameCodecData<Stream, ReadBuffer, CmdBuffer, VioOptions, Llist> {
    pub stream: *mut Stream, pub compressed: bool, pub ssl: bool, pub flags: u64,
    pub sha256_server_public_key: *mut core::ffi::c_char,
    pub uncompressed_data: *mut ReadBuffer, pub packet_no: u8,
    pub compressed_envelope_packet_no: u8, pub persistent: bool,
    pub m: StMysqlndProtocolPacketFrameCodecMethods<
        FuncMysqlndPfcInit<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndPfcDtor<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndPfcReset<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndPfcSetClientOption<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, core::ffi::c_uint, core::ffi::c_uint>,
        FuncMysqlndPfcDecode<core::ffi::c_uint>,
        FuncMysqlndPfcEncode<core::ffi::c_uint>,
        FuncMysqlndPfcSend<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, NominalMysqlndVio<NominalMysqlndVioData<Stream, VioOptions, Llist>>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>>,
        FuncMysqlndPfcReceive<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, NominalMysqlndVio<NominalMysqlndVioData<Stream, VioOptions, Llist>>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, core::ffi::c_uint>,
        FuncMysqlndPfcReadCompressedPacketFromStreamAndFillReadBuffer<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>, NominalMysqlndVio<NominalMysqlndVioData<Stream, VioOptions, Llist>>, StMysqlndStats, NominalMysqlndErrorInfo<Llist>, core::ffi::c_uint>,
        FuncMysqlndPfcFreeContents<NominalMysqlndProtocolFrameCodec<CmdBuffer, Self>>,
    >,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndRes<Conn, ResType, Zval, Buffered, Unbuffered, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer> {
    pub conn: *mut Conn, pub type_0: ResType, pub field_count: core::ffi::c_uint,
    pub row_data: *mut Zval, pub free_row_data: bool, pub meta: *mut NominalMysqlndResultMetadata<Field, Self, Conn, FieldOffset, core::ffi::c_uint>,
    pub stored_data: *mut Buffered, pub unbuf: *mut Unbuffered,
    pub memory_pool: *mut Pool,
    pub m: StMysqlndResMethods<
        MysqlndFetchRowFunc<Self, Zval, core::ffi::c_uint>,
        FuncMysqlndResUseResult<Self, StMysqlndStmtData<Zval, Conn, StmtState, Self, ParamBind, ResultBind, Upsert, ErrorInfo, MysqlndStmtUseOrStoreFunc<NominalMysqlndStmt<Zval, Conn, StmtState, Self, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, Self>, CmdBuffer>>,
        FuncMysqlndResStoreResult<Self, Conn, StMysqlndStmtData<Zval, Conn, StmtState, Self, ParamBind, ResultBind, Upsert, ErrorInfo, MysqlndStmtUseOrStoreFunc<NominalMysqlndStmt<Zval, Conn, StmtState, Self, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, Self>, CmdBuffer>>,
        FuncMysqlndResFetchInto<Self, Zval>,
        FuncMysqlndResFetchRowC<Self, RowC>,
        FuncMysqlndResNumRows<Self>,
        FuncMysqlndResNumFields<Self>,
        FuncMysqlndResSkipResult<Self>,
        FuncMysqlndResSeekData<Self, core::ffi::c_uint>,
        FuncMysqlndResSeekField<Self, FieldOffset>,
        FuncMysqlndResFieldTell<Self, FieldOffset>,
        FuncMysqlndResFetchField<Self, Field>,
        FuncMysqlndResFetchFieldDirect<Self, FieldOffset, Field>,
        FuncMysqlndResFetchFields<Self, Field>,
        FuncMysqlndResReadResultMetadata<Self, Conn, core::ffi::c_uint>,
        FuncMysqlndResFetchLengths<Self>,
        FuncMysqlndResStoreResultFetchData<Conn, Self, NominalMysqlndResultMetadata<Field, Self, Conn, FieldOffset, core::ffi::c_uint>, RowBuffer, core::ffi::c_uint>,
        FuncMysqlndResFreeResultBuffers<Self>,
        FuncMysqlndResFreeResult<Self, core::ffi::c_uint>,
        FuncMysqlndResFreeResultContents<Self>,
        FuncMysqlndResResultMetaInit<Self, NominalMysqlndResultMetadata<Field, Self, Conn, FieldOffset, core::ffi::c_uint>>,
    >,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndUnbufferedResult<RowBuffer, Pool, PacketRow, Zval, Field, Conn, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer> {
    pub m: StMysqlndResultUnbufferedMethods<
        MysqlndFetchRowFunc<NominalMysqlndRes<Conn, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Conn, ResType, PacketRow, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Self, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, Zval, core::ffi::c_uint>,
        FuncMysqlndResRowDecoder<RowBuffer, Zval, Field, StMysqlndStats, core::ffi::c_uint>,
        FuncMysqlndResultUnbufferedNumRows<Self>,
        FuncMysqlndResultUnbufferedFetchLengths<Self>,
        FuncMysqlndResultUnbufferedFreeResult<Self, StMysqlndStats>,
    >,
    pub row_count: u64, pub last_row_buffer: RowBuffer,
    pub lengths: *mut usize, pub result_set_memory_pool: *mut Pool,
    pub row_packet: *mut PacketRow, pub field_count: core::ffi::c_uint,
    pub eof_reached: bool, pub stmt: *mut StMysqlndStmtData<Zval, Conn, StmtState, NominalMysqlndRes<Conn, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Conn, ResType, PacketRow, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Self, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, MysqlndStmtUseOrStoreFunc<NominalMysqlndStmt<Zval, Conn, StmtState, NominalMysqlndRes<Conn, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Conn, ResType, PacketRow, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Self, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, NominalMysqlndRes<Conn, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Conn, ResType, PacketRow, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Self, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, CmdBuffer>,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Conn, ResType, PacketRow, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer> {
    pub m: StMysqlndResultBufferedMethods<
        MysqlndFetchRowFunc<NominalMysqlndRes<Conn, ResType, Zval, Self, NominalMysqlndUnbufferedResult<RowBuffer, Pool, PacketRow, Zval, Field, Conn, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, Zval, core::ffi::c_uint>,
        FuncMysqlndResRowDecoder<RowBuffer, Zval, Field, StMysqlndStats, core::ffi::c_uint>,
        FuncMysqlndResultBufferedNumRows<Self>,
        FuncMysqlndResultBufferedFetchLengths<Self>,
        FuncMysqlndResultBufferedDataSeek<Self, core::ffi::c_uint>,
        FuncMysqlndResultBufferedFreeResult<Self>,
    >,
    pub row_buffers: *mut RowBuffer, pub row_count: u64,
    pub lengths: *mut usize, pub result_set_memory_pool: *mut Pool,
    pub references: core::ffi::c_uint, pub error_info: ErrorInfo,
    pub field_count: core::ffi::c_uint, pub stmt: *mut StMysqlndStmtData<Zval, Conn, StmtState, NominalMysqlndRes<Conn, ResType, Zval, Self, NominalMysqlndUnbufferedResult<RowBuffer, Pool, PacketRow, Zval, Field, Conn, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, MysqlndStmtUseOrStoreFunc<NominalMysqlndStmt<Zval, Conn, StmtState, NominalMysqlndRes<Conn, ResType, Zval, Self, NominalMysqlndUnbufferedResult<RowBuffer, Pool, PacketRow, Zval, Field, Conn, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, NominalMysqlndRes<Conn, ResType, Zval, Self, NominalMysqlndUnbufferedResult<RowBuffer, Pool, PacketRow, Zval, Field, Conn, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, CmdBuffer>,
    pub current_row: u64, pub unused1: *mut core::ffi::c_void,
    pub unused2: *mut core::ffi::c_void, pub unused3: *mut core::ffi::c_void,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndObjectFactoryMethods<Conn, ConnData, Stmt, Pfc, Vio, Factory, ErrorInfo> {
    pub get_connection: FuncMysqlndObjectFactoryGetConnection<Self, Conn>,
    pub clone_connection_object: FuncMysqlndObjectFactoryCloneConnectionObject<Conn>,
    pub get_prepared_statement: FuncMysqlndObjectFactoryGetPreparedStatement<ConnData, Stmt>,
    pub get_protocol_frame_codec: FuncMysqlndObjectFactoryGetPfc<StMysqlndStats, ErrorInfo, Pfc>,
    pub get_vio: FuncMysqlndObjectFactoryGetVio<StMysqlndStats, ErrorInfo, Vio>,
    pub get_protocol_payload_decoder_factory: FuncMysqlndObjectFactoryGetProtocolPayloadDecoderFactory<ConnData, Factory>,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndProtocolPayloadDecoderFactory<Conn, ErrorInfo, Upsert, Str, State, P0, P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12, P13, P14, P15> {
    pub conn: *mut Conn, pub persistent: bool,
    pub m: StMysqlndProtocolPayloadDecoderFactoryMethods<
        FuncMysqlndProtocolPayloadDecoderFactoryInitGreetPacket<P0>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitAuthPacket<P1>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitAuthResponsePacket<P2>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitChangeAuthResponsePacket<P3>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitOkPacket<P4>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitCommandPacket<P5>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitEofPacket<P6>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitRsetHeaderPacket<P7>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitResultFieldPacket<P8>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitRowPacket<P9>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitStatsPacket<P10>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitPrepareResponsePacket<P11>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitChangeUserResponsePacket<P12>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestPacket<P13>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitSha256PkRequestResponsePacket<P14>,
        FuncMysqlndProtocolPayloadDecoderFactoryInitCachedSha2ResultPacket<P15>,
        FuncMysqlndProtocolPayloadDecoderFactorySendCommand<Self, core::ffi::c_uint, State, ErrorInfo, Upsert, StMysqlndStats, FuncMysqlndConnDataSendClose<Conn, core::ffi::c_uint>, core::ffi::c_uint>,
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleResponse<Self, core::ffi::c_uint, core::ffi::c_uint, ErrorInfo, Upsert, Str, core::ffi::c_uint>,
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleOK<Self, ErrorInfo, Upsert, Str, core::ffi::c_uint>,
        FuncMysqlndProtocolPayloadDecoderFactorySendCommandHandleEOF<Self, ErrorInfo, Upsert, core::ffi::c_uint>,
    >,
}
#[derive(Copy, Clone)] #[repr(C)]
pub struct NominalMysqlndConnectionData<Pfc, Vio, Str: Copy, Charset, Infile, Upsert, ErrorInfo: Copy, State, QueryType, Options, Stats, Zval, Cstring: Copy, SmartStr, ZendString, Header, PfcData, CloseType, ResType, Pool, Field, FieldOffset, RowBuffer: Copy, RowC, StmtState, ParamBind, ResultBind, CmdBuffer, Hash: Copy> {
    pub protocol_frame_codec: *mut Pfc, pub vio: *mut Vio,
    pub payload_decoder_factory: *mut NominalMysqlndProtocolPayloadDecoderFactory<Self, ErrorInfo, Upsert, Str, State, StMysqlndPacketGreetFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str>, StMysqlndPacketAuthFull<Hash, StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketAuthResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketChangeAuthResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketOkFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketCommandFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, core::ffi::c_uint, Cstring>, StMysqlndPacketEofFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketRsetHeaderFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str, ErrorInfo>, StMysqlndPacketResFieldFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Pool, Field, ErrorInfo>, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, StMysqlndPacketStatsFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str>, StMysqlndPacketPrepareResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, ErrorInfo>, StMysqlndPacketChgUserRespFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, ErrorInfo>, StMysqlndPacketSha256PkRequestFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketSha256PkRequestResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketCachedSha2ResultFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>>, pub scheme: Str, pub thread_id: u64,
    pub server_version: *mut core::ffi::c_char, pub host_info: *mut core::ffi::c_char,
    pub authentication_plugin_data: Str, pub charset: *const Charset,
    pub greet_charset: *const Charset, pub infile: Infile,
    pub protocol_version: core::ffi::c_uint, pub port: core::ffi::c_uint,
    pub server_capabilities: u64, pub upsert_status: *mut Upsert,
    pub upsert_status_impl: Upsert, pub last_message: Str,
    pub error_info: *mut ErrorInfo, pub error_info_impl: ErrorInfo,
    pub state: State, pub last_query_type: QueryType, pub current_result: *mut NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>,
    pub refcount: core::ffi::c_uint, pub field_count: core::ffi::c_uint,
    pub options: *mut Options, pub options_impl: Options, pub stats: *mut Stats,
    pub client_api_capabilities: usize, pub async_read_cb: Zval, pub async_err_cb: Zval,
    pub in_async_read_cb: bool, pub in_async_err_cb: bool,
    pub object_factory: NominalMysqlndObjectFactoryMethods<NominalMysqlndConnection<Self, Cstring, CloseType, core::ffi::c_uint>, Self, NominalMysqlndStmt<Zval, Self, StmtState, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, Pfc, Vio, NominalMysqlndProtocolPayloadDecoderFactory<Self, ErrorInfo, Upsert, Str, State, StMysqlndPacketGreetFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str>, StMysqlndPacketAuthFull<Hash, StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketAuthResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketChangeAuthResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketOkFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketCommandFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, core::ffi::c_uint, Cstring>, StMysqlndPacketEofFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketRsetHeaderFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str, ErrorInfo>, StMysqlndPacketResFieldFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Pool, Field, ErrorInfo>, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, StMysqlndPacketStatsFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, Str>, StMysqlndPacketPrepareResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, ErrorInfo>, StMysqlndPacketChgUserRespFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, ErrorInfo>, StMysqlndPacketSha256PkRequestFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketSha256PkRequestResponseFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>, StMysqlndPacketCachedSha2ResultFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>>>, ErrorInfo>,
    pub command: *mut StMysqlndCommandMethods<
        FuncMysqlndExecuteComSetOption<Self, core::ffi::c_uint, core::ffi::c_uint>, FuncMysqlndExecuteComDebug<Self, core::ffi::c_uint>, FuncMysqlndExecuteComInitDb<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComPing<Self, core::ffi::c_uint>, FuncMysqlndExecuteComStatistics<Self, ZendString, core::ffi::c_uint>, FuncMysqlndExecuteComProcessKill<Self, core::ffi::c_uint>, FuncMysqlndExecuteComRefresh<Self, core::ffi::c_uint>, FuncMysqlndExecuteComQuit<Self, core::ffi::c_uint>, FuncMysqlndExecuteComQuery<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComChangeUser<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComReapResult<Self, core::ffi::c_uint>, FuncMysqlndExecuteComStmtPrepare<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComStmtExecute<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComStmtFetch<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComStmtReset<Self, core::ffi::c_uint>, FuncMysqlndExecuteComStmtSendLongData<Self, Cstring, core::ffi::c_uint>, FuncMysqlndExecuteComStmtClose<Self, core::ffi::c_uint>, FuncMysqlndExecuteComEnableSsl<Self, core::ffi::c_uint>, FuncMysqlndExecuteComHandshake<Self, Cstring, core::ffi::c_uint>
    >,
    pub m: *mut StMysqlndConnDataMethods<
        FuncMysqlndConnDataConnect<Self, Cstring, core::ffi::c_uint>, FuncMysqlndConnDataEscapeString<Self>, FuncMysqlndConnDataSetCharset<Self, core::ffi::c_uint>, FuncMysqlndConnDataQuery<Self, core::ffi::c_uint>, FuncMysqlndConnDataSendQuery<Self, Zval, core::ffi::c_uint>, FuncMysqlndConnDataReapQuery<Self, core::ffi::c_uint>, FuncMysqlndConnDataUseResult<Self, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, FuncMysqlndConnDataStoreResult<Self, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, FuncMysqlndConnDataNextResult<Self, core::ffi::c_uint>, FuncMysqlndConnDataMoreResults<Self>, FuncMysqlndConnDataStmtInit<Self, NominalMysqlndStmt<Zval, Self, StmtState, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, FuncMysqlndConnDataRefreshServer<Self, core::ffi::c_uint>, FuncMysqlndConnDataPing<Self, core::ffi::c_uint>, FuncMysqlndConnDataKillConnection<Self, core::ffi::c_uint>, FuncMysqlndConnDataSelectDb<Self, core::ffi::c_uint>, FuncMysqlndConnDataServerDumpDebugInformation<Self, core::ffi::c_uint>, FuncMysqlndConnDataChangeUser<Self, core::ffi::c_uint>, FuncMysqlndConnDataGetErrorNo<Self>, FuncMysqlndConnDataGetErrorStr<Self>, FuncMysqlndConnDataGetSqlstate<Self>, FuncMysqlndConnDataGetThreadId<Self>, FuncMysqlndConnDataGetStatistics<Self, Zval>, FuncMysqlndConnDataGetServerVersion<Self>, FuncMysqlndConnDataGetServerInformation<Self>, FuncMysqlndConnDataGetServerStatistics<Self, ZendString, core::ffi::c_uint>, FuncMysqlndConnDataGetHostInformation<Self>, FuncMysqlndConnDataGetProtocolInformation<Self>, FuncMysqlndConnDataGetLastMessage<Self>, FuncMysqlndConnDataCharsetName<Self>, FuncMysqlndConnDataListMethod<Self, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, FuncMysqlndConnDataGetLastInsertId<Self>, FuncMysqlndConnDataGetAffectedRows<Self>, FuncMysqlndConnDataGetWarningCount<Self>, FuncMysqlndConnDataGetFieldCount<Self>, FuncMysqlndConnDataGetServerStatus<Self>, FuncMysqlndConnDataSetServerOption<Self, core::ffi::c_uint, core::ffi::c_uint>, FuncMysqlndConnDataSetClientOption<Self, core::ffi::c_uint, core::ffi::c_uint>, FuncMysqlndConnDataFreeContents<Self>, FuncMysqlndConnDataFreeOptions<Self>, FuncMysqlndConnDataDtor<Self>, FuncMysqlndConnDataQueryReadResultSetHeader<Self, NominalMysqlndStmt<Zval, Self, StmtState, NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>, core::ffi::c_uint>, FuncMysqlndConnDataGetReference<Self>, FuncMysqlndConnDataFreeReference<Self, core::ffi::c_uint>, FuncMysqlndConnDataRestartPsession<Self>, FuncMysqlndConnDataEndPsession<Self>, FuncMysqlndConnDataSendClose<Self, core::ffi::c_uint>, FuncMysqlndConnDataSslSet<Self, core::ffi::c_uint>, FuncMysqlndConnDataResultInit<NominalMysqlndRes<Self, ResType, Zval, NominalMysqlndBufferedResult<RowBuffer, Pool, ErrorInfo, Zval, Field, Self, ResType, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, NominalMysqlndUnbufferedResult<RowBuffer, Pool, StMysqlndPacketRowFull<StMysqlndPacketHeader<StMysqlndPacketMethods<Self, core::ffi::c_uint>>, RowBuffer, Pool, Field, ErrorInfo>, Zval, Field, Self, ResType, ErrorInfo, FieldOffset, RowC, StmtState, ParamBind, ResultBind, Upsert, CmdBuffer>, Pool, Field, FieldOffset, RowBuffer, RowC, StmtState, ParamBind, ResultBind, Upsert, ErrorInfo, CmdBuffer>>, FuncMysqlndConnDataSetAutocommit<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxCommit<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxRollback<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxBegin<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxCommitOrRollback<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxCorOptionsToString<Self, SmartStr>, FuncMysqlndConnDataTxSavepoint<Self, core::ffi::c_uint>, FuncMysqlndConnDataTxSavepointRelease<Self, core::ffi::c_uint>, FuncMysqlndConnDataExecuteInitCommands<Self, core::ffi::c_uint>, FuncMysqlndConnDataGetUpdatedConnectFlags<Self>, FuncMysqlndConnDataConnectHandshake<Self, Cstring, core::ffi::c_uint>, FuncMysqlndConnDataFetchAuthPluginByName<NominalMysqlndAuthenticationPlugin<Header, Self, Options, PfcData>>, FuncMysqlndConnDataSetClientOption2d<Self, core::ffi::c_uint, core::ffi::c_uint>, FuncMysqlndConnDataNegotiateClientApiCapabilities<Self>, FuncMysqlndConnDataGetClientApiCapabilities<Self>, FuncMysqlndConnDataGetScheme<Self, Cstring, Str>
    >,
    pub persistent: bool,
}

/// Nominal _encode concrete cluster (round 186): details Self-constructs
/// encodeType sdl_type pointer to break sdlType -> encode -> encodeType cycle.
#[repr(C)]
pub struct NominalEncode<Sdl, Str, Zv, Mapping, Node> {
    pub details: Encodetype<Str, *mut Sdl, Mapping>,
    pub to_zval: OptRustFn3<*mut Zv, *mut Encodetype<Str, *mut Sdl, Mapping>, Node, *mut Zv>,
    pub to_xml: OptRustFn4<*mut Encodetype<Str, *mut Sdl, Mapping>, *mut Zv, core::ffi::c_int, Node, Node>,
}
impl<Sdl, Str, Zv, Mapping: Copy, Node> Copy for NominalEncode<Sdl, Str, Zv, Mapping, Node> {}
impl<Sdl, Str, Zv, Mapping: Copy, Node> Clone for NominalEncode<Sdl, Str, Zv, Mapping, Node> {
    fn clone(&self) -> Self { *self }
}
/// Nominal _sdlType concrete cluster (round 186): model Self-constructs
/// the content-model union, encode Self-constructs NominalEncode.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct NominalSdlType<Restrictions, Str, Zv, Mapping, Node> {
    pub kind: core::ffi::c_uint,
    pub nillable: core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
    pub namens: *mut core::ffi::c_char,
    pub elements: *mut NominalArray,
    pub attributes: *mut NominalArray,
    pub restrictions: *mut Restrictions,
    pub encode: *mut NominalEncode<Self, Str, Zv, Mapping, Node>,
    pub model: *mut Sdlcontentmodel<C2rustunnamed15V14<NominalArray, *mut Self>, core::ffi::c_uint>,
    pub def: *mut core::ffi::c_char,
    pub fixed: *mut core::ffi::c_char,
    pub ref_0: *mut core::ffi::c_char,
    pub form: core::ffi::c_uint,
}

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct SimdLoadu<V> {
    pub __v: V,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct SimdStoreu<V> {
    pub __v: V,
}
