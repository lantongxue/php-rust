// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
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
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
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
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_password_algo_register(
        _: *const ::core::ffi::c_char,
        _: *const php_password_algo,
    ) -> ::core::ffi::c_int;
    fn php_password_algo_find(_: *const zend_string) -> *const php_password_algo;
    fn crypto_pwhash_str_alg(
        out: *mut ::core::ffi::c_char,
        passwd: *const ::core::ffi::c_char,
        passwdlen: ::core::ffi::c_ulonglong,
        opslimit: ::core::ffi::c_ulonglong,
        memlimit: size_t,
        alg: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn crypto_pwhash_str_verify(
        str: *const ::core::ffi::c_char,
        passwd: *const ::core::ffi::c_char,
        passwdlen: ::core::ffi::c_ulonglong,
    ) -> ::core::ffi::c_int;
    fn crypto_pwhash_str_needs_rehash(
        str: *const ::core::ffi::c_char,
        opslimit: ::core::ffi::c_ulonglong,
        memlimit: size_t,
    ) -> ::core::ffi::c_int;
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
pub type zend_object_get_properties_for_t = php_zend_layout::NominalObjectGetPropertiesFor;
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
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;
pub type zend_ini_entry_def = _zend_ini_entry_def;
pub type _zend_ini_entry_def = php_zend_layout::ZendIniEntryDef<zend_ini_entry, zend_string>;
pub type zend_ini_entry = _zend_ini_entry;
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
pub type zend_object_compare_t = php_zend_layout::NominalObjectCompare;
pub type zend_object_do_operation_t = php_zend_layout::NominalObjectDoOperation;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t = php_zend_layout::NominalObjectGetDebugInfo;
pub type zend_object_count_elements_t = php_zend_layout::NominalObjectCountElements;
pub type zend_object_cast_t = php_zend_layout::NominalObjectCastObject;
pub type zend_object_get_class_name_t = php_zend_layout::NominalObjectGetClassName;
pub type zend_object_get_constructor_t = php_zend_layout::NominalObjectGetConstructor;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t = php_zend_layout::NominalObjectGetProperties;
pub type zend_object_unset_dimension_t = php_zend_layout::NominalObjectUnsetDimension;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t = php_zend_layout::NominalObjectWriteDimension;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t = php_zend_layout::NominalObjectCloneObj;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type _zend_constant = php_zend_layout::ZendConstant<zval, zend_string, HashTable>;
pub type zend_constant = _zend_constant;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_password_algo {
    pub name: *const ::core::ffi::c_char,
    pub hash: Option<
        unsafe extern "C" fn(*const zend_string, *mut zend_array) -> *mut zend_string,
    >,
    pub verify: Option<
        unsafe extern "C" fn(*const zend_string, *const zend_string) -> bool,
    >,
    pub needs_rehash: Option<
        unsafe extern "C" fn(*const zend_string, *mut zend_array) -> bool,
    >,
    pub get_info: Option<
        unsafe extern "C" fn(*mut zval, *const zend_string) -> ::core::ffi::c_int,
    >,
    pub valid: Option<unsafe extern "C" fn(*const zend_string) -> bool>,
}
pub type php_password_algo = _php_password_algo;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT
        & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING
    | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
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
    if (if false { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_init(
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false_0 != 0)
    };
}
pub const PHP_PASSWORD_ARGON2_MEMORY_COST: ::core::ffi::c_int = (64
    as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const PHP_PASSWORD_ARGON2_TIME_COST: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const crypto_pwhash_argon2i_ALG_ARGON2I13: ::core::ffi::c_int = 1
    as ::core::ffi::c_int;
pub const crypto_pwhash_argon2id_ALG_ARGON2ID13: ::core::ffi::c_int = 2
    as ::core::ffi::c_int;
pub const crypto_pwhash_argon2id_STRBYTES: ::core::ffi::c_uint = 128
    as ::core::ffi::c_uint;
pub const crypto_pwhash_argon2id_OPSLIMIT_MIN: ::core::ffi::c_uint = 1
    as ::core::ffi::c_uint;
pub const crypto_pwhash_argon2id_OPSLIMIT_MAX: ::core::ffi::c_uint = 4294967295
    as ::core::ffi::c_uint;
pub const crypto_pwhash_argon2id_MEMLIMIT_MIN: ::core::ffi::c_uint = 8192
    as ::core::ffi::c_uint;
pub const crypto_pwhash_ALG_ARGON2I13: ::core::ffi::c_int = crypto_pwhash_argon2i_ALG_ARGON2I13;
pub const crypto_pwhash_ALG_ARGON2ID13: ::core::ffi::c_int = crypto_pwhash_argon2id_ALG_ARGON2ID13;
pub const crypto_pwhash_STRBYTES: ::core::ffi::c_uint = crypto_pwhash_argon2id_STRBYTES;
pub const crypto_pwhash_OPSLIMIT_MIN: ::core::ffi::c_uint = crypto_pwhash_argon2id_OPSLIMIT_MIN;
pub const crypto_pwhash_OPSLIMIT_MAX: ::core::ffi::c_uint = crypto_pwhash_argon2id_OPSLIMIT_MAX;
pub const crypto_pwhash_MEMLIMIT_MIN: ::core::ffi::c_uint = crypto_pwhash_argon2id_MEMLIMIT_MIN;
pub const PHP_SODIUM_PWHASH_MEMLIMIT: ::core::ffi::c_int = PHP_PASSWORD_ARGON2_MEMORY_COST;
pub const PHP_SODIUM_PWHASH_OPSLIMIT: ::core::ffi::c_int = PHP_PASSWORD_ARGON2_TIME_COST;
#[inline]
unsafe extern "C" fn get_options(
    mut options: *mut zend_array,
    mut memlimit: *mut size_t,
    mut opslimit: *mut size_t,
) -> ::core::ffi::c_int {
    let mut opt: *mut zval = ::core::ptr::null_mut::<zval>();
    *opslimit = PHP_SODIUM_PWHASH_OPSLIMIT as size_t;
    *memlimit = (PHP_SODIUM_PWHASH_MEMLIMIT << 10 as ::core::ffi::c_int) as size_t;
    if php_zend_type_core::ptr_is_absent(options.is_null()) {
        return SUCCESS as ::core::ffi::c_int;
    }
    opt = zend_hash_str_find(
        options,
        b"memory_cost\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"memory_cost\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(opt.is_null()) {
        let mut smemlimit: zend_long = zval_get_long(opt);
        if php_zend_type_core::value_is_negative(smemlimit)
            || smemlimit
                < (crypto_pwhash_MEMLIMIT_MIN >> 10 as ::core::ffi::c_int) as zend_long
            || smemlimit as ::core::ffi::c_ulong
                > (if SIZE_MAX >= 4398046510080 as ::core::ffi::c_ulong {
                    4398046510080 as ::core::ffi::c_ulong
                } else {
                    (if SIZE_MAX >= 2147483648 as ::core::ffi::c_ulong {
                        2147483648 as ::core::ffi::c_uint
                    } else {
                        32768 as ::core::ffi::c_uint
                    }) as ::core::ffi::c_ulong
                }) >> 10 as ::core::ffi::c_int
        {
            zend_value_error(
                b"Memory cost is outside of allowed memory range\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        *memlimit = (smemlimit << 10 as ::core::ffi::c_int) as size_t;
    }
    opt = zend_hash_str_find(
        options,
        b"time_cost\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"time_cost\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(opt.is_null()) {
        *opslimit = zval_get_long(opt) as size_t;
        if *opslimit < crypto_pwhash_OPSLIMIT_MIN as size_t
            || *opslimit > crypto_pwhash_OPSLIMIT_MAX as size_t
        {
            zend_value_error(
                b"Time cost is outside of allowed time range\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    opt = zend_hash_str_find(
        options,
        b"threads\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"threads\0" as *const u8 as *const ::core::ffi::c_char),
    ) as *mut zval;
    if php_zend_type_core::ptr_is_present(opt.is_null()) && zval_get_long(opt) != 1 as zend_long {
        zend_value_error(
            b"A thread value other than 1 is not supported by this implementation\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sodium_argon2_hash(
    mut password: *const zend_string,
    mut options: *mut zend_array,
    mut alg: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut opslimit: size_t = 0;
    let mut memlimit: size_t = 0;
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if (*password).len >= 0xffffffff as ::core::ffi::c_uint as size_t {
        zend_value_error(
            b"Password is too long\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if get_options(options, &raw mut memlimit, &raw mut opslimit)
        == FAILURE as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    ret = zend_string_alloc(
        crypto_pwhash_STRBYTES.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
        false,
    ) as *mut zend_string;
    if crypto_pwhash_str_alg(
        &raw mut (*ret).val as *mut ::core::ffi::c_char,
        &raw const (*password).val as *const ::core::ffi::c_char,
        (*password).len as ::core::ffi::c_ulonglong,
        opslimit as ::core::ffi::c_ulonglong,
        memlimit,
        alg,
    ) != 0
    {
        zend_value_error(
            b"Unexpected failure hashing password\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_string_release(ret as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*ret).len = strlen(&raw mut (*ret).val as *mut ::core::ffi::c_char);
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset((*ret).len as isize) = 0
        as ::core::ffi::c_char;
    return ret;
}
unsafe extern "C" fn php_sodium_argon2_verify(
    mut password: *const zend_string,
    mut hash: *const zend_string,
) -> bool {
    if (*password).len >= 0xffffffff as ::core::ffi::c_uint as size_t
        || (*hash).len >= 0xffffffff as ::core::ffi::c_uint as size_t
    {
        return false;
    }
    return crypto_pwhash_str_verify(
        &raw const (*hash).val as *const ::core::ffi::c_char,
        &raw const (*password).val as *const ::core::ffi::c_char,
        (*password).len as ::core::ffi::c_ulonglong,
    ) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sodium_argon2_needs_rehash(
    mut hash: *const zend_string,
    mut options: *mut zend_array,
) -> bool {
    let mut opslimit: size_t = 0;
    let mut memlimit: size_t = 0;
    if get_options(options, &raw mut memlimit, &raw mut opslimit)
        == FAILURE as ::core::ffi::c_int
    {
        return true;
    }
    return crypto_pwhash_str_needs_rehash(
        &raw const (*hash).val as *const ::core::ffi::c_char,
        opslimit as ::core::ffi::c_ulonglong,
        memlimit,
    ) != 0;
}
unsafe extern "C" fn php_sodium_argon2_get_info(
    mut return_value: *mut zval,
    mut hash: *const zend_string,
) -> ::core::ffi::c_int {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut v: zend_long = 0 as zend_long;
    let mut threads: zend_long = 1 as zend_long;
    let mut memory_cost: zend_long = PHP_SODIUM_PWHASH_MEMLIMIT as zend_long;
    let mut time_cost: zend_long = PHP_SODIUM_PWHASH_OPSLIMIT as zend_long;
    if php_zend_type_core::ptr_is_absent(hash.is_null())
        || (*hash).len < ::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize
    {
        return FAILURE as ::core::ffi::c_int;
    }
    p = &raw const (*hash).val as *const ::core::ffi::c_char;
    if memcmp(
        p as *const ::core::ffi::c_void,
        b"$argon2i$\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        strlen(b"$argon2i$\0" as *const u8 as *const ::core::ffi::c_char),
    ) == 0
    {
        p = p
            .offset(
                strlen(b"$argon2i$\0" as *const u8 as *const ::core::ffi::c_char)
                    as isize,
            );
    } else if memcmp(
        p as *const ::core::ffi::c_void,
        b"$argon2id$\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        strlen(b"$argon2id$\0" as *const u8 as *const ::core::ffi::c_char),
    ) == 0
    {
        p = p
            .offset(
                strlen(b"$argon2id$\0" as *const u8 as *const ::core::ffi::c_char)
                    as isize,
            );
    } else {
        return FAILURE as ::core::ffi::c_int
    }
    sscanf(
        p,
        b"v=%ld$m=%ld,t=%ld,p=%ld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut v,
        &raw mut memory_cost,
        &raw mut time_cost,
        &raw mut threads,
    );
    add_assoc_long(
        return_value,
        b"memory_cost\0" as *const u8 as *const ::core::ffi::c_char,
        memory_cost,
    );
    add_assoc_long(
        return_value,
        b"time_cost\0" as *const u8 as *const ::core::ffi::c_char,
        time_cost,
    );
    add_assoc_long(
        return_value,
        b"threads\0" as *const u8 as *const ::core::ffi::c_char,
        threads,
    );
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sodium_argon2i_hash(
    mut password: *const zend_string,
    mut options: *mut zend_array,
) -> *mut zend_string {
    return php_sodium_argon2_hash(password, options, crypto_pwhash_ALG_ARGON2I13);
}
static mut sodium_algo_argon2i: php_password_algo = unsafe {
    _php_password_algo {
        name: b"argon2i\0" as *const u8 as *const ::core::ffi::c_char,
        hash: Some(
            php_sodium_argon2i_hash
                as unsafe extern "C" fn(
                    *const zend_string,
                    *mut zend_array,
                ) -> *mut zend_string,
        ),
        verify: Some(
            php_sodium_argon2_verify
                as unsafe extern "C" fn(*const zend_string, *const zend_string) -> bool,
        ),
        needs_rehash: Some(
            php_sodium_argon2_needs_rehash
                as unsafe extern "C" fn(*const zend_string, *mut zend_array) -> bool,
        ),
        get_info: Some(
            php_sodium_argon2_get_info
                as unsafe extern "C" fn(
                    *mut zval,
                    *const zend_string,
                ) -> ::core::ffi::c_int,
        ),
        valid: None,
    }
};
unsafe extern "C" fn php_sodium_argon2id_hash(
    mut password: *const zend_string,
    mut options: *mut zend_array,
) -> *mut zend_string {
    return php_sodium_argon2_hash(password, options, crypto_pwhash_ALG_ARGON2ID13);
}
static mut sodium_algo_argon2id: php_password_algo = unsafe {
    _php_password_algo {
        name: b"argon2id\0" as *const u8 as *const ::core::ffi::c_char,
        hash: Some(
            php_sodium_argon2id_hash
                as unsafe extern "C" fn(
                    *const zend_string,
                    *mut zend_array,
                ) -> *mut zend_string,
        ),
        verify: Some(
            php_sodium_argon2_verify
                as unsafe extern "C" fn(*const zend_string, *const zend_string) -> bool,
        ),
        needs_rehash: Some(
            php_sodium_argon2_needs_rehash
                as unsafe extern "C" fn(*const zend_string, *mut zend_array) -> bool,
        ),
        get_info: Some(
            php_sodium_argon2_get_info
                as unsafe extern "C" fn(
                    *mut zval,
                    *const zend_string,
                ) -> ::core::ffi::c_int,
        ),
        valid: None,
    }
};
#[no_mangle]
pub unsafe extern "C" fn zm_startup_sodium_password_hash(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    let mut argon2i: *mut zend_string = zend_string_init(
        b"argon2i\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"argon2i\0" as *const u8 as *const ::core::ffi::c_char),
        true,
    ) as *mut zend_string;
    if !php_password_algo_find(argon2i).is_null() {
        zend_string_release(argon2i as *mut zend_string);
        return SUCCESS;
    }
    zend_string_release(argon2i as *mut zend_string);
    register_sodium_pwhash_symbols(module_number);
    if FAILURE as ::core::ffi::c_int
        == php_password_algo_register(
            b"argon2i\0" as *const u8 as *const ::core::ffi::c_char,
            &raw const sodium_algo_argon2i,
        )
    {
        return FAILURE;
    }
    if FAILURE as ::core::ffi::c_int
        == php_password_algo_register(
            b"argon2id\0" as *const u8 as *const ::core::ffi::c_char,
            &raw const sodium_algo_argon2id,
        )
    {
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn register_sodium_pwhash_symbols(
    mut module_number: ::core::ffi::c_int,
) {
    zend_register_string_constant(
        b"PASSWORD_ARGON2I\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"argon2i\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PASSWORD_ARGON2ID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"argon2id\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PASSWORD_ARGON2_DEFAULT_MEMORY_COST\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
            .wrapping_sub(1 as size_t),
        ((64 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PASSWORD_ARGON2_DEFAULT_TIME_COST\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
            .wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PASSWORD_ARGON2_DEFAULT_THREADS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PASSWORD_ARGON2_PROVIDER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"sodium\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
