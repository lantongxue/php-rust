// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

extern "C" {
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strspn(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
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
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_3 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_4 = php_zend_layout::ZendValueWw;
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
pub type C2RustUnnamed_5 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_6 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_8 = php_zend_layout::ZendArrayUV;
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
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassCreateObject;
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
pub type C2RustUnnamed_14 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_15 = php_zend_layout::NominalFunctionCommon;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct special_forms_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: uint8_t,
    pub order: ::core::ffi::c_int,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    let mut current_block_3: u64;
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        current_block_3 = 18088007599891946824;
    } else {
        current_block_3 = 4644295000439058019;
    }
    match current_block_3 {
        18088007599891946824 => {
            (*p).refcount = (*p).refcount.wrapping_sub(1);
        }
        _ => {}
    };
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    let mut current_block_10: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
    {
        current_block_10 = 18088007599891946824;
    } else {
        current_block_10 = 9188997750422900590;
    }
    match current_block_10 {
        9188997750422900590 => {
            let mut current_block_9: u64;
            if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                current_block_9 = 8258075665625361029;
            } else {
                current_block_9 = 4988723283678924448;
            }
            match current_block_9 {
                4988723283678924448 => {
                    let mut current_block_7: u64;
                    if frameless {
                        current_block_7 = 715039052867723359;
                    } else {
                        current_block_7 = 735147466149431745;
                    }
                    match current_block_7 {
                        735147466149431745 => {
                            return zend_parse_arg_str_slow(arg, dest, arg_num);
                        }
                        _ => return zend_flf_parse_arg_str_slow(arg, dest, arg_num),
                    }
                }
                _ => {
                    *dest = ::core::ptr::null_mut::<zend_string>();
                }
            }
        }
        _ => {
            *dest = (*arg).value.str_0 as *mut zend_string;
        }
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block_1: u64;
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return false,
    }
    let mut current_block_8: u64;
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null())
    {
        current_block_8 = 14916268686031723178;
    } else {
        current_block_8 = 14155750587950065367;
    }
    match current_block_8 {
        14155750587950065367 => {
            *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
            *dest_len = (*str).len;
        }
        _ => {
            *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
            *dest_len = 0 as size_t;
        }
    }
    return true;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
// Pure-Rust line: canonicalize/compare logic lives in the
// forbid(unsafe_code) versioning_core; these adapters own the C-string
// allocation and pass the locale ctype predicates through.
#[no_mangle]
pub unsafe extern "C" fn php_canonicalize_version(
    version: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let len = strlen(version);
    let buf = _safe_emalloc(len, 2 as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
    let input = ::core::slice::from_raw_parts(version as *const u8, len);
    let out = ::core::slice::from_raw_parts_mut(buf as *mut u8, len * 2 + 1);
    let table = *__ctype_b_loc();
    let is_digit = |b: u8| *table.offset(b as isize) as ::core::ffi::c_int & _ISdigit as ::core::ffi::c_int != 0;
    let is_alnum = |b: u8| *table.offset(b as isize) as ::core::ffi::c_int & _ISalnum as ::core::ffi::c_int != 0;
    let written = crate::versioning_core::canonicalize_version(input, &is_digit, &is_alnum, out);
    *buf.offset(written as isize) = 0;
    buf
}
#[no_mangle]
pub unsafe extern "C" fn php_version_compare(
    orig_ver1: *const ::core::ffi::c_char,
    orig_ver2: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let ver1 = ::core::slice::from_raw_parts(orig_ver1 as *const u8, strlen(orig_ver1));
    let ver2 = ::core::slice::from_raw_parts(orig_ver2 as *const u8, strlen(orig_ver2));
    let table = *__ctype_b_loc();
    let is_digit = |b: u8| *table.offset(b as isize) as ::core::ffi::c_int & _ISdigit as ::core::ffi::c_int != 0;
    let is_alnum = |b: u8| *table.offset(b as isize) as ::core::ffi::c_int & _ISalnum as ::core::ffi::c_int != 0;
    crate::versioning_core::version_compare(ver1, ver2, &is_digit, &is_alnum)
}
#[no_mangle]
pub unsafe extern "C" fn zif_version_compare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut v1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut v2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut op: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut v1_len: size_t = 0;
    let mut v2_len: size_t = 0;
    let mut compare: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = false;
    let mut _optional: bool = false;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args)
        || (_num_args > _max_num_args)
    {
        current_block_100 = 5399440093318478209;
    } else {
        current_block_100 = 1054647088692577877;
    }
    match current_block_100 {
        5399440093318478209 => {
            let mut current_block_8: u64;
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                current_block_8 = 1856101646708284338;
            } else {
                current_block_8 = 12599329904712511516;
            }
            match current_block_8 {
                1856101646708284338 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_100 = 2370887241019905314;
            } else {
                current_block_100 = 12147880666119273379;
            }
            match current_block_100 {
                2370887241019905314 => {
                    if (_i > _num_args)
                    {
                        current_block_100 = 11995618668192240200;
                    } else {
                        current_block_100 = 12147880666119273379;
                    }
                }
                _ => {}
            }
            match current_block_100 {
                11995618668192240200 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_string(
                        _arg,
                        &raw mut v1,
                        &raw mut v1_len,
                        false,
                        _i,
                    )
                    {
                        current_block_100 = 2543120759711851213;
                    } else {
                        current_block_100 = 14447253356787937536;
                    }
                    match current_block_100 {
                        2543120759711851213 => {
                            _expected_type = (if false {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                        _ => {
                            _i = _i.wrapping_add(1);
                            if _optional {
                                current_block_100 = 10150597327160359210;
                            } else {
                                current_block_100 = 14220266465818359136;
                            }
                            match current_block_100 {
                                10150597327160359210 => {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 14220266465818359136;
                                    }
                                }
                                _ => {}
                            }
                            match current_block_100 {
                                11995618668192240200 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_string(
                                        _arg,
                                        &raw mut v2,
                                        &raw mut v2_len,
                                        false,
                                        _i,
                                    )
                                    {
                                        current_block_100 = 7419121793134201633;
                                    } else {
                                        current_block_100 = 9437375157805982253;
                                    }
                                    match current_block_100 {
                                        9437375157805982253 => {
                                            _optional = true;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                current_block_100 = 10809827304263610514;
                                            } else {
                                                current_block_100 = 7318352876044315808;
                                            }
                                            match current_block_100 {
                                                10809827304263610514 => {
                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_100 = 11995618668192240200;
                                                    } else {
                                                        current_block_100 = 7318352876044315808;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            match current_block_100 {
                                                11995618668192240200 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_str(
                                                        _arg,
                                                        &raw mut op,
                                                        true,
                                                        _i,
                                                    )
                                                    {
                                                        current_block_100 = 10301740260014665685;
                                                    } else {
                                                        current_block_100 = 11995618668192240200;
                                                    }
                                                    match current_block_100 {
                                                        11995618668192240200 => {}
                                                        _ => {
                                                            _expected_type = (if true {
                                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                                            }) as zend_expected_type;
                                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _ => {
                                            _expected_type = (if false {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut current_block_106: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_106 = 9521147444787763968;
    } else {
        current_block_106 = 16593409533420678784;
    }
    match current_block_106 {
        16593409533420678784 => {}
        _ => {
            let mut current_block_103: u64;
            if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
                current_block_103 = 14155412868135599428;
            } else {
                current_block_103 = 5846959088466685742;
            }
            match current_block_103 {
                14155412868135599428 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    compare = php_version_compare(v1, v2);
    let mut current_block_118: u64;
    if php_zend_type_core::ptr_is_absent(op.is_null()) {
        current_block_118 = 11674240781755647963;
    } else {
        current_block_118 = 1013506999122146761;
    }
    match current_block_118 {
        1013506999122146761 => {}
        _ => {
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.lval = compare as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return;
        }
    }
    let mut current_block_126: u64;
    if zend_string_equals_cstr(
        op,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"lt\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_126 = 14027225908442187354;
    } else {
        current_block_126 = 10241167629170301496;
    }
    match current_block_126 {
        10241167629170301496 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == -(1 as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_134: u64;
    if zend_string_equals_cstr(
        op,
        b"<=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"le\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_134 = 16696653877814833746;
    } else {
        current_block_134 = 5590933039760577279;
    }
    match current_block_134 {
        5590933039760577279 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != 1 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_142: u64;
    if zend_string_equals_cstr(
        op,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"gt\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_142 = 12625034345703806147;
    } else {
        current_block_142 = 17394276730598727748;
    }
    match current_block_142 {
        17394276730598727748 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == 1 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_150: u64;
    if zend_string_equals_cstr(
        op,
        b">=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"ge\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_150 = 14579489411542934868;
    } else {
        current_block_150 = 939350892795860671;
    }
    match current_block_150 {
        939350892795860671 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != -(1 as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_158: u64;
    if zend_string_equals_cstr(
        op,
        b"==\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"eq\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_158 = 10570719081292997246;
    } else {
        current_block_158 = 13895078145312174667;
    }
    match current_block_158 {
        13895078145312174667 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == 0 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_166: u64;
    if zend_string_equals_cstr(
        op,
        b"!=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"<>\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"ne\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_166 = 14957879348977399331;
    } else {
        current_block_166 = 5393508166988163885;
    }
    match current_block_166 {
        5393508166988163885 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != 0 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    zend_argument_value_error(
        3 as uint32_t,
        b"must be a valid comparison operator\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
