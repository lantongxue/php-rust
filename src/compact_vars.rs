// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type _zend_class_entry = php_zend_layout::NominalClassEntry;
pub type C2RustUnnamed_8 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type _zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type zend_error_info = php_zend_layout::NominalErrorInfo;
pub type _zend_error_info = php_zend_layout::NominalErrorInfo;
pub type zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type _zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type _zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_14 = php_zend_layout::NominalFunctionCommon;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = php_zend_layout::NominalReference;
pub type _zend_reference = php_zend_layout::NominalReference;
pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type zend_bitset = *mut zend_ulong;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_compact_vars(mut op_array: *mut zend_op_array) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut i: ::core::ffi::c_int = 0;
    let mut use_heap1: bool = false;
    let mut use_heap2: bool = false;
    let mut used_vars_len: uint32_t =
        zend_bitset_len(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T));
    use_heap1 = ((used_vars_len as usize)
        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize);
    let mut used_vars: zend_bitset = (if crate::zend_type_core::value_is_nonzero(use_heap1 as ::core::ffi::c_int) {
        if false {
            if (used_vars_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (used_vars_len as usize)
                .wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (used_vars_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            } else {
                _emalloc_huge(
                    (used_vars_len as size_t)
                        .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
                )
            }
        } else {
            _emalloc(
                (used_vars_len as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_ulong>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (used_vars_len as usize).wrapping_mul(::core::mem::size_of::<zend_ulong>() as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as zend_bitset;
    use_heap2 = ((((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
        .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize);
    let mut vars_map: *mut uint32_t = (if crate::zend_type_core::value_is_nonzero(use_heap2 as ::core::ffi::c_int) {
        if false {
            if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
            } else {
                _emalloc_huge(
                    (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
                )
            }
        } else {
            _emalloc(
                (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t)
                    .wrapping_mul(::core::mem::size_of::<uint32_t>() as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as usize)
                .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize) as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut uint32_t;
    let mut num_cvs: uint32_t = 0;
    let mut num_tmps: uint32_t = 0;
    zend_bitset_clear(used_vars, used_vars_len);
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < (*op_array).last {
        let mut opline: *mut zend_op = (*op_array).opcodes.offset(i as isize) as *mut zend_op;
        if (*opline).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            zend_bitset_incl(
                used_vars,
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        if (*opline).op2_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            zend_bitset_incl(
                used_vars,
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            zend_bitset_incl(
                used_vars,
                ((*opline).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
            if (*opline).opcode as ::core::ffi::c_int == ZEND_ROPE_INIT {
                let mut num: uint32_t = ((*opline).extended_value as usize)
                    .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
                    .wrapping_add(
                        (::core::mem::size_of::<zval>() as usize).wrapping_sub(1 as usize),
                    )
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    as uint32_t;
                while num > 1 as uint32_t {
                    num = num.wrapping_sub(1);
                    zend_bitset_incl(
                        used_vars,
                        (((*opline).result.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t)
                            .wrapping_add(num),
                    );
                }
            }
        }
        i += 1;
    }
    num_cvs = 0 as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while i < (*op_array).last_var {
        if zend_bitset_in(used_vars, i as uint32_t) {
            let fresh0 = num_cvs;
            num_cvs = num_cvs.wrapping_add(1);
            *vars_map.offset(i as isize) = fresh0;
        } else {
            *vars_map.offset(i as isize) = -(1 as ::core::ffi::c_int) as uint32_t;
        }
        i += 1;
    }
    num_tmps = 0 as uint32_t;
    i = (*op_array).last_var;
    while (i as uint32_t) < ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) {
        if zend_bitset_in(used_vars, i as uint32_t) {
            let fresh1 = num_tmps;
            num_tmps = num_tmps.wrapping_add(1);
            *vars_map.offset(i as isize) = num_cvs.wrapping_add(fresh1);
        } else {
            *vars_map.offset(i as isize) = -(1 as ::core::ffi::c_int) as uint32_t;
        }
        i += 1;
    }
    if use_heap1 {
        _efree(used_vars as *mut ::core::ffi::c_void);
    }
    if num_cvs == (*op_array).last_var as uint32_t && num_tmps == (*op_array).T {
        if use_heap2 {
            _efree(vars_map as *mut ::core::ffi::c_void);
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < (*op_array).last {
        let mut opline_0: *mut zend_op = (*op_array).opcodes.offset(i as isize) as *mut zend_op;
        if (*opline_0).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            (*opline_0).op1.var = ((*vars_map.offset(
                ((*opline_0).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(
                        (::core::mem::size_of::<zend_execute_data>() as usize)
                            .wrapping_add(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as ::core::ffi::c_int as usize,
                    ) as uint32_t as isize,
            ))
            .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        if (*opline_0).op2_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            (*opline_0).op2.var = ((*vars_map.offset(
                ((*opline_0).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(
                        (::core::mem::size_of::<zend_execute_data>() as usize)
                            .wrapping_add(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as ::core::ffi::c_int as usize,
                    ) as uint32_t as isize,
            ))
            .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        if (*opline_0).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            (*opline_0).result.var = ((*vars_map.offset(
                ((*opline_0).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(
                        (::core::mem::size_of::<zend_execute_data>() as usize)
                            .wrapping_add(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as ::core::ffi::c_int as usize,
                    ) as uint32_t as isize,
            ))
            .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        i += 1;
    }
    if num_cvs != (*op_array).last_var as uint32_t {
        if crate::zend_type_core::value_is_nonzero(num_cvs) {
            let mut names: *mut *mut zend_string = _safe_emalloc(
                ::core::mem::size_of::<*mut zend_string>() as size_t,
                num_cvs as size_t,
                0 as size_t,
            ) as *mut *mut zend_string;
            i = 0 as ::core::ffi::c_int;
            while i < (*op_array).last_var {
                if *vars_map.offset(i as isize) != -(1 as ::core::ffi::c_int) as uint32_t {
                    let ref mut fresh2 = *names.offset(*vars_map.offset(i as isize) as isize);
                    *fresh2 = *(*op_array).vars.offset(i as isize);
                } else {
                    zend_string_release_ex(
                        *(*op_array).vars.offset(i as isize) as *mut zend_string,
                        false,
                    );
                }
                i += 1;
            }
            _efree((*op_array).vars as *mut ::core::ffi::c_void);
            (*op_array).vars = names;
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < (*op_array).last_var {
                zend_string_release_ex(
                    *(*op_array).vars.offset(i as isize) as *mut zend_string,
                    false,
                );
                i += 1;
            }
            _efree((*op_array).vars as *mut ::core::ffi::c_void);
            (*op_array).vars = ::core::ptr::null_mut::<*mut zend_string>();
        }
        (*op_array).last_var = num_cvs as ::core::ffi::c_int;
    }
    (*op_array).T = num_tmps.wrapping_add(
        (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int
            as uint32_t,
    );
    if use_heap2 {
        _efree(vars_map as *mut ::core::ffi::c_void);
    }
}
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn zend_bitset_len(mut n: uint32_t) -> uint32_t {
    return (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh3 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh3 = (*fresh3 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
