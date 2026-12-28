use ::core::arch::asm;

// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
pub type _zend_encoding = php_zend_layout::ZendEncoding;
pub type _zend_ini_parser_param = php_zend_layout::ZendIniParserParamV2;
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_real_init_mixed(ht: *mut HashTable);
    fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    static mut compiler_globals: _zend_compiler_globals;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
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
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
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
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_type = php_zend_layout::ZendType;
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
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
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
pub type _zend_ast = php_zend_layout::ZendAst;
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type _zend_llist_element = php_zend_layout::ZendLlistElement;
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type _zend_llist = php_zend_layout::ZendLlist;
pub type zend_llist = _zend_llist;
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type zend_string_init_existing_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
pub type _zend_compiler_globals = php_zend_layout::ZendCompilerGlobals<zend_class_entry, zend_string, zend_op_array, HashTable, _zend_ini_parser_param>;
pub type zend_stack = _zend_stack;
pub type _zend_stack = php_zend_layout::ZendStack;
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type zend_encoding = _zend_encoding;
pub type zend_file_context = _zend_file_context;
pub type _zend_file_context = php_zend_layout::ZendFileContext<zend_string, HashTable>;
pub type zend_declarables = _zend_declarables;
pub type _zend_declarables = php_zend_layout::ZendDeclarables;
pub type zend_oparray_context = _zend_oparray_context;
pub type _zend_oparray_context = php_zend_layout::ZendOparrayContext<zend_op_array, HashTable, zend_string>;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
pub type zend_brk_cont_element = _zend_brk_cont_element;
pub type _zend_brk_cont_element = php_zend_layout::ZendBrkContElement;
pub const HT_INVALID_IDX: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_STR_PERMANENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const IS_STR_VALID_UTF8: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
pub unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZSTR_COPYABLE_CONCAT_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
#[inline(always)]
pub unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if crate::zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s as *mut zend_string)
    };
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_delref(mut s: *mut zend_string) -> uint32_t {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_delref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if false {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if false {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if false {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn zend_string_init(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if false {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
pub unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1 as *const zend_string, s2 as *const zend_string)
            as ::core::ffi::c_int
            != 0;
}
#[inline(always)]
pub unsafe extern "C" fn zend_inline_hash_func(
    str: *const ::core::ffi::c_char,
    len: size_t,
) -> zend_ulong {
    let bytes = if crate::zend_type_core::value_is_zero(len) {
        &[][..]
    } else {
        ::core::slice::from_raw_parts(str.cast::<u8>(), len)
    };
    crate::zend_hash_core::inline_hash_func(bytes)
}
#[no_mangle]
pub static mut zend_new_interned_string: zend_new_interned_string_func_t = None;
#[no_mangle]
pub static mut zend_string_init_interned: zend_string_init_interned_func_t = None;
#[no_mangle]
pub static mut zend_string_init_existing_interned: zend_string_init_existing_interned_func_t = None;
static mut interned_strings_permanent: HashTable = _zend_array {
    gc: _zend_refcounted_h {
        refcount: 0,
        u: C2RustUnnamed_5 { type_info: 0 },
    },
    u: C2RustUnnamed_6 {
        v: C2RustUnnamed_7 {
            flags: 0,
            _unused: 0,
            nIteratorsCount: 0,
            _unused2: 0,
        },
    },
    nTableMask: 0,
    c2rust_unnamed: C2RustUnnamed_4 {
        arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
    },
    nNumUsed: 0,
    nNumOfElements: 0,
    nTableSize: 0,
    nInternalPointer: 0,
    nNextFreeElement: 0,
    pDestructor: None,
};
static mut interned_string_request_handler: zend_new_interned_string_func_t = unsafe {
    Some(
        zend_new_interned_string_request
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    )
};
static mut interned_string_init_request_handler: zend_string_init_interned_func_t = unsafe {
    Some(
        zend_string_init_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
};
static mut interned_string_init_existing_request_handler:
    zend_string_init_existing_interned_func_t = unsafe {
    Some(
        zend_string_init_existing_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
};
#[no_mangle]
pub static mut zend_empty_string: *mut zend_string =
    ::core::ptr::null::<zend_string>() as *mut zend_string;
#[no_mangle]
pub static mut zend_one_char_string: [*mut zend_string; 256] =
    [::core::ptr::null::<zend_string>() as *mut zend_string; 256];
#[no_mangle]
pub static mut zend_known_strings: *mut *mut zend_string =
    ::core::ptr::null::<*mut zend_string>() as *mut *mut zend_string;
#[no_mangle]
pub unsafe extern "C" fn zend_string_hash_func(mut str: *mut zend_string) -> zend_ulong {
    (*str).h = zend_hash_func(&raw mut (*str).val as *mut ::core::ffi::c_char, (*str).len);
    return (*str).h;
}
#[no_mangle]
pub unsafe extern "C" fn zend_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    return zend_inline_hash_func(str, len);
}
pub unsafe extern "C" fn _str_dtor(mut zv: *mut zval) {
    let mut str: *mut zend_string = (*zv).value.str_0 as *mut zend_string;
    if zval_gc_flags((*str).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        free(str as *mut ::core::ffi::c_void);
    } else {
        _efree(str as *mut ::core::ffi::c_void);
    };
}
static mut known_strings: [*const ::core::ffi::c_char; 89] = [
    b"file\0" as *const u8 as *const ::core::ffi::c_char,
    b"line\0" as *const u8 as *const ::core::ffi::c_char,
    b"function\0" as *const u8 as *const ::core::ffi::c_char,
    b"class\0" as *const u8 as *const ::core::ffi::c_char,
    b"object\0" as *const u8 as *const ::core::ffi::c_char,
    b"type\0" as *const u8 as *const ::core::ffi::c_char,
    b"->\0" as *const u8 as *const ::core::ffi::c_char,
    b"::\0" as *const u8 as *const ::core::ffi::c_char,
    b"args\0" as *const u8 as *const ::core::ffi::c_char,
    b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
    b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
    b"exit\0" as *const u8 as *const ::core::ffi::c_char,
    b"clone\0" as *const u8 as *const ::core::ffi::c_char,
    b"eval\0" as *const u8 as *const ::core::ffi::c_char,
    b"include\0" as *const u8 as *const ::core::ffi::c_char,
    b"require\0" as *const u8 as *const ::core::ffi::c_char,
    b"include_once\0" as *const u8 as *const ::core::ffi::c_char,
    b"require_once\0" as *const u8 as *const ::core::ffi::c_char,
    b"scalar\0" as *const u8 as *const ::core::ffi::c_char,
    b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
    b"static\0" as *const u8 as *const ::core::ffi::c_char,
    b"this\0" as *const u8 as *const ::core::ffi::c_char,
    b"value\0" as *const u8 as *const ::core::ffi::c_char,
    b"key\0" as *const u8 as *const ::core::ffi::c_char,
    b"__invoke\0" as *const u8 as *const ::core::ffi::c_char,
    b"previous\0" as *const u8 as *const ::core::ffi::c_char,
    b"code\0" as *const u8 as *const ::core::ffi::c_char,
    b"message\0" as *const u8 as *const ::core::ffi::c_char,
    b"severity\0" as *const u8 as *const ::core::ffi::c_char,
    b"string\0" as *const u8 as *const ::core::ffi::c_char,
    b"trace\0" as *const u8 as *const ::core::ffi::c_char,
    b"scheme\0" as *const u8 as *const ::core::ffi::c_char,
    b"host\0" as *const u8 as *const ::core::ffi::c_char,
    b"port\0" as *const u8 as *const ::core::ffi::c_char,
    b"user\0" as *const u8 as *const ::core::ffi::c_char,
    b"username\0" as *const u8 as *const ::core::ffi::c_char,
    b"pass\0" as *const u8 as *const ::core::ffi::c_char,
    b"password\0" as *const u8 as *const ::core::ffi::c_char,
    b"path\0" as *const u8 as *const ::core::ffi::c_char,
    b"query\0" as *const u8 as *const ::core::ffi::c_char,
    b"fragment\0" as *const u8 as *const ::core::ffi::c_char,
    b"NULL\0" as *const u8 as *const ::core::ffi::c_char,
    b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
    b"integer\0" as *const u8 as *const ::core::ffi::c_char,
    b"double\0" as *const u8 as *const ::core::ffi::c_char,
    b"array\0" as *const u8 as *const ::core::ffi::c_char,
    b"resource\0" as *const u8 as *const ::core::ffi::c_char,
    b"resource (closed)\0" as *const u8 as *const ::core::ffi::c_char,
    b"name\0" as *const u8 as *const ::core::ffi::c_char,
    b"argv\0" as *const u8 as *const ::core::ffi::c_char,
    b"argc\0" as *const u8 as *const ::core::ffi::c_char,
    b"Array\0" as *const u8 as *const ::core::ffi::c_char,
    b"bool\0" as *const u8 as *const ::core::ffi::c_char,
    b"int\0" as *const u8 as *const ::core::ffi::c_char,
    b"float\0" as *const u8 as *const ::core::ffi::c_char,
    b"callable\0" as *const u8 as *const ::core::ffi::c_char,
    b"iterable\0" as *const u8 as *const ::core::ffi::c_char,
    b"void\0" as *const u8 as *const ::core::ffi::c_char,
    b"never\0" as *const u8 as *const ::core::ffi::c_char,
    b"false\0" as *const u8 as *const ::core::ffi::c_char,
    b"true\0" as *const u8 as *const ::core::ffi::c_char,
    b"null\0" as *const u8 as *const ::core::ffi::c_char,
    b"mixed\0" as *const u8 as *const ::core::ffi::c_char,
    b"Traversable\0" as *const u8 as *const ::core::ffi::c_char,
    b"self\0" as *const u8 as *const ::core::ffi::c_char,
    b"parent\0" as *const u8 as *const ::core::ffi::c_char,
    b"__sleep\0" as *const u8 as *const ::core::ffi::c_char,
    b"__wakeup\0" as *const u8 as *const ::core::ffi::c_char,
    b"cases\0" as *const u8 as *const ::core::ffi::c_char,
    b"from\0" as *const u8 as *const ::core::ffi::c_char,
    b"tryFrom\0" as *const u8 as *const ::core::ffi::c_char,
    b"tryfrom\0" as *const u8 as *const ::core::ffi::c_char,
    b"_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
    b"_ENV\0" as *const u8 as *const ::core::ffi::c_char,
    b"_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
    b"count\0" as *const u8 as *const ::core::ffi::c_char,
    b"SensitiveParameter\0" as *const u8 as *const ::core::ffi::c_char,
    b"[constant expression]\0" as *const u8 as *const ::core::ffi::c_char,
    b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char,
    b"since\0" as *const u8 as *const ::core::ffi::c_char,
    b"get\0" as *const u8 as *const ::core::ffi::c_char,
    b"set\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.0\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.1\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.2\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.3\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.4\0" as *const u8 as *const ::core::ffi::c_char,
    b"8.5\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[inline(always)]
pub unsafe extern "C" fn zend_init_interned_strings_ht(
    mut interned_strings: *mut HashTable,
    mut permanent: bool,
) {
    _zend_hash_init(
        interned_strings,
        1024 as uint32_t,
        Some(_str_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        permanent,
    );
    if permanent {
        zend_hash_real_init_mixed(interned_strings);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_init() {
    let mut s: [::core::ffi::c_char; 2] = [0; 2];
    interned_string_request_handler = Some(
        zend_new_interned_string_request
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as zend_new_interned_string_func_t;
    interned_string_init_request_handler = Some(
        zend_string_init_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_interned_func_t;
    interned_string_init_existing_request_handler = Some(
        zend_string_init_existing_interned_request
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    )
        as zend_string_init_existing_interned_func_t;
    zend_empty_string = ::core::ptr::null_mut::<zend_string>();
    zend_known_strings = ::core::ptr::null_mut::<*mut zend_string>();
    zend_init_interned_strings_ht(
        &raw mut interned_strings_permanent,
        true,
    );
    zend_new_interned_string = Some(
        zend_new_interned_string_permanent
            as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as zend_new_interned_string_func_t;
    zend_string_init_interned = Some(
        zend_string_init_interned_permanent
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_interned_func_t;
    zend_string_init_existing_interned = Some(
        zend_string_init_existing_interned_permanent
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
    ) as zend_string_init_existing_interned_func_t;
    zend_empty_string = zend_string_init_interned_permanent(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        0 as size_t,
        true_0 != 0,
    );
    (*zend_empty_string).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*zend_empty_string).gc.u.type_info).with_gc_flags_set(1 << 9).bits();
    s[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
    let mut i: size_t = 0 as size_t;
    while i < 256 as size_t {
        s[0 as ::core::ffi::c_int as usize] = i as ::core::ffi::c_char;
        zend_one_char_string[i as usize] = zend_string_init_interned_permanent(
            &raw mut s as *mut ::core::ffi::c_char,
            1 as size_t,
            true_0 != 0,
        );
        if i < 0x80 as size_t {
            (*zend_one_char_string[i as usize]).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*zend_one_char_string[i as usize]).gc.u.type_info).with_gc_flags_set(1 << 9).bits();
        }
        i = i.wrapping_add(1);
    }
    zend_known_strings = (if true {
        __zend_malloc(
            (::core::mem::size_of::<*mut zend_string>() as size_t).wrapping_mul(
                (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            ),
        )
    } else if false {
        if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<*mut zend_string>() as usize).wrapping_mul(
            (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
                .wrapping_sub(1 as usize),
        ) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>()
                            as size_t)
                            .wrapping_div(
                                ::core::mem::size_of::<*const ::core::ffi::c_char>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t),
                    ),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<*mut zend_string>() as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>()
                            as size_t)
                            .wrapping_div(
                                ::core::mem::size_of::<*const ::core::ffi::c_char>()
                                    as size_t,
                            )
                            .wrapping_sub(1 as size_t),
                    ),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<*mut zend_string>() as size_t).wrapping_mul(
                (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as size_t)
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as size_t)
                    .wrapping_sub(1 as size_t),
            ),
        )
    }) as *mut *mut zend_string;
    let mut i_0: size_t = 0 as size_t;
    while i_0
        < (::core::mem::size_of::<[*const ::core::ffi::c_char; 89]>() as usize)
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
            .wrapping_sub(1 as usize)
    {
        let ref mut fresh0 = *zend_known_strings.offset(i_0 as isize);
        *fresh0 = zend_string_init_interned_permanent(
            known_strings[i_0 as usize],
            strlen(known_strings[i_0 as usize]),
            true_0 != 0,
        );
        (**zend_known_strings.offset(i_0 as isize)).gc.u.type_info = crate::zend_type_core::TypeInfo::new((**zend_known_strings.offset(i_0 as isize)).gc.u.type_info).with_bits_set(1 << 9).bits();
        i_0 = i_0.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_dtor() {
    zend_hash_destroy(&raw mut interned_strings_permanent);
    free(zend_known_strings as *mut ::core::ffi::c_void);
    zend_known_strings = ::core::ptr::null_mut::<*mut zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_finit_existing_interned(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut permanent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut was_fallible: bool = compiler_globals.interned_strings_fallible;
    compiler_globals.interned_strings_fallible = fallible;
    let mut ret: *mut zend_string = zend_string_init_existing_interned
        .expect("non-null function pointer")(str, len, permanent)
        as *mut zend_string;
    compiler_globals.interned_strings_fallible = was_fallible;
    return ret as *mut zend_string;
}
#[inline(always)]
pub unsafe extern "C" fn zend_interned_string_ht_lookup_ex(
    mut h: zend_ulong,
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut interned_strings: *mut HashTable,
) -> *mut zend_string {
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    nIndex = (h | (*interned_strings).nTableMask as zend_ulong) as uint32_t;
    idx = *(*interned_strings)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*interned_strings)
            .c2rust_unnamed
            .arData
            .offset(idx as isize);
        if (*p).h == h && crate::zend_type_core::value_is_nonzero(zend_string_equals_cstr((*p).key, str, size) as ::core::ffi::c_int) {
            return (*p).key as *mut zend_string;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[inline(always)]
pub unsafe extern "C" fn zend_interned_string_ht_lookup(
    mut str: *mut zend_string,
    mut interned_strings: *mut HashTable,
) -> *mut zend_string {
    let mut h: zend_ulong = (*str).h;
    let mut nIndex: uint32_t = 0;
    let mut idx: uint32_t = 0;
    let mut p: *mut Bucket = ::core::ptr::null_mut::<Bucket>();
    nIndex = (h | (*interned_strings).nTableMask as zend_ulong) as uint32_t;
    idx = *(*interned_strings)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    while idx != HT_INVALID_IDX {
        p = (*interned_strings)
            .c2rust_unnamed
            .arData
            .offset(idx as isize);
        if (*p).h == h && crate::zend_type_core::value_is_nonzero(zend_string_equal_content((*p).key, str) as ::core::ffi::c_int) {
            return (*p).key as *mut zend_string;
        }
        idx = (*p).val.u2.next;
    }
    return ::core::ptr::null_mut::<zend_string>();
}
#[inline(always)]
pub unsafe extern "C" fn zend_add_interned_string(
    mut str: *mut zend_string,
    mut interned_strings: *mut HashTable,
    mut flags: uint32_t,
) -> *mut zend_string {
    let mut val: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    zend_gc_set_refcount(&raw mut (*str).gc, 1 as uint32_t);
    (*str).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*str).gc.u.type_info).with_bits_set(((1 << 6) as u32 | flags) << GC_FLAGS_SHIFT).bits();
    let mut __z: *mut zval = &raw mut val;
    let mut __s: *mut zend_string = str;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    zend_hash_add_new(interned_strings, str as *mut zend_string, &raw mut val);
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_string_find_permanent(
    mut str: *mut zend_string,
) -> *mut zend_string {
    zend_string_hash_val(str as *mut zend_string);
    return zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent)
        as *mut zend_string;
}
pub unsafe extern "C" fn zend_init_string_for_interning(
    mut str: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    let mut flags: uint32_t =
        zval_gc_flags((*str).gc.u.type_info) & ZSTR_COPYABLE_CONCAT_PROPERTIES as uint32_t;
    let mut h: zend_ulong = (*str).h;
    zend_string_delref(str as *mut zend_string);
    str = zend_string_init(
        &raw mut (*str).val as *mut ::core::ffi::c_char,
        (*str).len,
        persistent,
    ) as *mut zend_string;
    (*str).gc.u.type_info = crate::zend_type_core::TypeInfo::new((*str).gc.u.type_info).with_bits_set(flags << GC_FLAGS_SHIFT).bits();
    (*str).h = h;
    return str;
}
pub unsafe extern "C" fn zend_new_interned_string_permanent(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::flags_any_set(zval_gc_flags((*str).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return str;
    }
    zend_string_hash_val(str as *mut zend_string);
    ret = zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    if zend_gc_refcount(&raw mut (*str).gc) > 1 as uint32_t {
        str = zend_init_string_for_interning(str, true_0 != 0);
    }
    return zend_add_interned_string(
        str,
        &raw mut interned_strings_permanent,
        IS_STR_PERMANENT as uint32_t,
    );
}
pub unsafe extern "C" fn zend_new_interned_string_request(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::flags_any_set(zval_gc_flags((*str).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return str;
    }
    zend_string_hash_val(str as *mut zend_string);
    ret = zend_interned_string_ht_lookup(str, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    ret = zend_interned_string_ht_lookup(str, &raw mut compiler_globals.interned_strings);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        zend_string_release(str as *mut zend_string);
        return ret;
    }
    if zend_gc_refcount(&raw mut (*str).gc) > 1 as uint32_t {
        str = zend_init_string_for_interning(str, false_0 != 0);
    }
    ret = zend_add_interned_string(
        str,
        &raw mut compiler_globals.interned_strings,
        0 as uint32_t,
    );
    return ret;
}
pub unsafe extern "C" fn zend_string_init_interned_permanent(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    ret = zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret = zend_string_init(str, size, permanent) as *mut zend_string;
    (*ret).h = h;
    return zend_add_interned_string(
        ret,
        &raw mut interned_strings_permanent,
        IS_STR_PERMANENT as uint32_t,
    );
}
pub unsafe extern "C" fn zend_string_init_existing_interned_permanent(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    let mut ret: *mut zend_string =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret = zend_string_finit(
        str,
        size,
        permanent,
        compiler_globals.interned_strings_fallible,
    ) as *mut zend_string;
    if crate::zend_type_core::ptr_is_absent(ret.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret).h = h;
    return ret;
}
pub unsafe extern "C" fn zend_string_init_interned_request(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    ret = zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut compiler_globals.interned_strings);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret = zend_string_init(str, size, permanent) as *mut zend_string;
    (*ret).h = h;
    return zend_add_interned_string(
        ret,
        &raw mut compiler_globals.interned_strings,
        0 as uint32_t,
    );
}
pub unsafe extern "C" fn zend_string_init_existing_interned_request(
    mut str: *const ::core::ffi::c_char,
    mut size: size_t,
    mut permanent: bool,
) -> *mut zend_string {
    let mut h: zend_ulong = zend_inline_hash_func(str, size);
    let mut ret: *mut zend_string =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut interned_strings_permanent);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret =
        zend_interned_string_ht_lookup_ex(h, str, size, &raw mut compiler_globals.interned_strings);
    if crate::zend_type_core::ptr_is_present(ret.is_null()) {
        return ret;
    }
    ret = zend_string_finit(
        str,
        size,
        permanent,
        compiler_globals.interned_strings_fallible,
    ) as *mut zend_string;
    if crate::zend_type_core::ptr_is_absent(ret.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret).h = h;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_activate() {
    zend_init_interned_strings_ht(
        &raw mut compiler_globals.interned_strings,
        false,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_deactivate() {
    zend_hash_destroy(&raw mut compiler_globals.interned_strings);
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_set_request_storage_handlers(
    mut handler: zend_new_interned_string_func_t,
    mut init_handler: zend_string_init_interned_func_t,
    mut init_existing_handler: zend_string_init_existing_interned_func_t,
) {
    interned_string_request_handler = handler;
    interned_string_init_request_handler = init_handler;
    interned_string_init_existing_request_handler = init_existing_handler;
}
#[no_mangle]
pub unsafe extern "C" fn zend_interned_strings_switch_storage(mut request: bool) {
    if request {
        zend_new_interned_string = interned_string_request_handler;
        zend_string_init_interned = interned_string_init_request_handler;
        zend_string_init_existing_interned = interned_string_init_existing_request_handler;
    } else {
        zend_new_interned_string = Some(
            zend_new_interned_string_permanent
                as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
        ) as zend_new_interned_string_func_t;
        zend_string_init_interned = Some(
            zend_string_init_interned_permanent
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ) as zend_string_init_interned_func_t;
        zend_string_init_existing_interned = Some(
            zend_string_init_existing_interned_permanent
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    bool,
                ) -> *mut zend_string,
        ) as zend_string_init_existing_interned_func_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn _vgr00000ZU_NONE_zend_string_equal_val(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return memcmp(
        &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw const (*s2).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s1).len,
    ) == 0;
}
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn zend_string_equal_val(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    // Fixup: the C original uses a hand-written x86_64 asm loop here, which
    // c2rust translated into an asm! block with invalid operand references.
    // The generic C branch (zend_string.c) is exactly this memcmp, and the
    // asm loop is semantically identical to it.
    return memcmp(
        &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        &raw const (*s2).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s1).len,
    ) == 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_concat2(
    mut str1: *const ::core::ffi::c_char,
    mut str1_len: size_t,
    mut str2: *const ::core::ffi::c_char,
    mut str2_len: size_t,
) -> *mut zend_string {
    let mut len: size_t = str1_len.wrapping_add(str2_len);
    let mut res: *mut zend_string =
        zend_string_alloc(len, false) as *mut zend_string;
    memcpy(
        &raw mut (*res).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str1 as *const ::core::ffi::c_void,
        str1_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char).offset(str1_len as isize)
            as *mut ::core::ffi::c_void,
        str2 as *const ::core::ffi::c_void,
        str2_len,
    );
    *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return res as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn zend_string_concat3(
    mut str1: *const ::core::ffi::c_char,
    mut str1_len: size_t,
    mut str2: *const ::core::ffi::c_char,
    mut str2_len: size_t,
    mut str3: *const ::core::ffi::c_char,
    mut str3_len: size_t,
) -> *mut zend_string {
    let mut len: size_t = str1_len.wrapping_add(str2_len).wrapping_add(str3_len);
    let mut res: *mut zend_string =
        zend_string_alloc(len, false) as *mut zend_string;
    memcpy(
        &raw mut (*res).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str1 as *const ::core::ffi::c_void,
        str1_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char).offset(str1_len as isize)
            as *mut ::core::ffi::c_void,
        str2 as *const ::core::ffi::c_void,
        str2_len,
    );
    memcpy(
        (&raw mut (*res).val as *mut ::core::ffi::c_char)
            .offset(str1_len as isize)
            .offset(str2_len as isize) as *mut ::core::ffi::c_void,
        str3 as *const ::core::ffi::c_void,
        str3_len,
    );
    *(&raw mut (*res).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return res as *mut zend_string;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);

// ---------------------------------------------------------------------------
// Fixups (hand-written): static inline functions from Zend/zend_string.h that
// c2rust did not emit because nothing in zend_string.c calls them.
// Faithful to the C originals.
// ---------------------------------------------------------------------------

#[inline(always)]
pub unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    // C (zend_string.h): if (!ZSTR_IS_INTERNED(s)) { GC_ADDREF(s); } return s;
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*s).gc.refcount = (*s).gc.refcount.wrapping_add(1);
    }
    s
}

#[inline(always)]
pub unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    // C (zend_string.h): if (ZSTR_IS_INTERNED(s)) return s;
    // else return zend_string_init(ZSTR_VAL(s), ZSTR_LEN(s), persistent);
    if crate::zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s;
    }
    zend_string_init(
        &raw const (*s).val as *const ::core::ffi::c_char,
        (*s).len,
        persistent,
    )
}
