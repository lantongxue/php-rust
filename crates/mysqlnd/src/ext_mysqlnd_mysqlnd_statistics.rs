use ::core::arch::asm;
extern "C" {


    fn free(__ptr: *mut ::core::ffi::c_void);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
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
pub type st_mysqlnd_string = php_zend_layout::StMysqlndString;
pub type MYSQLND_STRING = st_mysqlnd_string;
pub type MYSQLND_STATS = st_mysqlnd_stats;
pub type st_mysqlnd_stats = php_zend_layout::StMysqlndStats;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h (same precedent as src/zend_alloc.rs,
    // round 9): res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address_guarded(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> size_t {
    let mut overflow: bool = false;
    let mut ret: size_t = zend_safe_address(nmemb, size, offset, &raw mut overflow);
    if overflow {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            nmemb,
            size,
            offset,
        );
    }
    return ret;
}
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
#[no_mangle]
pub static mut mysqlnd_stats_values_names: [MYSQLND_STRING; 163] = [st_mysqlnd_string {
    s: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    l: 0,
}; 163];
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_fill_stats_hash(
    stats: *const MYSQLND_STATS,
    mut names: *const MYSQLND_STRING,
    mut return_value: *mut zval,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut zend_array = if false {
        if (*stats).count as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array((*stats).count as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array((*stats).count as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = return_value;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*stats).count {
        let mut tmp: [::core::ffi::c_char; 25] = [0; 25];
        ap_php_snprintf(
            &raw mut tmp as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t,
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            *(&raw const (*stats).values as *const uint64_t).offset(i as isize),
        );
        add_assoc_string_ex(
            return_value,
            (*names.offset(i as isize)).s,
            (*names.offset(i as isize)).l,
            &raw mut tmp as *mut ::core::ffi::c_char,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_stats_init(
    mut stats: *mut *mut MYSQLND_STATS,
    statistic_count: size_t,
    persistent: bool,
) {
    let mut size: size_t = zend_safe_address_guarded(
        statistic_count,
        ::core::mem::size_of::<uint64_t>() as size_t,
        ::core::mem::size_of::<MYSQLND_STATS>() as size_t,
    );
    *stats = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_calloc(1 as size_t, size)
    } else {
        _ecalloc(1 as size_t, size)
    }) as *mut MYSQLND_STATS;
    (**stats).count = statistic_count;
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_stats_end(mut stats: *mut MYSQLND_STATS, persistent: bool) {
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(stats as *mut ::core::ffi::c_void);
    } else {
        _efree(stats as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn _mysqlnd_get_client_stats(
    mut stats_ptr: *mut MYSQLND_STATS,
    mut return_value: *mut zval,
) {
    DBG_ENTER(b"_mysqlnd_get_client_stats\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(stats_ptr.is_null()) {
        mysqlnd_fill_stats_hash(
            stats_ptr,
            &raw const mysqlnd_stats_values_names as *const MYSQLND_STRING,
            return_value,
        );
    } else {
        let mut __arr: *mut zend_array = if false {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = return_value;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    };
}
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
unsafe extern "C" fn run_static_initializers() {
    mysqlnd_stats_values_names = [
        st_mysqlnd_string {
            s: b"bytes_sent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_sent\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"protocol_overhead_in\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"protocol_overhead_out\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_ok_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_eof_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_header_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_field_meta_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_rset_row_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_prepare_response_packet\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_change_user_packet\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_sent_command\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_ok\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_eof\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_header\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_field_meta\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_rset_row\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_prepare_response\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"packets_received_change_user\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"result_set_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"non_result_set_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"no_index_used\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bad_index_used\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"slow_queries\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"buffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"unbuffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_buffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_unbuffered_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"flushed_normal_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"flushed_ps_sets\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_prepared_never_executed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"ps_prepared_once_executed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_server_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_server_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_buffered_from_client_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_buffered_from_client_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_normal_buffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 41]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_normal_unbuffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_buffered\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_unbuffered\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_fetched_from_client_ps_cursor\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_affected_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_affected_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_skipped_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"rows_skipped_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"copy_on_write_saved\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"copy_on_write_performed\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"command_buffer_too_small\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connect_success\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connect_failure\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"connection_reused\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"reconnect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"pconnect_success\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"active_connections\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"active_persistent_connections\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"disconnect_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"in_middle_of_command_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_free_result\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_free_result\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"explicit_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"implicit_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_emalloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_emalloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_ecalloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_ecalloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_erealloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_erealloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_efree_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_efree_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_malloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_malloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_calloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_calloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_realloc_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_realloc_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_free_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_free_amount\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_estrndup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_strndup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_estrdup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_strdup_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_edupl_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"mem_dupl_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_null\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_tinyint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_short\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_int24\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_int\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_double\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_date\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_year\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_datetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_timestamp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_blob\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_enum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_set\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_geometry\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_text_fetched_other\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_null\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_bit\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_tinyint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_short\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_int24\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_int\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_bigint\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_decimal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_float\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_double\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_date\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_year\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_time\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_datetime\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_timestamp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_string\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_json\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_blob\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_enum\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_set\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_geometry\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"proto_binary_fetched_other\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"init_command_executed_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"init_command_failed_count\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_init_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_query\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_field_list\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_create_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_drop_db\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_refresh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_shutdown\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_statistics\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_process_info\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_connect\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_process_kill\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_debug\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_ping\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_time\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_delayed_insert\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_change_user\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_binlog_dump\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_table_dump\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_connect_out\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_register_slave\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_prepare\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_execute\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_send_long_data\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_close\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_reset\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_set_option\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_stmt_fetch\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"com_deamon\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_real_data_normal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        st_mysqlnd_string {
            s: b"bytes_received_real_data_ps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            l: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;
