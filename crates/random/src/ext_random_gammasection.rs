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
    fn ceil(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn nextafter(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn php_random_range64(engine: php_random_algo_with_state, umax: uint64_t) -> uint64_t;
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
pub type _php_random_result = php_zend_layout::PhpRandomResult;
pub type php_random_result = _php_random_result;
pub type _php_random_algo = php_zend_layout::PhpRandomAlgo<HashTable, php_random_result>;
pub type php_random_algo = _php_random_algo;
pub type _php_random_algo_with_state = php_zend_layout::PhpRandomAlgoWithState<php_random_algo>;
pub type php_random_algo_with_state = _php_random_algo_with_state;
unsafe extern "C" fn gamma_low(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return x - nextafter(x, -DBL_MAX);
}
unsafe extern "C" fn gamma_high(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return nextafter(x, DBL_MAX) - x;
}
unsafe extern "C" fn gamma_max(
    mut x: ::core::ffi::c_double,
    mut y: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return if fabs(x) > fabs(y) {
        gamma_high(x)
    } else {
        gamma_low(y)
    };
}
unsafe extern "C" fn splitint64(
    mut v: uint64_t,
    mut vhi: *mut ::core::ffi::c_double,
    mut vlo: *mut ::core::ffi::c_double,
) {
    *vhi = (v >> 2 as ::core::ffi::c_int) as ::core::ffi::c_double;
    *vlo = (v & 0x3 as uint64_t) as ::core::ffi::c_double;
}
unsafe extern "C" fn ceilint(
    mut a: ::core::ffi::c_double,
    mut b: ::core::ffi::c_double,
    mut g: ::core::ffi::c_double,
) -> uint64_t {
    let mut s: ::core::ffi::c_double = b / g - a / g;
    let mut e: ::core::ffi::c_double = 0.;
    if fabs(a) <= fabs(b) {
        e = -a / g - (s - b / g);
    } else {
        e = b / g - (s + a / g);
    }
    let mut si: ::core::ffi::c_double = ceil(s);
    return if s != si {
        si as uint64_t
    } else {
        (si as uint64_t).wrapping_add(
            (e > 0 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int
                as uint64_t,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_random_gammasection_closed_open(
    mut engine: php_random_algo_with_state,
    mut min: ::core::ffi::c_double,
    mut max: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut g: ::core::ffi::c_double = gamma_max(min, max);
    let mut hi: uint64_t = ceilint(min, max, g);
    if (max <= min || hi < 1 as uint64_t) {
        return ::core::f32::NAN as ::core::ffi::c_double;
    }
    let mut k: uint64_t =
        (1 as uint64_t).wrapping_add(php_random_range64(engine, hi.wrapping_sub(1 as uint64_t)));
    if fabs(min) <= fabs(max) {
        if k == hi {
            return min;
        } else {
            let mut k_hi: ::core::ffi::c_double = 0.;
            let mut k_lo: ::core::ffi::c_double = 0.;
            splitint64(k, &raw mut k_hi, &raw mut k_lo);
            return 4.0f64 * (max * 0.25f64 - k_hi * g) - k_lo * g;
        }
    } else {
        let mut k_hi_0: ::core::ffi::c_double = 0.;
        let mut k_lo_0: ::core::ffi::c_double = 0.;
        splitint64(
            k.wrapping_sub(1 as uint64_t),
            &raw mut k_hi_0,
            &raw mut k_lo_0,
        );
        return 4.0f64 * (min * 0.25f64 + k_hi_0 * g) + k_lo_0 * g;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_random_gammasection_closed_closed(
    mut engine: php_random_algo_with_state,
    mut min: ::core::ffi::c_double,
    mut max: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut g: ::core::ffi::c_double = gamma_max(min, max);
    let mut hi: uint64_t = ceilint(min, max, g);
    if (max < min) {
        return ::core::f32::NAN as ::core::ffi::c_double;
    }
    let mut k: uint64_t = php_random_range64(engine, hi);
    if fabs(min) <= fabs(max) {
        if k == hi {
            return min;
        } else {
            let mut k_hi: ::core::ffi::c_double = 0.;
            let mut k_lo: ::core::ffi::c_double = 0.;
            splitint64(k, &raw mut k_hi, &raw mut k_lo);
            return 4.0f64 * (max * 0.25f64 - k_hi * g) - k_lo * g;
        }
    } else if k == hi {
        return max;
    } else {
        let mut k_hi_0: ::core::ffi::c_double = 0.;
        let mut k_lo_0: ::core::ffi::c_double = 0.;
        splitint64(k, &raw mut k_hi_0, &raw mut k_lo_0);
        return 4.0f64 * (min * 0.25f64 + k_hi_0 * g) + k_lo_0 * g;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_random_gammasection_open_closed(
    mut engine: php_random_algo_with_state,
    mut min: ::core::ffi::c_double,
    mut max: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut g: ::core::ffi::c_double = gamma_max(min, max);
    let mut hi: uint64_t = ceilint(min, max, g);
    if (max <= min || hi < 1 as uint64_t) {
        return ::core::f32::NAN as ::core::ffi::c_double;
    }
    let mut k: uint64_t = php_random_range64(engine, hi.wrapping_sub(1 as uint64_t));
    if fabs(min) <= fabs(max) {
        let mut k_hi: ::core::ffi::c_double = 0.;
        let mut k_lo: ::core::ffi::c_double = 0.;
        splitint64(k, &raw mut k_hi, &raw mut k_lo);
        return 4.0f64 * (max * 0.25f64 - k_hi * g) - k_lo * g;
    } else if k == hi.wrapping_sub(1 as uint64_t) {
        return max;
    } else {
        let mut k_hi_0: ::core::ffi::c_double = 0.;
        let mut k_lo_0: ::core::ffi::c_double = 0.;
        splitint64(
            k.wrapping_add(1 as uint64_t),
            &raw mut k_hi_0,
            &raw mut k_lo_0,
        );
        return 4.0f64 * (min * 0.25f64 + k_hi_0 * g) + k_lo_0 * g;
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_random_gammasection_open_open(
    mut engine: php_random_algo_with_state,
    mut min: ::core::ffi::c_double,
    mut max: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut g: ::core::ffi::c_double = gamma_max(min, max);
    let mut hi: uint64_t = ceilint(min, max, g);
    if (max <= min || hi < 2 as uint64_t) {
        return ::core::f32::NAN as ::core::ffi::c_double;
    }
    let mut k: uint64_t =
        (1 as uint64_t).wrapping_add(php_random_range64(engine, hi.wrapping_sub(2 as uint64_t)));
    if fabs(min) <= fabs(max) {
        let mut k_hi: ::core::ffi::c_double = 0.;
        let mut k_lo: ::core::ffi::c_double = 0.;
        splitint64(k, &raw mut k_hi, &raw mut k_lo);
        return 4.0f64 * (max * 0.25f64 - k_hi * g) - k_lo * g;
    } else {
        let mut k_hi_0: ::core::ffi::c_double = 0.;
        let mut k_lo_0: ::core::ffi::c_double = 0.;
        splitint64(k, &raw mut k_hi_0, &raw mut k_lo_0);
        return 4.0f64 * (min * 0.25f64 + k_hi_0 * g) + k_lo_0 * g;
    };
}
pub const DBL_MAX: ::core::ffi::c_double = __DBL_MAX__;
pub const __DBL_MAX__: ::core::ffi::c_double = 1.7976931348623157e+308f64;
