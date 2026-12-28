#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
// Opaque C types (round 14): c2rust emitted these as extern
// types, which need nightly `extern_types`. They are only ever
// used behind pointers (via the `pub type X = ...` aliases
// below), so zero-sized structs are exactly equivalent.
pub struct _zend_unserialize_data { _private: [u8; 0] }
pub struct _zend_serialize_data { _private: [u8; 0] }

extern "C" {
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
    static mut random_ce_Random_RandomException: *mut zend_class_entry;
    fn php_random_range(
        engine: php_random_algo_with_state,
        min: zend_long,
        max: zend_long,
    ) -> zend_long;
    fn php_random_bin2hex_le(ptr: *const ::core::ffi::c_void, len: size_t) -> *mut zend_string;
    fn php_random_hex2bin_le(hexstr: *mut zend_string, dest: *mut ::core::ffi::c_void) -> bool;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
}
pub type __uint128_t = u128;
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
pub type php_random_uint128_t = __uint128_t;
pub type _php_random_status_state_pcgoneseq128xslrr64 = php_zend_layout::PhpRandomStatusStatePcgoneseq128xslrr64<php_random_uint128_t>;
pub type php_random_status_state_pcgoneseq128xslrr64 = _php_random_status_state_pcgoneseq128xslrr64;
pub type _php_random_result = php_zend_layout::PhpRandomResult;
pub type php_random_result = _php_random_result;
pub type _php_random_algo = php_zend_layout::PhpRandomAlgo<HashTable, php_random_result>;
pub type php_random_algo = _php_random_algo;
pub type _php_random_algo_with_state = php_zend_layout::PhpRandomAlgoWithState<php_random_algo>;
pub type php_random_algo_with_state = _php_random_algo_with_state;
pub type _php_random_engine = php_zend_layout::PhpRandomEngine<php_random_algo_with_state, zend_object>;
pub type php_random_engine = _php_random_engine;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = false;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = true;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_or_long(
    mut arg: *mut zval,
    mut dest_str: *mut *mut zend_string,
    mut dest_long: *mut zend_long,
    mut is_null: *mut bool,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if allow_null {
        *is_null = false;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *dest_long = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest_str = ::core::ptr::null_mut::<zend_string>();
        *is_null = true;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num);
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline]
unsafe extern "C" fn php_random_bytes_throw(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, true_0 != 0);
}
#[inline]
unsafe extern "C" fn php_random_uint128_hi(mut num: php_random_uint128_t) -> uint64_t {
    return (num >> 64 as ::core::ffi::c_int) as uint64_t;
}
#[inline]
unsafe extern "C" fn php_random_uint128_lo(mut num: php_random_uint128_t) -> uint64_t {
    return num as uint64_t;
}
#[inline]
unsafe extern "C" fn php_random_uint128_constant(
    mut hi: uint64_t,
    mut lo: uint64_t,
) -> php_random_uint128_t {
    let mut r: php_random_uint128_t = 0;
    r = ((hi as php_random_uint128_t) << 64 as ::core::ffi::c_int)
        .wrapping_add(lo as php_random_uint128_t);
    return r;
}
#[inline]
unsafe extern "C" fn php_random_uint128_add(
    mut num1: php_random_uint128_t,
    mut num2: php_random_uint128_t,
) -> php_random_uint128_t {
    return num1.wrapping_add(num2);
}
#[inline]
unsafe extern "C" fn php_random_uint128_multiply(
    mut num1: php_random_uint128_t,
    mut num2: php_random_uint128_t,
) -> php_random_uint128_t {
    return num1.wrapping_mul(num2);
}
#[inline]
unsafe extern "C" fn php_random_pcgoneseq128xslrr64_rotr64(
    mut num: php_random_uint128_t,
) -> uint64_t {
    let v: uint64_t = (num >> 64 as ::core::ffi::c_uint) as uint64_t ^ num as uint64_t;
    let s: uint64_t = (num >> 122 as ::core::ffi::c_uint) as uint64_t;
    return v >> s | v << (s.wrapping_neg() & 63 as uint64_t);
}
#[inline]
unsafe extern "C" fn php_random_engine_from_obj(
    mut object: *mut zend_object,
) -> *mut php_random_engine {
    return (object as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut php_random_engine;
}
#[inline]
unsafe extern "C" fn step(mut s: *mut php_random_status_state_pcgoneseq128xslrr64) {
    (*s).state = php_random_uint128_add(
        php_random_uint128_multiply(
            (*s).state,
            php_random_uint128_constant(
                2549297995355413924 as uint64_t,
                4865540595714422341 as uint64_t,
            ),
        ),
        php_random_uint128_constant(
            6364136223846793005 as uint64_t,
            1442695040888963407 as uint64_t,
        ),
    );
}
#[inline]
// Round 489: non-static in C (ext/random/php_random.h); ext/session
// calls it, so export it like the other cross-TU symbols.
#[no_mangle]
pub unsafe extern "C" fn php_random_pcgoneseq128xslrr64_seed128(
    mut s: *mut php_random_status_state_pcgoneseq128xslrr64,
    mut seed: php_random_uint128_t,
) {
    (*s).state = php_random_uint128_constant(0 as uint64_t, 0 as uint64_t);
    step(s);
    (*s).state = php_random_uint128_add((*s).state, seed);
    step(s);
}
unsafe extern "C" fn generate(mut state: *mut ::core::ffi::c_void) -> php_random_result {
    let mut s: *mut php_random_status_state_pcgoneseq128xslrr64 =
        state as *mut php_random_status_state_pcgoneseq128xslrr64;
    step(s);
    return _php_random_result {
        result: php_random_pcgoneseq128xslrr64_rotr64((*s).state),
        size: ::core::mem::size_of::<uint64_t>() as size_t,
    };
}
unsafe extern "C" fn range(
    mut state: *mut ::core::ffi::c_void,
    mut min: zend_long,
    mut max: zend_long,
) -> zend_long {
    return php_random_range(
        _php_random_algo_with_state {
            algo: &raw const php_random_algo_pcgoneseq128xslrr64,
            state: state,
        },
        min,
        max,
    );
}
unsafe extern "C" fn serialize(
    mut state: *mut ::core::ffi::c_void,
    mut data: *mut HashTable,
) -> bool {
    let mut s: *mut php_random_status_state_pcgoneseq128xslrr64 =
        state as *mut php_random_status_state_pcgoneseq128xslrr64;
    let mut u: uint64_t = 0;
    let mut z: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    u = php_random_uint128_hi((*s).state);
    let mut __z: *mut zval = &raw mut z;
    let mut __s: *mut zend_string = php_random_bin2hex_le(
        &raw mut u as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>() as size_t,
    );
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_hash_next_index_insert(data, &raw mut z);
    u = php_random_uint128_lo((*s).state);
    let mut __z_0: *mut zval = &raw mut z;
    let mut __s_0: *mut zend_string = php_random_bin2hex_le(
        &raw mut u as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>() as size_t,
    );
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    zend_hash_next_index_insert(data, &raw mut z);
    return true_0 != 0;
}
unsafe extern "C" fn unserialize(
    mut state: *mut ::core::ffi::c_void,
    mut data: *mut HashTable,
) -> bool {
    let mut s: *mut php_random_status_state_pcgoneseq128xslrr64 =
        state as *mut php_random_status_state_pcgoneseq128xslrr64;
    let mut u: [uint64_t; 2] = [0; 2];
    let mut t: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_hash_num_elements(data) != 2 as uint32_t {
        return false_0 != 0;
    }
    let mut i: uint32_t = 0 as uint32_t;
    while i < 2 as uint32_t {
        t = zend_hash_index_find(data, i as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(t.is_null())
            || zval_get_type(t) as ::core::ffi::c_int != IS_STRING
            || (*(*t).value.str_0).len
                != (2 as usize).wrapping_mul(::core::mem::size_of::<uint64_t>() as usize)
        {
            return false_0 != 0;
        }
        if !php_random_hex2bin_le(
            (*t).value.str_0 as *mut zend_string,
            (&raw mut u as *mut uint64_t).offset(i as isize) as *mut uint64_t
                as *mut ::core::ffi::c_void,
        ) {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    (*s).state = php_random_uint128_constant(
        u[0 as ::core::ffi::c_int as usize],
        u[1 as ::core::ffi::c_int as usize],
    );
    return true_0 != 0;
}
#[no_mangle]
pub static mut php_random_algo_pcgoneseq128xslrr64: php_random_algo = unsafe {
    _php_random_algo {
        state_size: ::core::mem::size_of::<php_random_status_state_pcgoneseq128xslrr64>() as size_t,
        generate: Some(
            generate as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> php_random_result,
        ),
        range: Some(
            range
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    zend_long,
                    zend_long,
                ) -> zend_long,
        ),
        serialize: Some(
            serialize as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
        ),
        unserialize: Some(
            unserialize as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> bool,
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn php_random_pcgoneseq128xslrr64_advance(
    mut state: *mut php_random_status_state_pcgoneseq128xslrr64,
    mut advance: uint64_t,
) {
    let mut cur_mult: php_random_uint128_t = php_random_uint128_constant(
        2549297995355413924 as uint64_t,
        4865540595714422341 as uint64_t,
    );
    let mut cur_plus: php_random_uint128_t = php_random_uint128_constant(
        6364136223846793005 as uint64_t,
        1442695040888963407 as uint64_t,
    );
    let mut acc_mult: php_random_uint128_t =
        php_random_uint128_constant(0 as uint64_t, 1 as uint64_t);
    let mut acc_plus: php_random_uint128_t =
        php_random_uint128_constant(0 as uint64_t, 0 as uint64_t);
    while php_zend_type_core::value_is_positive(advance) {
        if advance & 1 as uint64_t != 0 {
            acc_mult = php_random_uint128_multiply(acc_mult, cur_mult);
            acc_plus =
                php_random_uint128_add(php_random_uint128_multiply(acc_plus, cur_mult), cur_plus);
        }
        cur_plus = php_random_uint128_multiply(
            php_random_uint128_add(
                cur_mult,
                php_random_uint128_constant(0 as uint64_t, 1 as uint64_t),
            ),
            cur_plus,
        );
        cur_mult = php_random_uint128_multiply(cur_mult, cur_mult);
        advance = advance.wrapping_div(2 as uint64_t);
    }
    (*state).state = php_random_uint128_add(
        php_random_uint128_multiply(acc_mult, (*state).state),
        acc_plus,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zim_Random_Engine_PcgOneseq128XslRr64___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut engine: php_random_algo_with_state =
        (*php_random_engine_from_obj((*execute_data).This.value.obj as *mut zend_object)).engine;
    let mut state: *mut php_random_status_state_pcgoneseq128xslrr64 =
        engine.state as *mut php_random_status_state_pcgoneseq128xslrr64;
    let mut str_seed: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut int_seed: zend_long = 0 as zend_long;
    let mut seed_is_null: bool = true_0 != 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_45: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = true;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_45 = 13460095289871124136;
            } else {
                current_block_45 = 18317007320854588510;
            }
        } else {
            current_block_45 = 18317007320854588510;
        }
        match current_block_45 {
            13460095289871124136 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str_or_long(
                    _arg,
                    &raw mut str_seed,
                    &raw mut int_seed,
                    &raw mut seed_is_null,
                    true,
                    _i,
                )
                {
                    _expected_type = (if true {
                        Z_EXPECTED_STRING_OR_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING_OR_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if seed_is_null {
        let mut s: php_random_uint128_t = 0;
        if php_random_bytes_throw(
            &raw mut s as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<php_random_uint128_t>() as size_t,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            zend_throw_exception(
                random_ce_Random_RandomException,
                b"Failed to generate a random seed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return;
        }
        php_random_pcgoneseq128xslrr64_seed128(state, s);
    } else if php_zend_type_core::ptr_is_present(str_seed.is_null()) {
        if (*str_seed).len == 16 as size_t {
            let mut t: [uint64_t; 2] = [0; 2];
            let mut i: uint32_t = 0 as uint32_t;
            while i < 2 as uint32_t {
                t[i as usize] = 0 as uint64_t;
                let mut j: uint32_t = 0 as uint32_t;
                while j < 8 as uint32_t {
                    t[i as usize] = t[i as usize].wrapping_add(
                        (*(&raw mut (*str_seed).val as *mut ::core::ffi::c_char)
                            .offset(i.wrapping_mul(8 as uint32_t).wrapping_add(j) as isize)
                            as ::core::ffi::c_uchar as uint64_t)
                            << j.wrapping_mul(8 as uint32_t),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            php_random_pcgoneseq128xslrr64_seed128(
                state,
                php_random_uint128_constant(
                    t[0 as ::core::ffi::c_int as usize],
                    t[1 as ::core::ffi::c_int as usize],
                ),
            );
        } else {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be a 16 byte (128 bit) string\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    } else {
        php_random_pcgoneseq128xslrr64_seed128(
            state,
            php_random_uint128_constant(0 as uint64_t, int_seed as uint64_t),
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zim_Random_Engine_PcgOneseq128XslRr64_jump(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut engine: php_random_algo_with_state =
        (*php_random_engine_from_obj((*execute_data).This.value.obj as *mut zend_object)).engine;
    let mut state: *mut php_random_status_state_pcgoneseq128xslrr64 =
        engine.state as *mut php_random_status_state_pcgoneseq128xslrr64;
    let mut advance: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 26972500619410423;
            }
        } else {
            current_block_42 = 26972500619410423;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut advance,
                    &raw mut _dummy,
                    false,
                    _i,
                )
                {
                    _expected_type = (if false {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if (php_zend_type_core::value_is_negative(advance)) {
        zend_argument_value_error(
            1 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    php_random_pcgoneseq128xslrr64_advance(state, advance as uint64_t);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
