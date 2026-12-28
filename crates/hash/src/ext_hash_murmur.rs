// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_hash_serialize(
        context: *const php_hashcontext_object,
        magic: *mut zend_long,
        zv: *mut zval,
    ) -> hash_spec_result;
    fn php_hash_unserialize(
        context: *mut php_hashcontext_object,
        magic: zend_long,
        zv: *const zval,
    ) -> hash_spec_result;
    fn PMurHash128x64_Process(
        ph: *mut uint64_t,
        pcarry: *mut uint64_t,
        key: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    );
    fn PMurHash128x64_Result(
        ph: *const uint64_t,
        pcarry: *const uint64_t,
        total_length: uint32_t,
        out: *mut uint64_t,
    );
    fn PMurHash128x86_Process(
        ph: *mut uint32_t,
        pcarry: *mut uint32_t,
        key: *const ::core::ffi::c_void,
        len: ::core::ffi::c_int,
    );
    fn PMurHash128x86_Result(
        ph: *const uint32_t,
        pcarry: *const uint32_t,
        total_length: uint32_t,
        out: *mut uint32_t,
    );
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
pub type hash_spec_result = ::core::ffi::c_int;
pub const CONTEXT_VALIDATION_FAILURE: hash_spec_result = -2000;
pub const BYTE_OFFSET_POS_ERROR: hash_spec_result = -1000;
pub const WRONG_CONTEXT_SIZE: hash_spec_result = -999;
pub const HASH_SPEC_FAILURE: hash_spec_result = -1;
pub const HASH_SPEC_SUCCESS: hash_spec_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hashcontext_object {
    pub ops: *const php_hash_ops,
    pub context: *mut ::core::ffi::c_void,
    pub options: zend_long,
    pub key: *mut ::core::ffi::c_uchar,
    pub std: zend_object,
}
pub type php_hash_ops = _php_hash_ops;
pub type _php_hash_ops = php_zend_layout::PhpHashOps<php_hash_init_func_t, php_hash_update_func_t, php_hash_final_func_t, php_hash_copy_func_t, php_hash_serialize_func_t, php_hash_unserialize_func_t>;

pub type php_hash_unserialize_func_t = Option<
    unsafe extern "C" fn(*mut php_hashcontext_object, zend_long, *const zval) -> hash_spec_result,
>;
pub type php_hashcontext_object = _php_hashcontext_object;
pub type php_hash_serialize_func_t = Option<
    unsafe extern "C" fn(
        *const php_hashcontext_object,
        *mut zend_long,
        *mut zval,
    ) -> hash_spec_result,
>;
pub type php_hash_copy_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_result,
>;
pub type php_hash_final_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut ::core::ffi::c_void) -> ()>;
pub type php_hash_update_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_uchar, size_t) -> (),
>;
pub type php_hash_init_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3A_CTX {
    pub h: uint32_t,
    pub carry: uint32_t,
    pub len: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3C_CTX {
    pub h: [uint32_t; 4],
    pub carry: [uint32_t; 4],
    pub len: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PHP_MURMUR3F_CTX {
    pub h: [uint64_t; 2],
    pub carry: [uint64_t; 2],
    pub len: uint32_t,
}
pub const IS_LONG: ::core::ffi::c_int = 4;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_deref(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
}
#[no_mangle]
pub static mut php_hash_murmur3a_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AInit(
    mut ctx: *mut PHP_MURMUR3A_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                (*ctx).h = (*seed).value.lval as uint32_t;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                (*ctx).h = 0 as uint32_t;
            }
        } else {
            (*ctx).h = 0 as uint32_t;
        }
    } else {
        (*ctx).h = 0 as uint32_t;
    }
    (*ctx).carry = 0 as uint32_t;
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AUpdate(
    mut ctx: *mut PHP_MURMUR3A_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    let input = if php_zend_type_core::value_is_zero(len) {
        &[]
    } else {
        // Zend provides a readable hash update buffer for the duration of this callback.
        ::core::slice::from_raw_parts(in_0, len)
    };
    ((*ctx).h, (*ctx).carry) =
        php_hash_algorithms::murmur3a::update((*ctx).h, (*ctx).carry, input);
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3AFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3A_CTX,
) {
    (*ctx).h = php_hash_algorithms::murmur3a::finish((*ctx).h, (*ctx).carry, (*ctx).len);
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 24 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 16 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        ((*ctx).h >> 8 as ::core::ffi::c_int & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        ((*ctx).h & 0xff as uint32_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3ACopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3A_CTX,
    mut copy_context: *mut PHP_MURMUR3A_CTX,
) -> zend_result {
    (*copy_context).h = (*orig_context).h;
    (*copy_context).carry = (*orig_context).carry;
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_murmur3c_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CInit(
    mut ctx: *mut PHP_MURMUR3C_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                let mut _seed: uint32_t = (*seed).value.lval as uint32_t;
                (*ctx).h[0 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[1 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[2 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[3 as ::core::ffi::c_int as usize] = _seed;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                memset(
                    &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
                );
            }
        } else {
            memset(
                &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
            );
        }
    } else {
        memset(
            &raw mut (*ctx).h as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
        );
    }
    memset(
        &raw mut (*ctx).carry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CUpdate(
    mut ctx: *mut PHP_MURMUR3C_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    PMurHash128x86_Process(
        &raw mut (*ctx).h as *mut uint32_t,
        &raw mut (*ctx).carry as *mut uint32_t,
        in_0 as *const ::core::ffi::c_void,
        len as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3C_CTX,
) {
    let mut h: [uint32_t; 4] = [
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
        0 as ::core::ffi::c_int as uint32_t,
    ];
    PMurHash128x86_Result(
        &raw mut (*ctx).h as *mut uint32_t as *const uint32_t,
        &raw mut (*ctx).carry as *mut uint32_t as *const uint32_t,
        (*ctx).len,
        &raw mut h as *mut uint32_t,
    );
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(4 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(5 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(6 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(7 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(8 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(9 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(10 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(11 as ::core::ffi::c_int as isize) =
        (h[2 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
    *digest.offset(12 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(13 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(14 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint32_t)
            as ::core::ffi::c_uchar;
    *digest.offset(15 as ::core::ffi::c_int as isize) =
        (h[3 as ::core::ffi::c_int as usize] & 0xff as uint32_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3CCopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3C_CTX,
    mut copy_context: *mut PHP_MURMUR3C_CTX,
) -> zend_result {
    memcpy(
        &raw mut (*copy_context).h as *mut ::core::ffi::c_void,
        &raw const (*orig_context).h as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    memcpy(
        &raw mut (*copy_context).carry as *mut ::core::ffi::c_void,
        &raw const (*orig_context).carry as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 4]>() as size_t,
    );
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
#[no_mangle]
pub static mut php_hash_murmur3f_ops: php_hash_ops = _php_hash_ops {
    algo: ::core::ptr::null::<::core::ffi::c_char>(),
    hash_init: None,
    hash_update: None,
    hash_final: None,
    hash_copy: None,
    hash_serialize: None,
    hash_unserialize: None,
    serialize_spec: ::core::ptr::null::<::core::ffi::c_char>(),
    digest_size: 0,
    block_size: 0,
    context_size: 0,
    is_crypto: [0; 1],
    c2rust_padding: [0; 7],
    context_align: 0,
};
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FInit(
    mut ctx: *mut PHP_MURMUR3F_CTX,
    mut args: *mut HashTable,
) {
    if php_zend_type_core::ptr_is_present(args.is_null()) {
        let mut seed: *mut zval = zend_hash_str_find_deref(
            args,
            b"seed\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(seed.is_null()) {
            if IS_LONG == zval_get_type(seed) as ::core::ffi::c_int {
                let mut _seed: uint64_t = (*seed).value.lval as uint64_t;
                (*ctx).h[0 as ::core::ffi::c_int as usize] = _seed;
                (*ctx).h[1 as ::core::ffi::c_int as usize] = _seed;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_DEPRECATED,
                    b"Passing a seed of a type other than int is deprecated because it is the same as setting the seed to 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                memset(
                    &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
                );
            }
        } else {
            memset(
                &raw mut (*ctx).h as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
            );
        }
    } else {
        memset(
            &raw mut (*ctx).h as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
        );
    }
    memset(
        &raw mut (*ctx).carry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    (*ctx).len = 0 as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FUpdate(
    mut ctx: *mut PHP_MURMUR3F_CTX,
    mut in_0: *const ::core::ffi::c_uchar,
    mut len: size_t,
) {
    (*ctx).len = ((*ctx).len as size_t).wrapping_add(len) as uint32_t as uint32_t;
    PMurHash128x64_Process(
        &raw mut (*ctx).h as *mut uint64_t,
        &raw mut (*ctx).carry as *mut uint64_t,
        in_0 as *const ::core::ffi::c_void,
        len as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FFinal(
    mut digest: *mut ::core::ffi::c_uchar,
    mut ctx: *mut PHP_MURMUR3F_CTX,
) {
    let mut h: [uint64_t; 2] = [
        0 as ::core::ffi::c_int as uint64_t,
        0 as ::core::ffi::c_int as uint64_t,
    ];
    PMurHash128x64_Result(
        &raw mut (*ctx).h as *mut uint64_t as *const uint64_t,
        &raw mut (*ctx).carry as *mut uint64_t as *const uint64_t,
        (*ctx).len,
        &raw mut h as *mut uint64_t,
    );
    *digest.offset(0 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 56 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(1 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(2 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(3 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(4 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(5 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(6 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(7 as ::core::ffi::c_int as isize) =
        (h[0 as ::core::ffi::c_int as usize] & 0xff as uint64_t) as ::core::ffi::c_uchar;
    *digest.offset(8 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 56 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(9 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 48 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(10 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 40 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(11 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 32 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(12 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 24 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(13 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 16 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(14 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] >> 8 as ::core::ffi::c_int & 0xff as uint64_t)
            as ::core::ffi::c_uchar;
    *digest.offset(15 as ::core::ffi::c_int as isize) =
        (h[1 as ::core::ffi::c_int as usize] & 0xff as uint64_t) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn PHP_MURMUR3FCopy(
    mut ops: *const php_hash_ops,
    mut orig_context: *const PHP_MURMUR3F_CTX,
    mut copy_context: *mut PHP_MURMUR3F_CTX,
) -> zend_result {
    memcpy(
        &raw mut (*copy_context).h as *mut ::core::ffi::c_void,
        &raw const (*orig_context).h as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    memcpy(
        &raw mut (*copy_context).carry as *mut ::core::ffi::c_void,
        &raw const (*orig_context).carry as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint64_t; 2]>() as size_t,
    );
    (*copy_context).len = (*orig_context).len;
    return SUCCESS;
}
pub const PHP_MURMUR3A_SPEC: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"lll\0") };
pub const PHP_MURMUR3C_SPEC: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"lllllllll\0") };
pub const PHP_MURMUR3F_SPEC: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"qqqql\0") };
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    php_hash_murmur3a_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3a\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3A_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3AInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3A_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3A_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3AUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3A_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3A_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3AFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3A_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3A_CTX,
                        *mut PHP_MURMUR3A_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3ACopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3A_CTX,
                        *mut PHP_MURMUR3A_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3A_SPEC.as_ptr(),
            digest_size: 4 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3A_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_murmur3c_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3c\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3C_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3CInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3C_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3C_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3CUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3C_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3C_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3CFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3C_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3C_CTX,
                        *mut PHP_MURMUR3C_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3CCopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3C_CTX,
                        *mut PHP_MURMUR3C_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3C_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 4 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3C_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
    php_hash_murmur3f_ops = {
        let mut init = _php_hash_ops {
            is_crypto: [0; 1],
            c2rust_padding: [0; 7],
            algo: b"murmur3f\0" as *const u8 as *const ::core::ffi::c_char,
            hash_init: ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut PHP_MURMUR3F_CTX, *mut HashTable) -> ()>,
                php_hash_init_func_t,
            >(Some(
                PHP_MURMUR3FInit
                    as unsafe extern "C" fn(*mut PHP_MURMUR3F_CTX, *mut HashTable) -> (),
            )),
            hash_update: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut PHP_MURMUR3F_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
                >,
                php_hash_update_func_t,
            >(Some(
                PHP_MURMUR3FUpdate
                    as unsafe extern "C" fn(
                        *mut PHP_MURMUR3F_CTX,
                        *const ::core::ffi::c_uchar,
                        size_t,
                    ) -> (),
            )),
            hash_final: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3F_CTX) -> (),
                >,
                php_hash_final_func_t,
            >(Some(
                PHP_MURMUR3FFinal
                    as unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut PHP_MURMUR3F_CTX) -> (),
            )),
            hash_copy: ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3F_CTX,
                        *mut PHP_MURMUR3F_CTX,
                    ) -> zend_result,
                >,
                php_hash_copy_func_t,
            >(Some(
                PHP_MURMUR3FCopy
                    as unsafe extern "C" fn(
                        *const php_hash_ops,
                        *const PHP_MURMUR3F_CTX,
                        *mut PHP_MURMUR3F_CTX,
                    ) -> zend_result,
            )),
            hash_serialize: Some(
                php_hash_serialize
                    as unsafe extern "C" fn(
                        *const php_hashcontext_object,
                        *mut zend_long,
                        *mut zval,
                    ) -> hash_spec_result,
            ),
            hash_unserialize: Some(
                php_hash_unserialize
                    as unsafe extern "C" fn(
                        *mut php_hashcontext_object,
                        zend_long,
                        *const zval,
                    ) -> hash_spec_result,
            ),
            serialize_spec: PHP_MURMUR3F_SPEC.as_ptr(),
            digest_size: 16 as size_t,
            block_size: 8 as size_t,
            context_size: ::core::mem::size_of::<PHP_MURMUR3F_CTX>() as size_t,
            context_align: 0 as size_t,
        };
        init.set_is_crypto(0 as ::core::ffi::c_uint);
        init
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
