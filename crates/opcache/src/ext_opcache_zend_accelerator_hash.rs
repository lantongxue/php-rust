extern "C" {



    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_accel_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    static mut accel_globals: zend_accel_globals;
    fn zend_shared_alloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_string_hash_func(str: *mut zend_string) -> zend_ulong;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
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
pub type _zend_script = php_zend_layout::ZendScript<zend_string, HashTable, zend_op_array>;
pub type zend_script = _zend_script;
pub type _zend_accel_hash_entry = php_zend_layout::ZendAccelHashEntry<zend_string, uintptr_t>;
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
pub type _zend_accel_hash = php_zend_layout::ZendAccelHash<uintptr_t, zend_accel_hash_entry>;
pub type zend_accel_hash = _zend_accel_hash;
// zend_accelerator_hash.h (gh24319): entry.data is a tagged
// uintptr_t; bit 0 set means indirect (points at another entry,
// tag cleared), clear means a direct script pointer. Readers do
// not take the writer lock, so the pointer and its kind are
// published together with atomic release/acquire on the slot.
// Slots are 8-byte aligned (hash_table from zend_shared_alloc;
// entry is 32 bytes with data at offset 24), as AtomicUsize
// requires. Static-inline helpers are copied per translation
// unit, as upstream.
pub const ZEND_ACCEL_HASH_INDIRECT: uintptr_t = 1;
#[inline(always)]
unsafe extern "C" fn zend_atomic_load_acquire_uintptr(
    mut ptr: *const uintptr_t,
) -> uintptr_t {
    return ::core::sync::atomic::AtomicUsize::from_ptr(ptr as *mut usize)
        .load(::core::sync::atomic::Ordering::Acquire);
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_store_release_uintptr(
    mut ptr: *mut uintptr_t,
    mut value: uintptr_t,
) {
    ::core::sync::atomic::AtomicUsize::from_ptr(ptr as *mut usize)
        .store(value, ::core::sync::atomic::Ordering::Release);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_load_entry(
    mut ptr: *const uintptr_t,
) -> *mut zend_accel_hash_entry {
    return zend_atomic_load_acquire_uintptr(ptr) as *mut zend_accel_hash_entry;
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_store_entry(
    mut ptr: *mut uintptr_t,
    mut value: *mut zend_accel_hash_entry,
) {
    zend_atomic_store_release_uintptr(ptr, value as uintptr_t);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_load_data(
    mut entry: *const zend_accel_hash_entry,
) -> uintptr_t {
    return zend_atomic_load_acquire_uintptr(&raw const (*entry).data);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_store_data(
    mut entry: *mut zend_accel_hash_entry,
    mut value: uintptr_t,
) {
    zend_atomic_store_release_uintptr(&raw mut (*entry).data, value);
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_indirect_target(
    mut data: uintptr_t,
) -> *mut zend_accel_hash_entry {
    debug_assert!(php_zend_type_core::flags_any_set(data, ZEND_ACCEL_HASH_INDIRECT));
    return (data & !ZEND_ACCEL_HASH_INDIRECT) as *mut zend_accel_hash_entry;
}
pub type zend_accel_globals = _zend_accel_globals;
pub type _zend_accel_globals = php_zend_layout::ZendAccelGlobals<zend_string, HashTable, zend_accel_directives, time_t, zend_persistent_script, zend_op>;
pub type zend_persistent_script = _zend_persistent_script;
pub type _zend_persistent_script = php_zend_layout::ZendPersistentScript<zend_script, accel_time_t, zend_error_info, zend_early_binding, zend_persistent_script_dynamic_members>;
pub type zend_persistent_script_dynamic_members = php_zend_layout::ZendPersistentScriptDynamicMembers<time_t>;
pub type zend_early_binding = _zend_early_binding;
pub type _zend_early_binding = php_zend_layout::ZendEarlyBinding<zend_string>;
pub type accel_time_t = time_t;
pub type zend_accel_directives = _zend_accel_directives;
pub type _zend_accel_directives = php_zend_layout::ZendAccelDirectives;
static mut prime_numbers: [uint32_t; 18] = [
    5 as ::core::ffi::c_int as uint32_t,
    11 as ::core::ffi::c_int as uint32_t,
    19 as ::core::ffi::c_int as uint32_t,
    53 as ::core::ffi::c_int as uint32_t,
    107 as ::core::ffi::c_int as uint32_t,
    223 as ::core::ffi::c_int as uint32_t,
    463 as ::core::ffi::c_int as uint32_t,
    983 as ::core::ffi::c_int as uint32_t,
    1979 as ::core::ffi::c_int as uint32_t,
    3907 as ::core::ffi::c_int as uint32_t,
    7963 as ::core::ffi::c_int as uint32_t,
    16229 as ::core::ffi::c_int as uint32_t,
    32531 as ::core::ffi::c_int as uint32_t,
    65407 as ::core::ffi::c_int as uint32_t,
    130987 as ::core::ffi::c_int as uint32_t,
    262237 as ::core::ffi::c_int as uint32_t,
    524521 as ::core::ffi::c_int as uint32_t,
    1048793 as ::core::ffi::c_int as uint32_t,
];
static mut num_prime_numbers: uint32_t = 0;
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_clean(mut accel_hash: *mut zend_accel_hash) {
    (*accel_hash).num_entries = 0 as uint32_t;
    (*accel_hash).num_direct_entries = 0 as uint32_t;
    memset(
        (*accel_hash).hash_table as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<uintptr_t>() as size_t)
            .wrapping_mul((*accel_hash).max_num_entries as size_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_init(
    mut accel_hash: *mut zend_accel_hash,
    mut hash_size: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < num_prime_numbers {
        if hash_size <= prime_numbers[i as usize] {
            hash_size = prime_numbers[i as usize];
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    (*accel_hash).num_entries = 0 as uint32_t;
    (*accel_hash).num_direct_entries = 0 as uint32_t;
    (*accel_hash).max_num_entries = hash_size;
    (*accel_hash).hash_table = zend_shared_alloc(
        (::core::mem::size_of::<uintptr_t>() as size_t)
            .wrapping_mul((*accel_hash).max_num_entries as size_t),
    ) as *mut uintptr_t;
    if php_zend_type_core::ptr_is_absent((*accel_hash).hash_table.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    (*accel_hash).hash_entries = zend_shared_alloc(
        (::core::mem::size_of::<zend_accel_hash_entry>() as size_t)
            .wrapping_mul((*accel_hash).max_num_entries as size_t),
    ) as *mut zend_accel_hash_entry;
    if php_zend_type_core::ptr_is_absent((*accel_hash).hash_entries.is_null()) {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            b"Insufficient shared memory!\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    memset(
        (*accel_hash).hash_table as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<uintptr_t>() as size_t)
            .wrapping_mul((*accel_hash).max_num_entries as size_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_update(
    mut accel_hash: *mut zend_accel_hash,
    mut key: *mut zend_string,
    mut indirect: bool,
    mut data: *mut ::core::ffi::c_void,
) -> *mut zend_accel_hash_entry {
    let mut hash_value: zend_ulong = 0;
    let mut index: zend_ulong = 0;
    let mut entry: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut indirect_bucket: *mut zend_accel_hash_entry =
        ::core::ptr::null_mut::<zend_accel_hash_entry>();
    debug_assert!(
        php_zend_type_core::ptr_is_present(data.is_null()) && php_zend_type_core::flags_are_clear(data as uintptr_t, ZEND_ACCEL_HASH_INDIRECT)
    );
    if indirect {
        let mut target: uintptr_t = 0;
        indirect_bucket = data as *mut zend_accel_hash_entry;
        target = zend_accel_hash_load_data(indirect_bucket);
        while php_zend_type_core::flags_any_set(target, ZEND_ACCEL_HASH_INDIRECT) {
            indirect_bucket = zend_accel_hash_indirect_target(target);
            target = zend_accel_hash_load_data(indirect_bucket);
        }
    }
    hash_value = zend_string_hash_val(key as *mut zend_string);
    hash_value ^= accel_globals.root_hash;
    index = hash_value.wrapping_rem((*accel_hash).max_num_entries as zend_ulong);
    /* try to see if the element already exists in the hash */
    entry = zend_accel_hash_load_entry((*accel_hash).hash_table.offset(index as isize));
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).hash_value == hash_value
            && php_zend_type_core::value_is_nonzero(zend_string_equals((*entry).key, key) as ::core::ffi::c_int)
        {
            let mut old_data: uintptr_t = zend_accel_hash_load_data(entry);
            if php_zend_type_core::ptr_is_present(indirect_bucket.is_null()) {
                /* The target was resolved under the writer lock. Do not
                 * create a self-reference when an existing alias resolves
                 * back to us. */
                if indirect_bucket != entry {
                    if php_zend_type_core::flags_are_clear(old_data, ZEND_ACCEL_HASH_INDIRECT) {
                        (*accel_hash).num_direct_entries =
                            (*accel_hash).num_direct_entries.wrapping_sub(1);
                    }
                    zend_accel_hash_store_data(
                        entry,
                        indirect_bucket as uintptr_t | ZEND_ACCEL_HASH_INDIRECT,
                    );
                }
            } else {
                let mut target: *mut zend_accel_hash_entry = entry;
                while php_zend_type_core::flags_any_set(old_data, ZEND_ACCEL_HASH_INDIRECT) {
                    target = zend_accel_hash_indirect_target(old_data);
                    old_data = zend_accel_hash_load_data(target);
                }
                zend_accel_hash_store_data(target, data as uintptr_t);
            }
            return entry;
        }
        entry = (*entry).next;
    }
    /* Does not exist, add a new entry */
    if (*accel_hash).num_entries == (*accel_hash).max_num_entries {
        return ::core::ptr::null_mut::<zend_accel_hash_entry>();
    }
    let fresh1 = (*accel_hash).num_entries;
    (*accel_hash).num_entries = (*accel_hash).num_entries.wrapping_add(1);
    entry = (*accel_hash).hash_entries.offset(fresh1 as isize) as *mut zend_accel_hash_entry;
    if indirect {
        (*entry).data = indirect_bucket as uintptr_t | ZEND_ACCEL_HASH_INDIRECT;
    } else {
        (*accel_hash).num_direct_entries = (*accel_hash).num_direct_entries.wrapping_add(1);
        (*entry).data = data as uintptr_t;
    }
    (*entry).hash_value = hash_value;
    (*entry).key = key;
    (*entry).next =
        zend_accel_hash_load_entry((*accel_hash).hash_table.offset(index as isize));
    /* Publish only after both the entry and its referenced data are ready. */
    zend_accel_hash_store_entry((*accel_hash).hash_table.offset(index as isize), entry);
    return entry;
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_find_ex(
    mut accel_hash: *mut zend_accel_hash,
    mut key: *mut zend_string,
    mut data: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut index: zend_ulong = 0;
    let mut entry: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut hash_value: zend_ulong = 0;
    hash_value = zend_string_hash_val(key as *mut zend_string);
    hash_value ^= accel_globals.root_hash;
    index = hash_value.wrapping_rem((*accel_hash).max_num_entries as zend_ulong);
    entry = zend_accel_hash_load_entry((*accel_hash).hash_table.offset(index as isize));
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).hash_value == hash_value
            && php_zend_type_core::value_is_nonzero(zend_string_equals((*entry).key, key) as ::core::ffi::c_int)
        {
            let mut value: uintptr_t = zend_accel_hash_load_data(entry);
            while php_zend_type_core::flags_any_set(value, ZEND_ACCEL_HASH_INDIRECT) {
                entry = zend_accel_hash_indirect_target(value);
                value = zend_accel_hash_load_data(entry);
            }
            return if php_zend_type_core::value_is_nonzero(data) {
                value as *mut ::core::ffi::c_void
            } else {
                entry as *mut ::core::ffi::c_void
            };
        }
        entry = (*entry).next;
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_find(
    mut accel_hash: *mut zend_accel_hash,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    return zend_accel_hash_find_ex(accel_hash, key, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_find_entry(
    mut accel_hash: *mut zend_accel_hash,
    mut key: *mut zend_string,
) -> *mut zend_accel_hash_entry {
    return zend_accel_hash_find_ex(accel_hash, key, 0 as ::core::ffi::c_int)
        as *mut zend_accel_hash_entry;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_hash_unlink(
    mut accel_hash: *mut zend_accel_hash,
    mut key: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut hash_value: zend_ulong = 0;
    let mut index: zend_ulong = 0;
    let mut entry: *mut zend_accel_hash_entry = ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut last_entry: *mut zend_accel_hash_entry =
        ::core::ptr::null_mut::<zend_accel_hash_entry>();
    hash_value = zend_string_hash_val(key as *mut zend_string);
    hash_value ^= accel_globals.root_hash;
    index = hash_value.wrapping_rem((*accel_hash).max_num_entries as zend_ulong);
    entry = zend_accel_hash_load_entry((*accel_hash).hash_table.offset(index as isize));
    while php_zend_type_core::ptr_is_present(entry.is_null()) {
        if (*entry).hash_value == hash_value
            && php_zend_type_core::value_is_nonzero(zend_string_equals((*entry).key, key) as ::core::ffi::c_int)
        {
            if php_zend_type_core::flags_are_clear(zend_accel_hash_load_data(entry), ZEND_ACCEL_HASH_INDIRECT) {
                (*accel_hash).num_direct_entries =
                    (*accel_hash).num_direct_entries.wrapping_sub(1);
            }
            if php_zend_type_core::ptr_is_present(last_entry.is_null()) {
                (*last_entry).next = (*entry).next;
            } else {
                zend_accel_hash_store_entry(
                    (*accel_hash).hash_table.offset(index as isize),
                    (*entry).next,
                );
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        last_entry = entry;
        entry = (*entry).next;
    }
    return FAILURE as ::core::ffi::c_int;
}
pub const ACCEL_LOG_FATAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline(always)]
unsafe extern "C" fn zend_string_hash_val(mut s: *mut zend_string) -> zend_ulong {
    return if php_zend_type_core::value_is_nonzero((*s).h) {
        (*s).h
    } else {
        zend_string_hash_func(s)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len && php_zend_type_core::value_is_nonzero(zend_string_equal_val(s1, s2) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || php_zend_type_core::value_is_nonzero(zend_string_equal_content(s1, s2) as ::core::ffi::c_int);
}
unsafe extern "C" fn run_static_initializers() {
    num_prime_numbers = (::core::mem::size_of::<[uint32_t; 18]>() as usize)
        .wrapping_div(::core::mem::size_of::<uint32_t>() as usize)
        as uint32_t;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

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
