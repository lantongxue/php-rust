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
    pub module_startup_func: Option<unsafe extern "C" fn(core::ffi::c_int, core::ffi::c_int) -> Result>,
    pub module_shutdown_func: Option<unsafe extern "C" fn(core::ffi::c_int, core::ffi::c_int) -> Result>,
    pub request_startup_func: Option<unsafe extern "C" fn(core::ffi::c_int, core::ffi::c_int) -> Result>,
    pub request_shutdown_func: Option<unsafe extern "C" fn(core::ffi::c_int, core::ffi::c_int) -> Result>,
    pub info_func: Option<unsafe extern "C" fn(*mut Self)>,
    pub version: *const core::ffi::c_char,
    pub globals_size: usize,
    pub globals_ptr: *mut core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> Result>,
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
    pub create_object: Option<unsafe extern "C" fn(*mut Ce) -> *mut Obj>,
    pub interface_gets_implemented:
        Option<unsafe extern "C" fn(*mut Ce, *mut Ce) -> core::ffi::c_int>,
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
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut Self,
            *mut Zv,
            core::ffi::c_int,
        ) -> *mut ZendObjectIterator<
            ZendObject<Self, Handlers, Hash, Zv>,
            Zv,
            ZendObjectIteratorFuncs<ZendObject<Self, Handlers, Hash, Zv>, Zv, Hash, Res>,
        >,
    >,
    pub get_static_method:
        Option<unsafe extern "C" fn(*mut Self, *mut Str) -> *mut Func>,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut Zv,
            *mut *mut core::ffi::c_uchar,
            *mut usize,
            *mut SerializeData,
        ) -> core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut Zv,
            *mut Self,
            *const core::ffi::c_uchar,
            usize,
            *mut UnserializeData,
        ) -> core::ffi::c_int,
    >,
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
    pub dtor: Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>)>,
    pub valid: Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>) -> Res>,
    pub get_current_data:
        Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>) -> *mut Zv>,
    pub get_current_key:
        Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>, *mut Zv)>,
    pub move_forward: Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>)>,
    pub rewind: Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>)>,
    pub invalidate_current:
        Option<unsafe extern "C" fn(*mut ZendObjectIterator<Obj, Zv, Self>)>,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut ZendObjectIterator<Obj, Zv, Self>,
            *mut *mut Zv,
            *mut core::ffi::c_int,
        ) -> *mut Hash,
    >,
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
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut Self,
            *mut Str,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub mh_arg1: *mut core::ffi::c_void,
    pub mh_arg2: *mut core::ffi::c_void,
    pub mh_arg3: *mut core::ffi::c_void,
    pub value: *mut Str,
    pub orig_value: *mut Str,
    pub displayer: Option<unsafe extern "C" fn(*mut Self, core::ffi::c_int)>,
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
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut IniEntry,
            *mut Str,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub mh_arg1: *mut core::ffi::c_void,
    pub mh_arg2: *mut core::ffi::c_void,
    pub mh_arg3: *mut core::ffi::c_void,
    pub value: *const core::ffi::c_char,
    pub displayer: Option<unsafe extern "C" fn(*mut IniEntry, core::ffi::c_int)>,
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
        unsafe extern "C" fn(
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
    pub dtor: Option<unsafe extern "C" fn(*mut PhpStreamNotifier<Zv, Res, Ssize>)>,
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
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut *mut Str,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> *mut PhpStream<Zv, Res, Str, Ssize>,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *mut PhpStream<Zv, Res, Str, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *mut PhpStream<Zv, Res, Str, Ssize>,
            *mut PhpStreamStatbuf,
        ) -> core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut PhpStreamStatbuf,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut *mut Str,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> *mut PhpStream<Zv, Res, Str, Ssize>,
    >,
    pub label: *const core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            core::ffi::c_int,
            core::ffi::c_int,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut PhpStreamWrapper<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            core::ffi::c_int,
            *mut core::ffi::c_void,
            *mut PhpStreamContext<Zv, Res, Ssize>,
        ) -> core::ffi::c_int,
    >,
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
    pub filter: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            *mut PhpStreamFilter<Zv, Res, Str, Ssize>,
            *mut PhpStreamBucketBrigade,
            *mut PhpStreamBucketBrigade,
            *mut usize,
            core::ffi::c_int,
        ) -> core::ffi::c_uint,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut PhpStreamFilter<Zv, Res, Str, Ssize>)>,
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
    pub write: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            *const core::ffi::c_char,
            usize,
        ) -> Ssize,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            *mut core::ffi::c_char,
            usize,
        ) -> Ssize,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut PhpStream<Zv, Res, Str, Ssize>, core::ffi::c_int) -> core::ffi::c_int,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut PhpStream<Zv, Res, Str, Ssize>) -> core::ffi::c_int>,
    pub label: *const core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            i64,
            core::ffi::c_int,
            *mut i64,
        ) -> core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            core::ffi::c_int,
            *mut *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            *mut PhpStreamStatbuf,
        ) -> core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut PhpStream<Zv, Res, Str, Ssize>,
            core::ffi::c_int,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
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
    pub dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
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
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn set_fatal_error(&mut self, value: u16) {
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
    pub post_reader: Option<unsafe extern "C" fn()>,
    pub post_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_char, *mut core::ffi::c_void)>,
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
    pub reader: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_char, usize) -> isize,
    >,
    pub fsizer: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> usize>,
    pub closer: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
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
    pub dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>,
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
    pub dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
    pub sorter: Option<
        unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int,
    >,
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
    pub dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>,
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
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            core::ffi::c_int,
            *mut Str,
            u32,
            *mut Str,
        ) -> (),
    >,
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
    pub remote_init: Option<
        unsafe extern "C" fn(*mut Con, core::ffi::c_int) -> core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut Con) -> core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut Con,
            core::ffi::c_int,
            *mut core::ffi::c_char,
            *mut core::ffi::c_char,
            *const core::ffi::c_char,
            core::ffi::c_uint,
            *mut XdebugVector,
        ) -> core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut Con,
            *mut BrkInfo,
            *mut Str,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut Con,
            *mut XdebugVector,
            *mut XdebugStr,
            core::ffi::c_long,
            core::ffi::c_int,
            *mut core::ffi::c_char,
            *mut core::ffi::c_char,
            *const core::ffi::c_char,
            *mut BrkInfo,
            *mut Zv,
        ) -> core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut Con, *mut Str) -> core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const core::ffi::c_char,
            core::ffi::c_uint,
        ) -> core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut Con,
            *mut XdebugStr,
            core::ffi::c_long,
            core::ffi::c_int,
            *mut core::ffi::c_char,
            *mut core::ffi::c_char,
        ) -> core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut Con,
            *mut Str,
            core::ffi::c_long,
            *mut Zv,
        ) -> core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut Con,
            *mut StackEntry,
        ) -> core::ffi::c_int,
    >,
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
    pub init: Option<
        unsafe extern "C" fn(
            *mut core::ffi::c_char,
            *mut Str,
            core::ffi::c_long,
        ) -> *mut core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void) -> *mut core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void, *mut StackEntry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut core::ffi::c_void, *mut StackEntry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut core::ffi::c_void,
            *mut StackEntry,
            *mut Zv,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut core::ffi::c_void,
            *mut StackEntry,
            *mut Generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut core::ffi::c_void,
            *mut StackEntry,
            *mut core::ffi::c_char,
            *mut Zv,
            *mut core::ffi::c_char,
            *const core::ffi::c_char,
            *mut core::ffi::c_char,
            core::ffi::c_int,
        ) -> (),
    >,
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
    fn xdebug_layout_sizes() {
        assert_eq!(core::mem::size_of::<super::XdebugBaseGlobals<u8, u8, u8>>(), 216);
        assert_eq!(core::mem::size_of::<super::XdebugCon<u8, u8, u8, u8, u8, u8>>(), 208);
    }
}

impl<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> FunctionStackEntry<Un, Str, Zv, Hash, ExecuteData, OpArray, Llist, VarName> {
    pub fn user_defined(&self) -> core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) & 1) as core::ffi::c_ushort
    }
    pub fn set_user_defined(&mut self, val: core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level = ((cur & !1u16) | (val as u16 & 1)).to_le_bytes();
    }
    pub fn level(&self) -> core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) >> 1) as core::ffi::c_ushort
    }
    pub fn set_level(&mut self, val: core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level = ((cur & 1u16) | ((val as u16 & 0x7fff) << 1)).to_le_bytes();
    }
}
