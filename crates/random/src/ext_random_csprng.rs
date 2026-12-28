// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

extern "C" {
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn syscall(__sysno: ::core::ffi::c_long, ...) -> ::core::ffi::c_long;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    static mut random_ce_Random_RandomException: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type timespec = php_zend_layout::Timespec;
pub type stat = php_zend_layout::Stat;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_int_s {
    pub value: ::core::ffi::c_int,
}
pub type zend_atomic_int = zend_atomic_int_s;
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
pub const SYS_getrandom: ::core::ffi::c_int = __NR_getrandom;
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615
    as ::core::ffi::c_ulong;
pub const ZEND_ULONG_MAX: ::core::ffi::c_ulong = UINT64_MAX;
#[inline(always)]
unsafe extern "C" fn zend_atomic_int_compare_exchange_ex(
    mut obj: *mut zend_atomic_int,
    mut expected: *mut ::core::ffi::c_int,
    mut desired: ::core::ffi::c_int,
) -> bool {
    // Stable replacement for ::core::intrinsics::atomic_cxchg_seqcst_seqcst
    // (see fixup-ext_random_csprng.py).
    let result = ::core::sync::atomic::AtomicI32::from_ptr(
        &raw mut (*obj).value,
    )
    .compare_exchange(
        *expected,
        desired,
        ::core::sync::atomic::Ordering::SeqCst,
        ::core::sync::atomic::Ordering::SeqCst,
    );
    match result {
        Ok(v) => {
            *expected = v;
            return true;
        }
        Err(v) => {
            *expected = v;
            return false;
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_int_exchange(
    mut obj: *mut zend_atomic_int,
    mut desired: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    // Hand-written (round 11): stable replacement for the dropped
    // __atomic_exchange_n(..., __ATOMIC_SEQ_CST).
    ::core::sync::atomic::AtomicI32::from_ptr(&raw mut (*obj).value)
        .swap(desired, ::core::sync::atomic::Ordering::SeqCst)
}
#[inline(always)]
unsafe extern "C" fn zend_atomic_int_load_ex(
    mut obj: *const zend_atomic_int,
) -> ::core::ffi::c_int {
    // Stable replacement for ::core::intrinsics::atomic_load_seqcst
    // (see fixup-ext_random_csprng.py).
    return ::core::sync::atomic::AtomicI32::from_ptr(
        &raw const (*obj).value as *mut ::core::ffi::c_int,
    )
    .load(::core::sync::atomic::Ordering::SeqCst);
}
static mut random_fd: zend_atomic_int = zend_atomic_int_s {
    value: -(1 as ::core::ffi::c_int),
};
#[no_mangle]
pub unsafe extern "C" fn php_random_bytes_ex(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut errstr: *mut ::core::ffi::c_char,
    mut errstr_size: size_t,
) -> zend_result {
    let mut read_bytes: size_t = 0 as size_t;
    let mut current_block_4: u64;
    while read_bytes < size {
        let mut amount_to_read: size_t = size.wrapping_sub(read_bytes);
        let mut n: ssize_t = 0;
        *__errno_location() = 0 as ::core::ffi::c_int;
        n = syscall(
            SYS_getrandom as ::core::ffi::c_long,
            bytes.offset(read_bytes as isize),
            amount_to_read,
            0 as ::core::ffi::c_int,
        ) as ssize_t;
        if n == -(1 as ::core::ffi::c_int) as ssize_t {
            current_block_4 = 10680521327981672866;
        } else {
            current_block_4 = 13513818773234778473;
        }
        match current_block_4 {
            13513818773234778473 => {
                read_bytes = read_bytes.wrapping_add(n as size_t);
            }
            _ => {
                if *__errno_location() == ENOSYS {
                    break;
                }
                if !(*__errno_location() == EINTR || *__errno_location() == EAGAIN) {
                    break;
                }
            }
        }
    }
    let mut current_block_45: u64;
    if read_bytes < size {
        current_block_45 = 7746791466490516765;
    } else {
        current_block_45 = 2480299350034459858;
    }
    match current_block_45 {
        7746791466490516765 => {
            let mut fd: ::core::ffi::c_int = zend_atomic_int_load_ex(&raw mut random_fd);
            let mut st: stat = stat {
                st_dev: 0,
                st_ino: 0,
                st_nlink: 0,
                st_mode: 0,
                st_uid: 0,
                st_gid: 0,
                __pad0: 0,
                st_rdev: 0,
                st_size: 0,
                st_blksize: 0,
                st_blocks: 0,
                st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
                st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
                __glibc_reserved: [0; 3],
            };
            let mut current_block_30: u64;
            if fd < 0 as ::core::ffi::c_int {
                current_block_30 = 2979737022853876585;
            } else {
                current_block_30 = 15897653523371991391;
            }
            match current_block_30 {
                2979737022853876585 => {
                    *__errno_location() = 0 as ::core::ffi::c_int;
                    fd = open(
                        b"/dev/urandom\0" as *const u8 as *const ::core::ffi::c_char,
                        O_RDONLY,
                    );
                    let mut current_block_14: u64;
                    if fd < 0 as ::core::ffi::c_int {
                        current_block_14 = 10048703153582371463;
                    } else {
                        current_block_14 = 2838571290723028321;
                    }
                    match current_block_14 {
                        2838571290723028321 => {}
                        _ => {
                            let mut current_block_11: u64;
                            if *__errno_location() != 0 as ::core::ffi::c_int {
                                current_block_11 = 7976072742316086414;
                            } else {
                                current_block_11 = 9606288038608642794;
                            }
                            match current_block_11 {
                                9606288038608642794 => {
                                    ap_php_snprintf(
                                        errstr,
                                        errstr_size,
                                        b"Cannot open /dev/urandom\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                                _ => {
                                    ap_php_snprintf(
                                        errstr,
                                        errstr_size,
                                        b"Cannot open /dev/urandom: %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        strerror(*__errno_location()),
                                    );
                                }
                            }
                            return FAILURE;
                        }
                    }
                    *__errno_location() = 0 as ::core::ffi::c_int;
                    let mut current_block_24: u64;
                    if fstat(fd, &raw mut st) != 0 as ::core::ffi::c_int
                        || !(st.st_mode & __S_IFMT as __mode_t == 0o20000 as __mode_t)
                    {
                        current_block_24 = 5601891728916014340;
                    } else {
                        current_block_24 = 15125582407903384992;
                    }
                    match current_block_24 {
                        15125582407903384992 => {}
                        _ => {
                            close(fd);
                            let mut current_block_21: u64;
                            if *__errno_location() != 0 as ::core::ffi::c_int {
                                current_block_21 = 18317007320854588510;
                            } else {
                                current_block_21 = 14576567515993809846;
                            }
                            match current_block_21 {
                                14576567515993809846 => {
                                    ap_php_snprintf(
                                        errstr,
                                        errstr_size,
                                        b"Error reading from /dev/urandom\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                                _ => {
                                    ap_php_snprintf(
                                        errstr,
                                        errstr_size,
                                        b"Error reading from /dev/urandom: %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        strerror(*__errno_location()),
                                    );
                                }
                            }
                            return FAILURE;
                        }
                    }
                    let mut expected: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                    let mut current_block_28: u64;
                    if !zend_atomic_int_compare_exchange_ex(
                        &raw mut random_fd,
                        &raw mut expected,
                        fd,
                    ) {
                        current_block_28 = 14648156034262866959;
                    } else {
                        current_block_28 = 17788412896529399552;
                    }
                    match current_block_28 {
                        14648156034262866959 => {
                            close(fd);
                            fd = expected;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            read_bytes = 0 as size_t;
            while read_bytes < size {
                *__errno_location() = 0 as ::core::ffi::c_int;
                let mut n_0: ssize_t = read(
                    fd,
                    bytes.offset(read_bytes as isize),
                    size.wrapping_sub(read_bytes),
                );
                let mut current_block_40: u64;
                if php_zend_type_core::value_is_nonpositive(n_0) {
                    current_block_40 = 9520865839495247062;
                } else {
                    current_block_40 = 15090052786889560393;
                }
                match current_block_40 {
                    15090052786889560393 => {}
                    _ => {
                        let mut current_block_37: u64;
                        if *__errno_location() != 0 as ::core::ffi::c_int {
                            current_block_37 = 7245201122033322888;
                        } else {
                            current_block_37 = 7828949454673616476;
                        }
                        match current_block_37 {
                            7828949454673616476 => {
                                ap_php_snprintf(
                                    errstr,
                                    errstr_size,
                                    b"Could not gather sufficient random data\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                            _ => {
                                ap_php_snprintf(
                                    errstr,
                                    errstr_size,
                                    b"Could not gather sufficient random data: %s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    strerror(*__errno_location()),
                                );
                            }
                        }
                        return FAILURE;
                    }
                }
                read_bytes = read_bytes.wrapping_add(n_0 as size_t);
            }
        }
        _ => {}
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_random_bytes(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut should_throw: bool,
) -> zend_result {
    let mut errstr: [::core::ffi::c_char; 128] = [0; 128];
    let mut result: zend_result = php_random_bytes_ex(
        bytes,
        size,
        &raw mut errstr as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as size_t,
    );
    let mut current_block_1: u64;
    if result as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
        && php_zend_type_core::value_is_nonzero(should_throw as ::core::ffi::c_int)
    {
        current_block_1 = 11174649648027449784;
    } else {
        current_block_1 = 14916268686031723178;
    }
    match current_block_1 {
        11174649648027449784 => {
            zend_throw_exception(
                random_ce_Random_RandomException,
                &raw mut errstr as *mut ::core::ffi::c_char,
                0 as zend_long,
            );
        }
        _ => {}
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_random_int(
    mut min: zend_long,
    mut max: zend_long,
    mut result: *mut zend_long,
    mut should_throw: bool,
) -> zend_result {
    let mut umax: zend_ulong = 0;
    let mut trial: zend_ulong = 0;
    let mut current_block_2: u64;
    if min == max {
        current_block_2 = 11174649648027449784;
    } else {
        current_block_2 = 14155750587950065367;
    }
    match current_block_2 {
        14155750587950065367 => {}
        _ => {
            *result = min;
            return SUCCESS;
        }
    }
    umax = (max as zend_ulong).wrapping_sub(min as zend_ulong);
    let mut current_block_6: u64;
    if php_random_bytes(
        &raw mut trial as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<zend_ulong>() as size_t,
        should_throw,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        current_block_6 = 17179679302217393232;
    } else {
        current_block_6 = 15240798224410183470;
    }
    match current_block_6 {
        15240798224410183470 => {}
        _ => return FAILURE,
    }
    let mut current_block_10: u64;
    if umax == ZEND_ULONG_MAX as zend_ulong {
        current_block_10 = 15619007995458559411;
    } else {
        current_block_10 = 10886091980245723256;
    }
    match current_block_10 {
        10886091980245723256 => {}
        _ => {
            *result = trial as zend_long;
            return SUCCESS;
        }
    }
    umax = umax.wrapping_add(1);
    let mut current_block_18: u64;
    if umax & umax.wrapping_sub(1 as zend_ulong) != 0 as zend_ulong {
        current_block_18 = 13183875560443969876;
    } else {
        current_block_18 = 8236137900636309791;
    }
    match current_block_18 {
        13183875560443969876 => {
            let mut limit: zend_ulong = (ZEND_ULONG_MAX as zend_ulong)
                .wrapping_sub((ZEND_ULONG_MAX as zend_ulong).wrapping_rem(umax))
                .wrapping_sub(1 as zend_ulong);
            while trial > limit {
                let mut current_block_14: u64;
                if php_random_bytes(
                    &raw mut trial as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<zend_ulong>() as size_t,
                    should_throw,
                ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                {
                    current_block_14 = 17965632435239708295;
                } else {
                    current_block_14 = 1841672684692190573;
                }
                match current_block_14 {
                    1841672684692190573 => {}
                    _ => return FAILURE,
                }
            }
        }
        _ => {}
    }
    *result = trial.wrapping_rem(umax).wrapping_add(min as zend_ulong) as zend_long;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_random_csprng_shutdown() {
    let mut fd: ::core::ffi::c_int = zend_atomic_int_exchange(
        &raw mut random_fd,
        -(1 as ::core::ffi::c_int),
    );
    let mut current_block_1: u64;
    if fd != -(1 as ::core::ffi::c_int) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 8258075665625361029;
    }
    match current_block_1 {
        792017965103506125 => {
            close(fd);
        }
        _ => {}
    };
}
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const ENOSYS: ::core::ffi::c_int = 38 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const __ATOMIC_SEQ_CST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const __NR_getrandom: ::core::ffi::c_int = 318 as ::core::ffi::c_int;
