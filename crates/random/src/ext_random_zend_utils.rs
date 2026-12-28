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
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn php_random_bytes_ex(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        errstr: *mut ::core::ffi::c_char,
        errstr_size: size_t,
    ) -> zend_result;
    fn php_random_generate_fallback_seed_ex(state: *mut php_random_fallback_seed_state)
        -> uint64_t;
    static php_random_algo_xoshiro256starstar: php_random_algo;
    fn php_random_xoshiro256starstar_seed256(
        state: *mut php_random_status_state_xoshiro256starstar,
        s0: uint64_t,
        s1: uint64_t,
        s2: uint64_t,
        s3: uint64_t,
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
pub type max_align_t = php_zend_layout::MaxAlign<u128>;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_max_align_t = max_align_t;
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
pub type zend_random_bytes_insecure_state = php_zend_layout::ZendRandomBytesInsecureState<zend_max_align_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_fallback_seed_state {
    pub initialized: bool,
    pub seed: [::core::ffi::c_uchar; 20],
}
pub type php_random_fallback_seed_state = _php_random_fallback_seed_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_status_state_xoshiro256starstar {
    pub state: [uint64_t; 4],
}
pub type php_random_status_state_xoshiro256starstar = _php_random_status_state_xoshiro256starstar;
pub type _php_random_result = php_zend_layout::PhpRandomResult;
pub type php_random_result = _php_random_result;
pub type _php_random_algo = php_zend_layout::PhpRandomAlgo<HashTable, php_random_result>;
pub type php_random_algo = _php_random_algo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_random_bytes_insecure_state_for_zend {
    pub initialized: bool,
    pub xoshiro256starstar_state: php_random_status_state_xoshiro256starstar,
}
pub type php_random_bytes_insecure_state_for_zend = _php_random_bytes_insecure_state_for_zend;
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[no_mangle]
pub unsafe extern "C" fn php_random_bytes_insecure_for_zend(
    mut opaque_state: *mut zend_random_bytes_insecure_state,
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut state: *mut php_random_bytes_insecure_state_for_zend =
        opaque_state as *mut php_random_bytes_insecure_state_for_zend;
    if !(*state).initialized {
        let mut t: [uint64_t; 4] = [0; 4];
        let mut fallback_state: php_random_fallback_seed_state = _php_random_fallback_seed_state {
            initialized: false,
            seed: [0; 20],
        };
        fallback_state.initialized = false_0 != 0;
        loop {
            let mut current_block_4: u64;
            if !fallback_state.initialized {
                let mut errstr: [::core::ffi::c_char; 128] = [0; 128];
                if php_random_bytes_ex(
                    &raw mut t as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<[uint64_t; 4]>() as size_t,
                    &raw mut errstr as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
                ) as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    current_block_4 = 8537492387475426376;
                } else {
                    current_block_4 = 1394248824506584008;
                }
            } else {
                current_block_4 = 8537492387475426376;
            }
            match current_block_4 {
                8537492387475426376 => {
                    t[0 as ::core::ffi::c_int as usize] =
                        php_random_generate_fallback_seed_ex(&raw mut fallback_state);
                    t[1 as ::core::ffi::c_int as usize] =
                        php_random_generate_fallback_seed_ex(&raw mut fallback_state);
                    t[2 as ::core::ffi::c_int as usize] =
                        php_random_generate_fallback_seed_ex(&raw mut fallback_state);
                    t[3 as ::core::ffi::c_int as usize] =
                        php_random_generate_fallback_seed_ex(&raw mut fallback_state);
                }
                _ => {}
            }
            if !((t[0 as ::core::ffi::c_int as usize] == 0 as uint64_t
                && t[1 as ::core::ffi::c_int as usize] == 0 as uint64_t
                && t[2 as ::core::ffi::c_int as usize] == 0 as uint64_t
                && t[3 as ::core::ffi::c_int as usize] == 0 as uint64_t))
            {
                break;
            }
        }
        php_random_xoshiro256starstar_seed256(
            &raw mut (*state).xoshiro256starstar_state,
            t[0 as ::core::ffi::c_int as usize],
            t[1 as ::core::ffi::c_int as usize],
            t[2 as ::core::ffi::c_int as usize],
            t[3 as ::core::ffi::c_int as usize],
        );
        (*state).initialized = true_0 != 0;
    }
    while php_zend_type_core::value_is_positive(size) {
        let mut result: php_random_result = php_random_algo_xoshiro256starstar
            .generate
            .expect("non-null function pointer")(
            &raw mut (*state).xoshiro256starstar_state as *mut ::core::ffi::c_void,
        );
        let mut chunk_size: size_t = if size < 8 as size_t {
            size
        } else {
            8 as size_t
        };
        bytes = zend_mempcpy(
            bytes,
            &raw mut result.result as *const ::core::ffi::c_void,
            chunk_size,
        );
        size = size.wrapping_sub(chunk_size);
    }
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
