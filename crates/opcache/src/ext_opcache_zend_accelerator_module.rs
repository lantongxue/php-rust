extern "C" {













    fn localtime(__timer: *const time_t) -> *mut tm;
    fn asctime(__tp: *const tm) -> *mut ::core::ffi::c_char;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut zend_resolve_path:
        Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn destroy_op_array(op_array: *mut zend_op_array);
    static mut module_registry: HashTable;
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn display_ini_entries(module: *mut zend_module_entry);
    fn zend_ini_parse_bool(str: *mut zend_string) -> bool;
    fn zend_ini_parse_quantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_long;
    fn zend_ini_boolean_displayer_cb(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
    fn OnUpdateBool(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateLong(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateReal(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateStringUnempty(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
    );
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_stream_init_filename_ex(handle: *mut zend_file_handle, filename: *mut zend_string);
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_constant_str(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut zval;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_hash_str_find_ptr_lc(
        ht: *const HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_accel_hash_find(
        accel_hash: *mut zend_accel_hash,
        key: *mut zend_string,
    ) -> *mut ::core::ffi::c_void;
    fn zend_accel_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    static mut accel_startup_ok: bool;
    static mut file_cache_only: bool;
    static mut accel_shared_globals: *mut zend_accel_shared_globals;
    static mut accel_globals: zend_accel_globals;
    static mut zps_api_failure_reason: *const ::core::ffi::c_char;
    fn start_accel_extension();
    fn accel_shutdown();
    fn zm_activate_zend_accelerator(
        type_0: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> zend_result;
    fn accel_post_deactivate() -> zend_result;
    fn zend_accel_schedule_restart(reason: zend_accel_restart_reason);
    fn validate_timestamp_and_record_ex(
        persistent_script: *mut zend_persistent_script,
        file_handle: *mut zend_file_handle,
    ) -> zend_result;
    fn zend_accel_invalidate(filename: *mut zend_string, force: bool) -> zend_result;
    fn accelerator_shm_read_lock() -> zend_result;
    fn accelerator_shm_read_unlock();
    fn accel_make_persistent_key(path: *mut zend_string) -> *mut zend_string;
    fn persistent_compile_file(
        file_handle: *mut zend_file_handle,
        type_0: ::core::ffi::c_int,
    ) -> *mut zend_op_array;
    fn zend_get_closure_method_def(obj: *mut zend_object) -> *const zend_function;
    static mut smm_shared_globals: *mut zend_smm_shared_globals;
    fn zend_shared_alloc_lock();
    fn zend_shared_alloc_unlock();
    fn zend_shared_alloc_get_free_memory() -> size_t;
    fn zend_accel_get_shared_model() -> *const ::core::ffi::c_char;
    static mut accel_blacklist: zend_blacklist;
    fn zend_accel_blacklist_apply(
        blacklist: *mut zend_blacklist,
        func: blacklist_apply_func_arg_t,
        argument: *mut ::core::ffi::c_void,
    );
    fn zend_file_cache_script_load_ex(
        file_handle: *mut zend_file_handle,
        validate_only: bool,
    ) -> *mut zend_persistent_script;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_format_date(
        format: *const ::core::ffi::c_char,
        format_len: size_t,
        ts: time_t,
        localtime_0: bool,
    ) -> *mut zend_string;
    static mut jit_globals: zend_jit_globals;
    fn zend_jit_config(
        jit_options: *mut zend_string,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_jit_debug_config(
        old_val: zend_long,
        new_val: zend_long,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_jit_status(ret: *mut zval);
    fn zend_jit_blacklist_function(op_array: *mut zend_op_array);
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
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tm {
    pub tm_sec: ::core::ffi::c_int,
    pub tm_min: ::core::ffi::c_int,
    pub tm_hour: ::core::ffi::c_int,
    pub tm_mday: ::core::ffi::c_int,
    pub tm_mon: ::core::ffi::c_int,
    pub tm_year: ::core::ffi::c_int,
    pub tm_wday: ::core::ffi::c_int,
    pub tm_yday: ::core::ffi::c_int,
    pub tm_isdst: ::core::ffi::c_int,
    pub tm_gmtoff: ::core::ffi::c_long,
    pub tm_zone: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_handlers {
    pub offset: ::core::ffi::c_int,
    pub free_obj: zend_object_free_obj_t,
    pub dtor_obj: zend_object_dtor_obj_t,
    pub clone_obj: zend_object_clone_obj_t,
    pub clone_obj_with: zend_object_clone_obj_with_t,
    pub read_property: zend_object_read_property_t,
    pub write_property: zend_object_write_property_t,
    pub read_dimension: zend_object_read_dimension_t,
    pub write_dimension: zend_object_write_dimension_t,
    pub get_property_ptr_ptr: zend_object_get_property_ptr_ptr_t,
    pub has_property: zend_object_has_property_t,
    pub unset_property: zend_object_unset_property_t,
    pub has_dimension: zend_object_has_dimension_t,
    pub unset_dimension: zend_object_unset_dimension_t,
    pub get_properties: zend_object_get_properties_t,
    pub get_method: zend_object_get_method_t,
    pub get_constructor: zend_object_get_constructor_t,
    pub get_class_name: zend_object_get_class_name_t,
    pub cast_object: zend_object_cast_t,
    pub count_elements: zend_object_count_elements_t,
    pub get_debug_info: zend_object_get_debug_info_t,
    pub get_closure: zend_object_get_closure_t,
    pub get_gc: zend_object_get_gc_t,
    pub do_operation: zend_object_do_operation_t,
    pub compare: zend_object_compare_t,
    pub get_properties_for: zend_object_get_properties_for_t,
}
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
pub type zend_object = _zend_object;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object {
    pub gc: zend_refcounted_h,
    pub handle: uint32_t,
    pub extra_flags: uint32_t,
    pub ce: *mut zend_class_entry,
    pub handlers: *const zend_object_handlers,
    pub properties: *mut HashTable,
    pub properties_table: [zval; 1],
}
pub type zval = _zval_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zval_struct {
    pub value: zend_value,
    pub u1: C2RustUnnamed_0,
    pub u2: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub next: uint32_t,
    pub cache_slot: uint32_t,
    pub opline_num: uint32_t,
    pub lineno: uint32_t,
    pub num_args: uint32_t,
    pub fe_pos: uint32_t,
    pub fe_iter_idx: uint32_t,
    pub guard: uint32_t,
    pub constant_flags: uint32_t,
    pub extra: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub extra: uint16_t,
}
pub type zend_value = _zend_value;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_value {
    pub lval: zend_long,
    pub dval: ::core::ffi::c_double,
    pub counted: *mut zend_refcounted,
    pub str_0: *mut zend_string,
    pub arr: *mut zend_array,
    pub obj: *mut zend_object,
    pub res: *mut zend_resource,
    pub ref_0: *mut zend_reference,
    pub ast: *mut zend_ast_ref,
    pub zv: *mut zval,
    pub ptr: *mut ::core::ffi::c_void,
    pub ce: *mut zend_class_entry,
    pub func: *mut zend_function,
    pub ww: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_14,
    pub op_array: zend_op_array,
    pub internal_function: zend_internal_function,
}
pub type zend_internal_function = _zend_internal_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_function {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_internal_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub handler: zif_handler,
    pub module: *mut _zend_module_entry,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_frameless_function_info {
    pub handler: *mut ::core::ffi::c_void,
    pub num_args: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_entry {
    pub size: ::core::ffi::c_ushort,
    pub zend_api: ::core::ffi::c_uint,
    pub zend_debug: ::core::ffi::c_uchar,
    pub zts: ::core::ffi::c_uchar,
    pub ini_entry: *const _zend_ini_entry,
    pub deps: *const _zend_module_dep,
    pub name: *const ::core::ffi::c_char,
    pub functions: *const _zend_function_entry,
    pub module_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub module_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_startup_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub request_shutdown_func:
        Option<unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result>,
    pub info_func: Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>,
    pub version: *const ::core::ffi::c_char,
    pub globals_size: size_t,
    pub globals_ptr: *mut ::core::ffi::c_void,
    pub globals_ctor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub globals_dtor: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub post_deactivate_func: Option<unsafe extern "C" fn() -> zend_result>,
    pub module_started: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_uchar,
    pub handle: *mut ::core::ffi::c_void,
    pub module_number: ::core::ffi::c_int,
    pub build_id: *const ::core::ffi::c_char,
}
pub type zend_module_entry = _zend_module_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const _zend_internal_arg_info,
    pub num_args: uint32_t,
    pub flags: uint32_t,
    pub frameless_function_infos: *const zend_frameless_function_info,
    pub doc_comment: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
}
pub type zif_handler = Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> ()>;
pub type zend_execute_data = _zend_execute_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_execute_data {
    pub opline: *const zend_op,
    pub call: *mut zend_execute_data,
    pub return_value: *mut zval,
    pub func: *mut zend_function,
    pub This: zval,
    pub prev_execute_data: *mut zend_execute_data,
    pub symbol_table: *mut zend_array,
    pub run_time_cache: *mut *mut ::core::ffi::c_void,
    pub extra_named_params: *mut zend_array,
}
pub type zend_array = _zend_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_array {
    pub gc: zend_refcounted_h,
    pub u: C2RustUnnamed_6,
    pub nTableMask: uint32_t,
    pub c2rust_unnamed: C2RustUnnamed_4,
    pub nNumUsed: uint32_t,
    pub nNumOfElements: uint32_t,
    pub nTableSize: uint32_t,
    pub nInternalPointer: uint32_t,
    pub nNextFreeElement: zend_long,
    pub pDestructor: dtor_func_t,
}
pub type dtor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub arHash: *mut uint32_t,
    pub arData: *mut Bucket,
    pub arPacked: *mut zval,
}
pub type Bucket = _Bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Bucket {
    pub val: zval,
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub v: C2RustUnnamed_7,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub flags: uint8_t,
    pub _unused: uint8_t,
    pub nIteratorsCount: uint8_t,
    pub _unused2: uint8_t,
}
pub type zend_op = _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op {
    pub handler: zend_vm_opcode_handler_t,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: uint32_t,
    pub lineno: uint32_t,
    pub opcode: uint8_t,
    pub op1_type: uint8_t,
    pub op2_type: uint8_t,
    pub result_type: uint8_t,
}
pub type znode_op = _znode_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _znode_op {
    pub constant: uint32_t,
    pub var: uint32_t,
    pub num: uint32_t,
    pub opline_num: uint32_t,
    pub jmp_offset: uint32_t,
}
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry {
    pub name: *mut zend_string,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *mut zend_string,
    pub orig_value: *mut zend_string,
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
    pub module_number: ::core::ffi::c_int,
    pub modifiable: uint8_t,
    pub orig_modifiable: uint8_t,
    pub modified: uint8_t,
    pub def: *const zend_ini_entry_def,
}
pub type zend_ini_entry_def = _zend_ini_entry_def;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_entry_def {
    pub name: *const ::core::ffi::c_char,
    pub on_modify: Option<
        unsafe extern "C" fn(
            *mut zend_ini_entry,
            *mut zend_string,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub mh_arg1: *mut ::core::ffi::c_void,
    pub mh_arg2: *mut ::core::ffi::c_void,
    pub mh_arg3: *mut ::core::ffi::c_void,
    pub value: *const ::core::ffi::c_char,
    pub displayer: Option<unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> ()>,
    pub value_length: uint32_t,
    pub name_length: uint16_t,
    pub modifiable: uint8_t,
}
pub type zend_ini_entry = _zend_ini_entry;
pub type zend_property_info = _zend_property_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_property_info {
    pub offset: uint32_t,
    pub flags: uint32_t,
    pub name: *mut zend_string,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
    pub prototype: *const zend_property_info,
    pub hooks: *mut *mut zend_function,
}
pub type zend_class_entry = _zend_class_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub name: *mut zend_string,
    pub c2rust_unnamed: C2RustUnnamed_13,
    pub refcount: ::core::ffi::c_int,
    pub ce_flags: uint32_t,
    pub default_properties_count: ::core::ffi::c_int,
    pub default_static_members_count: ::core::ffi::c_int,
    pub default_properties_table: *mut zval,
    pub default_static_members_table: *mut zval,
    pub static_members_table__ptr: *mut zval,
    pub function_table: HashTable,
    pub properties_info: HashTable,
    pub constants_table: HashTable,
    pub mutable_data__ptr: *mut zend_class_mutable_data,
    pub inheritance_cache: *mut zend_inheritance_cache_entry,
    pub properties_info_table: *mut *mut _zend_property_info,
    pub constructor: *mut zend_function,
    pub destructor: *mut zend_function,
    pub clone: *mut zend_function,
    pub __get: *mut zend_function,
    pub __set: *mut zend_function,
    pub __unset: *mut zend_function,
    pub __isset: *mut zend_function,
    pub __call: *mut zend_function,
    pub __callstatic: *mut zend_function,
    pub __tostring: *mut zend_function,
    pub __debugInfo: *mut zend_function,
    pub __serialize: *mut zend_function,
    pub __unserialize: *mut zend_function,
    pub default_object_handlers: *const zend_object_handlers,
    pub iterator_funcs_ptr: *mut zend_class_iterator_funcs,
    pub arrayaccess_funcs_ptr: *mut zend_class_arrayaccess_funcs,
    pub c2rust_unnamed_0: C2RustUnnamed_12,
    pub get_iterator: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zval,
            ::core::ffi::c_int,
        ) -> *mut zend_object_iterator,
    >,
    pub get_static_method:
        Option<unsafe extern "C" fn(*mut zend_class_entry, *mut zend_string) -> *mut zend_function>,
    pub serialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut *mut ::core::ffi::c_uchar,
            *mut size_t,
            *mut zend_serialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub unserialize: Option<
        unsafe extern "C" fn(
            *mut zval,
            *mut zend_class_entry,
            *const ::core::ffi::c_uchar,
            size_t,
            *mut zend_unserialize_data,
        ) -> ::core::ffi::c_int,
    >,
    pub num_interfaces: uint32_t,
    pub num_traits: uint32_t,
    pub num_hooked_props: uint32_t,
    pub num_hooked_prop_variance_checks: uint32_t,
    pub c2rust_unnamed_1: C2RustUnnamed_11,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_8 {
    pub user: C2RustUnnamed_10,
    pub internal: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
}
pub type HashTable = _zend_array;
pub type zend_trait_precedence = _zend_trait_precedence;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_precedence {
    pub trait_method: zend_trait_method_reference,
    pub num_excludes: uint32_t,
    pub exclude_class_names: [*mut zend_string; 1],
}
pub type zend_trait_method_reference = _zend_trait_method_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_method_reference {
    pub method_name: *mut zend_string,
    pub class_name: *mut zend_string,
}
pub type zend_trait_alias = _zend_trait_alias;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_trait_alias {
    pub trait_method: zend_trait_method_reference,
    pub alias: *mut zend_string,
    pub modifiers: uint32_t,
}
pub type zend_class_name = _zend_class_name;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub interfaces: *mut *mut zend_class_entry,
    pub interface_names: *mut zend_class_name,
}
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = _zend_object_iterator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator {
    pub std: zend_object,
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs,
    pub index: zend_ulong,
}
pub type zend_object_iterator_funcs = _zend_object_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_object_iterator_funcs {
    pub dtor: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub valid: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> zend_result>,
    pub get_current_data: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval>,
    pub get_current_key: Option<unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> ()>,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub get_gc: Option<
        unsafe extern "C" fn(
            *mut zend_object_iterator,
            *mut *mut zval,
            *mut ::core::ffi::c_int,
        ) -> *mut HashTable,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub create_object: Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object>,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(*mut zend_class_entry, *mut zend_class_entry) -> ::core::ffi::c_int,
    >,
}
pub type zend_class_arrayaccess_funcs = _zend_class_arrayaccess_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_arrayaccess_funcs {
    pub zf_offsetget: *mut zend_function,
    pub zf_offsetexists: *mut zend_function,
    pub zf_offsetset: *mut zend_function,
    pub zf_offsetunset: *mut zend_function,
}
pub type zend_class_iterator_funcs = _zend_class_iterator_funcs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_iterator_funcs {
    pub zf_new_iterator: *mut zend_function,
    pub zf_valid: *mut zend_function,
    pub zf_current: *mut zend_function,
    pub zf_key: *mut zend_function,
    pub zf_next: *mut zend_function,
    pub zf_rewind: *mut zend_function,
}
pub type zend_object_handlers = _zend_object_handlers;
pub type zend_inheritance_cache_entry = _zend_inheritance_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_inheritance_cache_entry {
    pub next: *mut zend_inheritance_cache_entry,
    pub ce: *mut zend_class_entry,
    pub parent: *mut zend_class_entry,
    pub dependencies: *mut zend_class_dependency,
    pub dependencies_count: uint32_t,
    pub num_warnings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub traits_and_interfaces: [*mut zend_class_entry; 1],
}
pub type zend_error_info = _zend_error_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_error_info {
    pub type_0: ::core::ffi::c_int,
    pub lineno: uint32_t,
    pub filename: *mut zend_string,
    pub message: *mut zend_string,
}
pub type zend_class_dependency = _zend_class_dependency;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_dependency {
    pub name: *mut zend_string,
    pub ce: *mut zend_class_entry,
}
pub type zend_class_mutable_data = _zend_class_mutable_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_mutable_data {
    pub default_properties_table: *mut zval,
    pub constants_table: *mut HashTable,
    pub ce_flags: uint32_t,
    pub backed_enum_table: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub parent: *mut zend_class_entry,
    pub parent_name: *mut zend_string,
}
pub type zend_internal_arg_info = _zend_internal_arg_info;
pub type zend_op_array = _zend_op_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_op_array {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
    pub cache_size: ::core::ffi::c_int,
    pub last_var: ::core::ffi::c_int,
    pub last: uint32_t,
    pub opcodes: *mut zend_op,
    pub static_variables_ptr__ptr: *mut HashTable,
    pub static_variables: *mut HashTable,
    pub vars: *mut *mut zend_string,
    pub refcount: *mut uint32_t,
    pub last_live_range: ::core::ffi::c_int,
    pub last_try_catch: ::core::ffi::c_int,
    pub live_range: *mut zend_live_range,
    pub try_catch_array: *mut zend_try_catch_element,
    pub filename: *mut zend_string,
    pub line_start: uint32_t,
    pub line_end: uint32_t,
    pub last_literal: ::core::ffi::c_int,
    pub num_dynamic_func_defs: uint32_t,
    pub literals: *mut zval,
    pub dynamic_func_defs: *mut *mut zend_op_array,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_try_catch_element = _zend_try_catch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_try_catch_element {
    pub try_op: uint32_t,
    pub catch_op: uint32_t,
    pub finally_op: uint32_t,
    pub finally_end: uint32_t,
}
pub type zend_live_range = _zend_live_range;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_live_range {
    pub var: uint32_t,
    pub start: uint32_t,
    pub end: uint32_t,
}
pub type zend_arg_info = _zend_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arg_info {
    pub name: *mut zend_string,
    pub type_0: zend_type,
    pub default_value: *mut zend_string,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub type_0: uint8_t,
    pub arg_flags: [uint8_t; 3],
    pub fn_flags: uint32_t,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub prototype: *mut zend_function,
    pub num_args: uint32_t,
    pub required_num_args: uint32_t,
    pub arg_info: *mut zend_arg_info,
    pub attributes: *mut HashTable,
    pub run_time_cache__ptr: *mut *mut ::core::ffi::c_void,
    pub doc_comment: *mut zend_string,
    pub T: uint32_t,
    pub prop_info: *const zend_property_info,
}
pub type zend_ast_ref = _zend_ast_ref;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_ref {
    pub gc: zend_refcounted_h,
}
pub type zend_reference = _zend_reference;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_reference {
    pub gc: zend_refcounted_h,
    pub val: zval,
    pub sources: zend_property_info_source_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_property_info_source_list {
    pub ptr: *mut _zend_property_info,
    pub list: uintptr_t,
}
pub type zend_resource = _zend_resource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_resource {
    pub gc: zend_refcounted_h,
    pub handle: zend_long,
    pub type_0: ::core::ffi::c_int,
    pub ptr: *mut ::core::ffi::c_void,
}
pub type zend_refcounted = _zend_refcounted;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted {
    pub gc: zend_refcounted_h,
}
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zval,
        *mut ::core::ffi::c_int,
    ) -> *mut HashTable,
>;
pub type zend_object_get_closure_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut *mut zend_class_entry,
        *mut *mut zend_function,
        *mut *mut zend_object,
        bool,
    ) -> zend_result,
>;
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
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_string, *mut *mut ::core::ffi::c_void) -> (),
>;
pub type zend_object_has_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_get_property_ptr_ptr_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int, *mut zval) -> *mut zval,
>;
pub type zend_object_write_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut ::core::ffi::c_void,
    ) -> *mut zval,
>;
pub type zend_object_read_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        ::core::ffi::c_int,
        *mut *mut ::core::ffi::c_void,
        *mut zval,
    ) -> *mut zval,
>;
pub type zend_object_clone_obj_with_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *const zend_class_entry,
        *const HashTable,
    ) -> *mut zend_object,
>;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
pub type zend_object_free_obj_t = Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist {
    pub head: *mut zend_llist_element,
    pub tail: *mut zend_llist_element,
    pub count: size_t,
    pub size: size_t,
    pub dtor: llist_dtor_func_t,
    pub persistent: ::core::ffi::c_uchar,
    pub traverse_ptr: *mut zend_llist_element,
}
pub type zend_llist = _zend_llist;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stream {
    pub handle: *mut ::core::ffi::c_void,
    pub isatty: ::core::ffi::c_int,
    pub reader: zend_stream_reader_t,
    pub fsizer: zend_stream_fsizer_t,
    pub closer: zend_stream_closer_t,
}
pub type zend_stream = _zend_stream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_handle {
    pub handle: C2RustUnnamed_15,
    pub filename: *mut zend_string,
    pub opened_path: *mut zend_string,
    pub type_0: uint8_t,
    pub primary_script: bool,
    pub in_list: bool,
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
pub type zend_function_entry = _zend_function_entry;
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
pub struct _php_stream {
    pub ops: *const php_stream_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub readfilters: php_stream_filter_chain,
    pub writefilters: php_stream_filter_chain,
    pub wrapper: *mut php_stream_wrapper,
    pub wrapperthis: *mut ::core::ffi::c_void,
    pub wrapperdata: zval,
                                    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error:
        [u8; 2],
    pub mode: [::core::ffi::c_char; 16],
    pub flags: uint32_t,
    pub res: *mut zend_resource,
    pub stdiocast: *mut FILE,
    pub orig_path: *mut ::core::ffi::c_char,
    pub ctx: *mut zend_resource,
    pub position: zend_off_t,
    pub readbuf: *mut ::core::ffi::c_uchar,
    pub readbuflen: size_t,
    pub readpos: zend_off_t,
    pub writepos: zend_off_t,
    pub chunk_size: size_t,
    pub enclosing_stream: *mut _php_stream,
}
pub type php_stream_wrapper = _php_stream_wrapper;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper {
    pub wops: *const php_stream_wrapper_ops,
    pub abstract_0: *mut ::core::ffi::c_void,
    pub is_url: ::core::ffi::c_int,
}
pub type php_stream_wrapper_ops = _php_stream_wrapper_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_wrapper_ops {
    pub stream_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub stream_closer: Option<
        unsafe extern "C" fn(*mut php_stream_wrapper, *mut php_stream) -> ::core::ffi::c_int,
    >,
    pub stream_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
    >,
    pub url_stat: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_statbuf,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub dir_opener: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut *mut zend_string,
            *mut php_stream_context,
        ) -> *mut php_stream,
    >,
    pub label: *const ::core::ffi::c_char,
    pub unlink: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub rename: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_mkdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_rmdir: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
    pub stream_metadata: Option<
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
            *mut php_stream_context,
        ) -> ::core::ffi::c_int,
    >,
}
pub type php_stream_context = _php_stream_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_context {
    pub notifier: *mut php_stream_notifier,
    pub options: zval,
    pub res: *mut zend_resource,
}
pub type php_stream_notifier = _php_stream_notifier;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_notifier {
    pub func: php_stream_notification_func,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_notifier) -> ()>,
    pub ptr: *mut ::core::ffi::c_void,
    pub mask: ::core::ffi::c_int,
    pub progress: size_t,
    pub progress_max: size_t,
}
pub type php_stream_notification_func = Option<
    unsafe extern "C" fn(
        *mut php_stream_context,
        ::core::ffi::c_int,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_int,
        size_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type php_stream = _php_stream;
pub type php_stream_statbuf = _php_stream_statbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_statbuf {
    pub sb: zend_stat_t,
}
pub type php_stream_filter_chain = _php_stream_filter_chain;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_chain {
    pub head: *mut php_stream_filter,
    pub tail: *mut php_stream_filter,
    pub stream: *mut php_stream,
}
pub type php_stream_filter = _php_stream_filter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter {
    pub fops: *const php_stream_filter_ops,
    pub abstract_0: zval,
    pub next: *mut php_stream_filter,
    pub prev: *mut php_stream_filter,
    pub is_persistent: ::core::ffi::c_int,
    pub chain: *mut php_stream_filter_chain,
    pub buffer: php_stream_bucket_brigade,
    pub res: *mut zend_resource,
}
pub type php_stream_bucket_brigade = _php_stream_bucket_brigade;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket_brigade {
    pub head: *mut php_stream_bucket,
    pub tail: *mut php_stream_bucket,
}
pub type php_stream_bucket = _php_stream_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_bucket {
    pub next: *mut php_stream_bucket,
    pub prev: *mut php_stream_bucket,
    pub brigade: *mut php_stream_bucket_brigade,
    pub buf: *mut ::core::ffi::c_char,
    pub buflen: size_t,
    pub own_buf: bool,
    pub is_persistent: bool,
    pub refcount: ::core::ffi::c_int,
}
pub type php_stream_filter_ops = _php_stream_filter_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_filter_ops {
    pub filter: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_filter,
            *mut php_stream_bucket_brigade,
            *mut php_stream_bucket_brigade,
            *mut size_t,
            ::core::ffi::c_int,
        ) -> php_stream_filter_status_t,
    >,
    pub dtor: Option<unsafe extern "C" fn(*mut php_stream_filter) -> ()>,
    pub label: *const ::core::ffi::c_char,
}
pub type php_stream_filter_status_t = ::core::ffi::c_uint;
pub const PSFS_PASS_ON: php_stream_filter_status_t = 2;
pub const PSFS_FEED_ME: php_stream_filter_status_t = 1;
pub const PSFS_ERR_FATAL: php_stream_filter_status_t = 0;
pub type php_stream_ops = _php_stream_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_ops {
    pub write: Option<
        unsafe extern "C" fn(*mut php_stream, *const ::core::ffi::c_char, size_t) -> ssize_t,
    >,
    pub read:
        Option<unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t>,
    pub close:
        Option<unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub flush: Option<unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int>,
    pub label: *const ::core::ffi::c_char,
    pub seek: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            zend_off_t,
            ::core::ffi::c_int,
            *mut zend_off_t,
        ) -> ::core::ffi::c_int,
    >,
    pub cast: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            *mut *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    pub stat: Option<
        unsafe extern "C" fn(*mut php_stream, *mut php_stream_statbuf) -> ::core::ffi::c_int,
    >,
    pub set_option: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash_entry {
    pub hash_value: zend_ulong,
    pub key: *mut zend_string,
    pub next: *mut zend_accel_hash_entry,
    /* Tagged pointer: bit 0 (ZEND_ACCEL_HASH_INDIRECT) selects an
     * indirect entry; otherwise a script. Published/consumed with
     * atomic release/acquire (zend_accelerator_hash.h, gh24319). */
    pub data: uintptr_t,
}
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_hash {
    /* Bucket heads are untagged entry addresses. */
    pub hash_table: *mut uintptr_t,
    pub hash_entries: *mut zend_accel_hash_entry,
    pub num_entries: uint32_t,
    pub max_num_entries: uint32_t,
    pub num_direct_entries: uint32_t,
}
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
unsafe extern "C" fn zend_accel_hash_load_entry(
    mut ptr: *const uintptr_t,
) -> *mut zend_accel_hash_entry {
    return zend_atomic_load_acquire_uintptr(ptr) as *mut zend_accel_hash_entry;
}
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_load_data(
    mut entry: *const zend_accel_hash_entry,
) -> uintptr_t {
    return zend_atomic_load_acquire_uintptr(&raw const (*entry).data);
}
/* Enumerators need the kind and data from the same snapshot. */
#[inline(always)]
unsafe extern "C" fn zend_accel_hash_direct_data(
    mut entry: *const zend_accel_hash_entry,
) -> *mut ::core::ffi::c_void {
    let data: uintptr_t = zend_accel_hash_load_data(entry);
    return if php_zend_type_core::flags_any_set(data, ZEND_ACCEL_HASH_INDIRECT) {
        ::core::ptr::null_mut::<::core::ffi::c_void>()
    } else {
        data as *mut ::core::ffi::c_void
    };
}
pub type accel_time_t = time_t;
pub type _zend_accel_restart_reason = ::core::ffi::c_uint;
pub const ACCEL_RESTART_USER: _zend_accel_restart_reason = 2;
pub const ACCEL_RESTART_HASH: _zend_accel_restart_reason = 1;
pub const ACCEL_RESTART_OOM: _zend_accel_restart_reason = 0;
pub type zend_accel_restart_reason = _zend_accel_restart_reason;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_early_binding {
    pub lcname: *mut zend_string,
    pub rtd_key: *mut zend_string,
    pub lc_parent_name: *mut zend_string,
    pub cache_slot: uint32_t,
}
pub type zend_early_binding = _zend_early_binding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_persistent_script {
    pub script: zend_script,
    pub compiler_halt_offset: zend_long,
    pub ping_auto_globals_mask: ::core::ffi::c_int,
    pub timestamp: accel_time_t,
    pub corrupted: bool,
    pub is_phar: bool,
    pub empty: bool,
    pub num_warnings: uint32_t,
    pub num_early_bindings: uint32_t,
    pub warnings: *mut *mut zend_error_info,
    pub early_bindings: *mut zend_early_binding,
    pub mem: *mut ::core::ffi::c_void,
    pub size: size_t,
    pub dynamic_members: zend_persistent_script_dynamic_members,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_persistent_script_dynamic_members {
    pub last_used: time_t,
    pub hits: zend_ulong,
    pub memory_consumption: ::core::ffi::c_uint,
    pub revalidate: time_t,
}
pub type zend_persistent_script = _zend_persistent_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_directives {
    pub memory_consumption: zend_long,
    pub max_accelerated_files: zend_long,
    pub max_wasted_percentage: ::core::ffi::c_double,
    pub user_blacklist_filename: *mut ::core::ffi::c_char,
    pub force_restart_timeout: zend_long,
    pub use_cwd: bool,
    pub ignore_dups: bool,
    pub validate_timestamps: bool,
    pub revalidate_path: bool,
    pub save_comments: bool,
    pub record_warnings: bool,
    pub protect_memory: bool,
    pub file_override_enabled: bool,
    pub enable_cli: bool,
    pub validate_permission: bool,
    pub validate_root: bool,
    pub revalidate_freq: zend_ulong,
    pub file_update_protection: zend_ulong,
    pub error_log: *mut ::core::ffi::c_char,
    pub memory_model: *mut ::core::ffi::c_char,
    pub log_verbosity_level: zend_long,
    pub optimization_level: zend_long,
    pub opt_debug_level: zend_long,
    pub max_file_size: zend_long,
    pub interned_strings_buffer: zend_long,
    pub restrict_api: *mut ::core::ffi::c_char,
    pub lockfile_path: *mut ::core::ffi::c_char,
    pub file_cache: *mut ::core::ffi::c_char,
    pub file_cache_read_only: bool,
    pub file_cache_only: bool,
    pub file_cache_consistency_checks: bool,
    pub huge_code_pages: bool,
    pub preload: *mut ::core::ffi::c_char,
    pub preload_user: *mut ::core::ffi::c_char,
}
pub type zend_accel_directives = _zend_accel_directives;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_globals {
    pub counted: bool,
    pub enabled: bool,
    pub locked: bool,
    pub accelerator_enabled: bool,
    pub pcre_reseted: bool,
    pub accel_directives: zend_accel_directives,
    pub cwd: *mut zend_string,
    pub include_path: *mut zend_string,
    pub include_path_key: [::core::ffi::c_char; 32],
    pub cwd_key: [::core::ffi::c_char; 32],
    pub include_path_key_len: ::core::ffi::c_int,
    pub include_path_check: bool,
    pub cwd_key_len: ::core::ffi::c_int,
    pub cwd_check: bool,
    pub auto_globals_mask: ::core::ffi::c_int,
    pub request_time: time_t,
    pub last_restart_time: time_t,
    pub xlat_table: HashTable,
    pub root_hash: zend_ulong,
    pub preloaded_internal_run_time_cache: *mut ::core::ffi::c_void,
    pub preloaded_internal_run_time_cache_size: size_t,
    pub preloading: bool,
    pub mem: *mut ::core::ffi::c_void,
    pub current_persistent_script: *mut zend_persistent_script,
    pub cache_opline: *const zend_op,
    pub cache_persistent_script: *mut zend_persistent_script,
    pub key: *mut zend_string,
    pub pending_ce_cache: *mut HashTable,
}
pub type zend_accel_globals = _zend_accel_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string_table {
    pub nTableMask: uint32_t,
    pub nNumOfElements: uint32_t,
    pub start: *mut zend_string,
    pub top: *mut zend_string,
    pub end: *mut zend_string,
    pub saved_top: *mut zend_string,
}
pub type zend_string_table = _zend_string_table;
pub type zend_string_table_pos_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_accel_shared_globals {
    pub hits: zend_ulong,
    pub misses: zend_ulong,
    pub blacklist_misses: zend_ulong,
    pub oom_restarts: zend_ulong,
    pub hash_restarts: zend_ulong,
    pub manual_restarts: zend_ulong,
    pub hash: zend_accel_hash,
    pub map_ptr_last: size_t,
    pub map_ptr_static_last: size_t,
    pub start_time: time_t,
    pub last_restart_time: time_t,
    pub force_restart_time: time_t,
    pub accelerator_enabled: bool,
    pub restart_pending: bool,
    pub restart_reason: zend_accel_restart_reason,
    pub cache_status_before_restart: bool,
    pub restart_in_progress: bool,
    pub jit_counters_stopped: bool,
    pub preload_script: *mut zend_persistent_script,
    pub saved_scripts: *mut *mut zend_persistent_script,
    pub uninitialized_bucket: [uint32_t; 2],
    pub jit_dirty_func_infos: *mut ::core::ffi::c_void,
    pub jit_traces: *mut ::core::ffi::c_void,
    pub jit_exit_groups: *mut *const ::core::ffi::c_void,
    pub interned_strings: zend_string_table,
}
pub type zend_accel_shared_globals = _zend_accel_shared_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
pub type zend_shared_segment = _zend_shared_segment;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_memory_state {
    pub positions: *mut size_t,
    pub shared_free: size_t,
}
pub type zend_shared_memory_state = _zend_shared_memory_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_smm_shared_globals {
    pub shared_segments: *mut *mut zend_shared_segment,
    pub shared_segments_count: ::core::ffi::c_int,
    pub shared_free: size_t,
    pub wasted_shared_memory: size_t,
    pub memory_exhausted: bool,
    pub shared_memory_state: zend_shared_memory_state,
    pub app_shared_globals: *mut ::core::ffi::c_void,
    pub reserved: *mut ::core::ffi::c_void,
    pub reserved_size: size_t,
}
pub type zend_smm_shared_globals = _zend_smm_shared_globals;
pub type zend_regexp_list = _zend_regexp_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist_entry {
    pub path: *mut ::core::ffi::c_char,
    pub path_length: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
}
pub type zend_blacklist_entry = _zend_blacklist_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_blacklist {
    pub entries: *mut zend_blacklist_entry,
    pub size: ::core::ffi::c_int,
    pub pos: ::core::ffi::c_int,
    pub regexp_list: *mut zend_regexp_list,
}
pub type zend_blacklist = _zend_blacklist;
pub type blacklist_apply_func_arg_t =
    Option<unsafe extern "C" fn(*mut zend_blacklist_entry, *mut zval) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_struct {
    pub header: *mut ::core::ffi::c_char,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_headers_struct {
    pub headers: zend_llist,
    pub http_response_code: ::core::ffi::c_int,
    pub send_default_content_type: ::core::ffi::c_uchar,
    pub mimetype: *mut ::core::ffi::c_char,
    pub http_status_line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub shutdown: Option<unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int>,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> ()>,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int>,
    pub send_header:
        Option<unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> ()>,
    pub read_post: Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t>,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ()>,
    pub get_request_time: Option<unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result>,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data:
        Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_char, *mut zval) -> ()>,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub force_http_10: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub get_target_uid: Option<unsafe extern "C" fn(*mut uid_t) -> ::core::ffi::c_int>,
    pub get_target_gid: Option<unsafe extern "C" fn(*mut gid_t) -> ::core::ffi::c_int>,
    pub input_filter: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            *mut *mut ::core::ffi::c_char,
            size_t,
            *mut size_t,
        ) -> ::core::ffi::c_uint,
    >,
    pub ini_defaults: Option<unsafe extern "C" fn(*mut HashTable) -> ()>,
    pub phpinfo_as_text: ::core::ffi::c_int,
    pub ini_entries: *const ::core::ffi::c_char,
    pub additional_functions: *const zend_function_entry,
    pub input_filter_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_uint>,
    pub pre_request_init: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
}
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
pub type sapi_module_struct = _sapi_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_16; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
pub type sapi_globals_struct = _sapi_globals_struct;
pub type zend_jit_globals = _zend_jit_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_jit_globals {
    pub enabled: bool,
    pub on: bool,
    pub trigger: uint8_t,
    pub opt_level: uint8_t,
    pub opt_flags: uint32_t,
    pub options: *const ::core::ffi::c_char,
    pub buffer_size: zend_long,
    pub debug: zend_long,
    pub bisect_limit: zend_long,
    pub prof_threshold: ::core::ffi::c_double,
    pub max_root_traces: zend_long,
    pub max_side_traces: zend_long,
    pub max_exit_counters: zend_long,
    pub hot_loop: zend_long,
    pub hot_func: zend_long,
    pub hot_return: zend_long,
    pub hot_side_exit: zend_long,
    pub blacklist_root_trace: zend_long,
    pub blacklist_side_trace: zend_long,
    pub max_loop_unrolls: zend_long,
    pub max_recursive_calls: zend_long,
    pub max_recursive_returns: zend_long,
    pub max_polymorphic_calls: zend_long,
    pub max_trace_length: zend_long,
    pub symbols: *mut zend_sym_node,
    pub tracing: bool,
    pub current_trace: *mut zend_jit_trace_rec,
    pub current_frame: *mut zend_jit_trace_stack_frame,
    pub bad_root_cache_opline: [*const zend_op; 64],
    pub bad_root_cache_count: [uint8_t; 64],
    pub bad_root_cache_stop: [uint8_t; 64],
    pub bad_root_slot: uint32_t,
    pub exit_counters: *mut uint8_t,
}
pub type zend_jit_trace_stack_frame = _zend_jit_trace_stack_frame;
pub type zend_jit_trace_rec = _zend_jit_trace_rec;
pub type zend_sym_node = _sym_node;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const _ZEND_TYPE_NULLABLE_BIT: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_ALIAS_PTR: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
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
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INCLUDE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_COMPILE_WITHOUT_EXECUTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_COMPILE_PRELOAD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_ACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    add_assoc_double_ex(arg, key, strlen(key), d);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_stringl(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
}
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
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.str_0 as *mut zend_string;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *dest = ::core::ptr::null_mut::<zend_string>();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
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
    } else if 0 != 0 {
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
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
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
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s;
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        );
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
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
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL_0;
    };
}
pub const ACCEL_LOG_WARNING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ACCELERATOR_PRODUCT_NAME: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"Zend OPcache\0") };
static mut arginfo_opcache_reset: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_opcache_get_status: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_opcache_compile_file: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_opcache_invalidate: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_opcache_jit_blacklist: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_opcache_get_configuration: [zend_internal_arg_info; 1] =
    [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            type_mask: 0,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }; 1];
pub static mut ext_functions: [zend_function_entry; 9] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 9];
pub const MIN_ACCEL_FILES: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const MAX_ACCEL_FILES: ::core::ffi::c_int = 1000000 as ::core::ffi::c_int;
static mut orig_file_exists: zif_handler = None;
static mut orig_is_file: zif_handler = None;
static mut orig_is_readable: zif_handler = None;
unsafe extern "C" fn validate_api_restriction() -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.restrict_api.is_null())
        && php_zend_type_core::value_is_nonzero(*accel_globals.accel_directives.restrict_api as ::core::ffi::c_int)
    {
        let mut len: size_t = strlen(accel_globals.accel_directives.restrict_api);
        if php_zend_type_core::ptr_is_absent(sapi_globals.request_info.path_translated.is_null())
            || strlen(sapi_globals.request_info.path_translated) < len
            || memcmp(
                sapi_globals.request_info.path_translated as *const ::core::ffi::c_void,
                accel_globals.accel_directives.restrict_api as *const ::core::ffi::c_void,
                len,
            ) != 0 as ::core::ffi::c_int
        {
            zend_error(
                E_WARNING,
                b"Zend OPcache API is restricted by \"restrict_api\" configuration directive\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMemoryConsumption(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int) && stage != ZEND_INI_STAGE_STARTUP {
        if strcmp(
            sapi_module.name,
            b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache.memory_consumption cannot be changed when OPcache is already set up. Are you using php_admin_value[opcache.memory_consumption] in an individual pool's configuration?\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache.memory_consumption cannot be changed when OPcache is already set up.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    let mut memsize: zend_long =
        atoi(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if memsize < 8 as zend_long {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.memory_consumption is set below the required 8MB.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if (memsize
        > 9223372036854775807 as zend_long
            / (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as zend_long)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *p = (ZEND_LONG_MAX
            & !(1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                as ::core::ffi::c_long) as zend_long;
    } else {
        *p = memsize * (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as zend_long;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateInternedStringsBuffer(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int) && stage != ZEND_INI_STAGE_STARTUP {
        if strcmp(
            sapi_module.name,
            b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache.interned_strings_buffer cannot be changed when OPcache is already set up. Are you using php_admin_value[opcache.interned_strings_buffer] in an individual pool's configuration?\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"opcache.interned_strings_buffer cannot be changed when OPcache is already set up.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    let mut size: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_negative(size) {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.interned_strings_buffer must be greater than or equal to 0, %ld given.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            size,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if size
        > (if (if (4294967295 as ::core::ffi::c_uint as usize)
            .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
            .wrapping_div(
                (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int / 8 as ::core::ffi::c_int)
                    as usize,
            )
            < (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
            ) {
            (4294967295 as ::core::ffi::c_uint as usize)
                .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                .wrapping_div(
                    (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        / 8 as ::core::ffi::c_int) as usize,
                )
        } else {
            (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
            )
        }) < (18446744073709551615 as usize)
            .wrapping_sub(::core::mem::size_of::<zend_accel_shared_globals>() as usize)
            .wrapping_div((1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        {
            (if (4294967295 as ::core::ffi::c_uint as usize)
                .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                .wrapping_div(
                    (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        / 8 as ::core::ffi::c_int) as usize,
                )
                < (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                    ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
                )
            {
                (4294967295 as ::core::ffi::c_uint as usize)
                    .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                    .wrapping_div(
                        (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            / 8 as ::core::ffi::c_int) as usize,
                    )
            } else {
                (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                    ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
                )
            })
        } else {
            (18446744073709551615 as usize)
                .wrapping_sub(::core::mem::size_of::<zend_accel_shared_globals>() as usize)
                .wrapping_div((1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        }) as zend_long
    {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.interned_strings_buffer must be less than or equal to %ld, %ld given.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (if (if (4294967295 as ::core::ffi::c_uint as usize)
                .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                .wrapping_div(
                    (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                        / 8 as ::core::ffi::c_int) as usize,
                )
                < (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                    ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
                ) {
                (4294967295 as ::core::ffi::c_uint as usize)
                    .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                    .wrapping_div(
                        (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            / 8 as ::core::ffi::c_int) as usize,
                    )
            } else {
                (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                    ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<zend_string_table_pos_t>() as usize),
                )
            }) < (18446744073709551615 as usize)
                .wrapping_sub(::core::mem::size_of::<zend_accel_shared_globals>() as usize)
                .wrapping_div((1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
            {
                if (4294967295 as ::core::ffi::c_uint as usize)
                    .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                    .wrapping_div(
                        (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                            / 8 as ::core::ffi::c_int) as usize,
                    )
                    < (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                        ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<zend_string_table_pos_t>() as usize
                            ),
                    )
                {
                    (4294967295 as ::core::ffi::c_uint as usize)
                        .wrapping_sub(::core::mem::size_of::<zend_string_table>() as usize)
                        .wrapping_div(
                            (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
                                / 8 as ::core::ffi::c_int) as usize,
                        )
                } else {
                    (4294967295 as ::core::ffi::c_uint as usize).wrapping_div(
                        ((32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<zend_string_table_pos_t>() as usize
                            ),
                    )
                }
            } else {
                (18446744073709551615 as usize)
                    .wrapping_sub(::core::mem::size_of::<zend_accel_shared_globals>() as usize)
                    .wrapping_div(
                        (1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize,
                    )
            }) as zend_long,
            size,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    *p = size;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMaxAcceleratedFiles(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    let mut size: zend_long =
        atoi(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if size < MIN_ACCEL_FILES as zend_long {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.max_accelerated_files is set below the required minimum (%d).\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            MIN_ACCEL_FILES,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if size > MAX_ACCEL_FILES as zend_long {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.max_accelerated_files is set above the limit (%d).\n\0" as *const u8
                as *const ::core::ffi::c_char,
            MAX_ACCEL_FILES,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    *p = size;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMaxWastedPercentage(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut ::core::ffi::c_double = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut ::core::ffi::c_double;
    let mut percentage: zend_long =
        atoi(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if php_zend_type_core::value_is_nonpositive(percentage) || percentage > 50 as zend_long {
        zend_accel_error(
            ACCEL_LOG_WARNING,
            b"opcache.max_wasted_percentage must be set between 1 and 50.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    *p = percentage as ::core::ffi::c_double / 100.0f64;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnEnable(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if stage == ZEND_INI_STAGE_STARTUP
        || stage == ZEND_INI_STAGE_SHUTDOWN
        || stage == ZEND_INI_STAGE_DEACTIVATE
    {
        return OnUpdateBool(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    } else {
        let mut p: *mut bool =
            (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut bool;
        if zend_ini_parse_bool(new_value) {
            if *p {
                return SUCCESS as ::core::ffi::c_int;
            }
            if stage == ZEND_INI_STAGE_ACTIVATE {
                if strcmp(
                    sapi_module.name,
                    b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Zend OPcache can't be temporarily enabled. Are you using php_admin_value[opcache.enable]=1 in an individual pool's configuration?\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                } else {
                    zend_accel_error(
                        ACCEL_LOG_WARNING,
                        b"Zend OPcache can't be temporarily enabled (it may be only disabled until the end of request)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else {
                zend_error(
                    E_WARNING,
                    b"Zend OPcache can't be temporarily enabled (it may be only disabled until the end of request)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
            return FAILURE as ::core::ffi::c_int;
        } else {
            *p = 0 as ::core::ffi::c_int != 0;
            accel_globals.accelerator_enabled = 0 as ::core::ffi::c_int != 0;
            return SUCCESS as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn OnUpdateFileCache(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        if php_zend_type_core::value_is_zero((*new_value).len) {
            new_value = ::core::ptr::null_mut::<zend_string>();
        }
    }
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateJit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if zend_jit_config(new_value, stage) == SUCCESS as ::core::ffi::c_int {
        return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateJitDebug(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut zend_long =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut zend_long;
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if zend_jit_debug_config(*p, val, stage) == SUCCESS as ::core::ffi::c_int {
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateCounter(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_nonnegative(val) && val < 256 as zend_long {
        let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
            .offset(mh_arg1 as size_t as isize)
            as *mut zend_long;
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_error(
        E_WARNING,
        b"Invalid \"%s\" setting; using default value instead. Should be between 0 and 255\0"
            as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateUnrollC(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_positive(val) && val < ZEND_JIT_TRACE_MAX_CALL_DEPTH as zend_long {
        let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
            .offset(mh_arg1 as size_t as isize)
            as *mut zend_long;
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_error(
        E_WARNING,
        b"Invalid \"%s\" setting. Should be between 1 and %d\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
        ZEND_JIT_TRACE_MAX_CALL_DEPTH,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateUnrollR(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_nonnegative(val) && val < ZEND_JIT_TRACE_MAX_RET_DEPTH as zend_long {
        let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
            .offset(mh_arg1 as size_t as isize)
            as *mut zend_long;
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_error(
        E_WARNING,
        b"Invalid \"%s\" setting. Should be between 0 and %d\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
        ZEND_JIT_TRACE_MAX_RET_DEPTH,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateUnrollL(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if php_zend_type_core::value_is_positive(val) && val < ZEND_JIT_TRACE_MAX_LOOPS_UNROLL as zend_long {
        let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
            .offset(mh_arg1 as size_t as isize)
            as *mut zend_long;
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_error(
        E_WARNING,
        b"Invalid \"%s\" setting. Should be between 1 and %d\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
        ZEND_JIT_TRACE_MAX_LOOPS_UNROLL,
    );
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMaxTraceLength(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut val: zend_long = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    if val > 3 as zend_long && val <= ZEND_JIT_TRACE_MAX_LENGTH as zend_long {
        let mut p: *mut zend_long = (mh_arg2 as *mut ::core::ffi::c_char)
            .offset(mh_arg1 as size_t as isize)
            as *mut zend_long;
        *p = val;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_error(
        E_WARNING,
        b"Invalid \"%s\" setting. Should be between 4 and %d\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*entry).name).val as *mut ::core::ffi::c_char,
        ZEND_JIT_TRACE_MAX_LENGTH,
    );
    return FAILURE as ::core::ffi::c_int;
}
pub static mut ini_entries: [zend_ini_entry_def; 55] = [_zend_ini_entry_def {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    on_modify: None,
    mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    value: ::core::ptr::null::<::core::ffi::c_char>(),
    displayer: None,
    value_length: 0,
    name_length: 0,
    modifiable: 0,
}; 55];
unsafe extern "C" fn filename_is_in_cache(mut filename: *mut zend_string) -> ::core::ffi::c_int {
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !accel_globals.accelerator_enabled
        || accelerator_shm_read_lock() as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    key = accel_make_persistent_key(filename);
    if php_zend_type_core::ptr_is_present(key.is_null()) {
        let mut persistent_script: *mut zend_persistent_script =
            zend_accel_hash_find(&raw mut (*accel_shared_globals).hash, key)
                as *mut zend_persistent_script;
        if php_zend_type_core::ptr_is_present(persistent_script.is_null()) && !(*persistent_script).corrupted {
            if accel_globals.accel_directives.validate_timestamps {
                let mut handle: zend_file_handle = _zend_file_handle {
                    handle: C2RustUnnamed_15 {
                        fp: ::core::ptr::null_mut::<FILE>(),
                    },
                    filename: ::core::ptr::null_mut::<zend_string>(),
                    opened_path: ::core::ptr::null_mut::<zend_string>(),
                    type_0: 0,
                    primary_script: false,
                    in_list: false,
                    buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    len: 0,
                };
                zend_stream_init_filename_ex(&raw mut handle, filename as *mut zend_string);
                ret = if validate_timestamp_and_record_ex(persistent_script, &raw mut handle)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                };
                zend_destroy_file_handle(&raw mut handle);
            } else {
                ret = 1 as ::core::ffi::c_int;
            }
        }
    }
    accelerator_shm_read_unlock();
    return ret;
}
unsafe extern "C" fn filename_is_in_file_cache(
    mut filename: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut realpath: *mut zend_string =
        zend_resolve_path.expect("non-null function pointer")(filename);
    if php_zend_type_core::ptr_is_absent(realpath.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    let mut handle: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_15 {
            fp: ::core::ptr::null_mut::<FILE>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        opened_path: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        primary_script: false,
        in_list: false,
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
    };
    zend_stream_init_filename_ex(&raw mut handle, filename as *mut zend_string);
    handle.opened_path = realpath as *mut zend_string;
    let mut result: *mut zend_persistent_script =
        zend_file_cache_script_load_ex(&raw mut handle, true_0 != 0);
    zend_destroy_file_handle(&raw mut handle);
    return (result != NULL_1 as *mut zend_persistent_script) as ::core::ffi::c_int;
}
unsafe extern "C" fn accel_file_in_cache(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_one((*execute_data).This.u2.num_args) {
        let mut zv: *mut zval = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING
            && (*(*zv).value.str_0).len != 0 as size_t
        {
            return filename_is_in_cache((*zv).value.str_0 as *mut zend_string);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn accel_file_exists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if accel_file_in_cache(execute_data, return_value) != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        orig_file_exists.expect("non-null function pointer")(execute_data, return_value);
    };
}
unsafe extern "C" fn accel_is_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if accel_file_in_cache(execute_data, return_value) != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        orig_is_file.expect("non-null function pointer")(execute_data, return_value);
    };
}
unsafe extern "C" fn accel_is_readable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if accel_file_in_cache(execute_data, return_value) != 0 {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        orig_is_readable.expect("non-null function pointer")(execute_data, return_value);
    };
}
unsafe extern "C" fn zm_startup_zend_accelerator(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    start_accel_extension();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_register_ini_entries() {
    let mut module: *mut zend_module_entry = zend_hash_str_find_ptr_lc(
        &raw mut module_registry,
        ACCELERATOR_PRODUCT_NAME.as_ptr(),
        strlen(ACCELERATOR_PRODUCT_NAME.as_ptr()),
    ) as *mut zend_module_entry;
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        (*module).module_number,
        (*module).type_0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_override_file_functions() {
    let mut old_function: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if php_zend_type_core::value_is_nonzero(accel_globals.enabled as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.file_override_enabled as ::core::ffi::c_int)
    {
        if file_cache_only {
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"file_override_enabled has no effect when file_cache_only is set\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        old_function = zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"file_exists\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function;
        if php_zend_type_core::ptr_is_present(old_function.is_null()) {
            // Round 517 (harness): the function table is rebuilt per
            // request and this override re-runs on it; on the first
            // request accel_post_startup already installed it, and
            // re-saving the accel handler as the original would make
            // it call itself. Skip when already installed.
            let accel_handler = Some(
                accel_file_exists as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ) as zif_handler;
            if (*old_function).internal_function.handler != accel_handler {
                orig_file_exists = (*old_function).internal_function.handler;
                (*old_function).internal_function.handler = accel_handler;
            }
        }
        old_function = zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"is_file\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function;
        if php_zend_type_core::ptr_is_present(old_function.is_null()) {
            // Round 517 (harness): the function table is rebuilt per
            // request and this override re-runs on it; on the first
            // request accel_post_startup already installed it, and
            // re-saving the accel handler as the original would make
            // it call itself. Skip when already installed.
            let accel_handler = Some(
                accel_is_file as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ) as zif_handler;
            if (*old_function).internal_function.handler != accel_handler {
                orig_is_file = (*old_function).internal_function.handler;
                (*old_function).internal_function.handler = accel_handler;
            }
        }
        old_function = zend_hash_str_find_ptr(
            compiler_globals.function_table,
            b"is_readable\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_function;
        if php_zend_type_core::ptr_is_present(old_function.is_null()) {
            // Round 517 (harness): the function table is rebuilt per
            // request and this override re-runs on it; on the first
            // request accel_post_startup already installed it, and
            // re-saving the accel handler as the original would make
            // it call itself. Skip when already installed.
            let accel_handler = Some(
                accel_is_readable as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ) as zif_handler;
            if (*old_function).internal_function.handler != accel_handler {
                orig_is_readable = (*old_function).internal_function.handler;
                (*old_function).internal_function.handler = accel_handler;
            }
        }
    }
}
unsafe extern "C" fn zm_shutdown_zend_accelerator(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_unregister_ini_entries_ex(module_number, type_0);
    accel_shutdown();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_accel_info(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    if php_zend_type_core::value_is_nonzero(accel_globals.accelerator_enabled as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(file_cache_only as ::core::ffi::c_int)
    {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Opcode Caching\0" as *const u8 as *const ::core::ffi::c_char,
            b"Up and Running\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Opcode Caching\0" as *const u8 as *const ::core::ffi::c_char,
            b"Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::value_is_nonzero(accel_globals.enabled as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_startup_ok as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.optimization_level)
    {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Optimization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"Optimization\0" as *const u8 as *const ::core::ffi::c_char,
            b"Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if !file_cache_only {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SHM Cache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"SHM Cache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"File Cache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"File Cache\0" as *const u8 as *const ::core::ffi::c_char,
            b"Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if jit_globals.enabled {
        if jit_globals.on {
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"JIT\0" as *const u8 as *const ::core::ffi::c_char,
                b"On\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"JIT\0" as *const u8 as *const ::core::ffi::c_char,
                b"Off\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"JIT\0" as *const u8 as *const ::core::ffi::c_char,
            b"Disabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if file_cache_only {
        if !accel_startup_ok || php_zend_type_core::ptr_is_present(zps_api_failure_reason.is_null()) {
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Startup Failed\0" as *const u8 as *const ::core::ffi::c_char,
                zps_api_failure_reason,
            );
        } else {
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Startup\0" as *const u8 as *const ::core::ffi::c_char,
                b"OK\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else if accel_globals.enabled {
        if !accel_startup_ok || php_zend_type_core::ptr_is_present(zps_api_failure_reason.is_null()) {
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Startup Failed\0" as *const u8 as *const ::core::ffi::c_char,
                zps_api_failure_reason,
            );
        } else {
            let mut buf: [::core::ffi::c_char; 32] = [0; 32];
            let mut start_time: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut restart_time: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut force_restart_time: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut date_ISO8601: *mut zval = zend_get_constant_str(
                b"DATE_ISO8601\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Startup\0" as *const u8 as *const ::core::ffi::c_char,
                b"OK\0" as *const u8 as *const ::core::ffi::c_char,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Shared memory model\0" as *const u8 as *const ::core::ffi::c_char,
                zend_accel_get_shared_model(),
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).hits,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Cache hits\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::value_is_nonzero((*smm_shared_globals).memory_exhausted as ::core::ffi::c_int) {
                    (*accel_shared_globals).misses
                } else {
                    (*accel_shared_globals)
                        .misses
                        .wrapping_sub((*accel_shared_globals).blacklist_misses)
                },
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Cache misses\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (accel_globals.accel_directives.memory_consumption as size_t)
                    .wrapping_sub(zend_shared_alloc_get_free_memory())
                    .wrapping_sub((*smm_shared_globals).wasted_shared_memory),
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Used memory\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                zend_shared_alloc_get_free_memory(),
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Free memory\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                (*smm_shared_globals).wasted_shared_memory,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Wasted memory\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present((*accel_shared_globals).interned_strings.start.is_null())
                && php_zend_type_core::ptr_is_present((*accel_shared_globals).interned_strings.end.is_null())
            {
                ap_php_snprintf(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                    b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                    ((*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
                        .offset_from(
                            accel_shared_globals.offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_char,
                        ) as ::core::ffi::c_long as size_t,
                );
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Interned Strings Used memory\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut buf as *mut ::core::ffi::c_char,
                );
                ap_php_snprintf(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                    b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                    ((*accel_shared_globals).interned_strings.end as *mut ::core::ffi::c_char)
                        .offset_from(
                            (*accel_shared_globals).interned_strings.top
                                as *mut ::core::ffi::c_char,
                        ) as ::core::ffi::c_long as size_t,
                );
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Interned Strings Free memory\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut buf as *mut ::core::ffi::c_char,
                );
            }
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).hash.num_direct_entries,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Cached scripts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).hash.num_entries,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Cached keys\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).hash.max_num_entries,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Max keys\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).oom_restarts,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"OOM restarts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).hash_restarts,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Hash keys restarts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*accel_shared_globals).manual_restarts,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Manual restarts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut buf as *mut ::core::ffi::c_char,
            );
            start_time = php_format_date(
                &raw mut (*(*date_ISO8601).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*date_ISO8601).value.str_0).len,
                (*accel_shared_globals).start_time,
                1 as ::core::ffi::c_int != 0,
            );
            php_info_print_table_row(
                2 as ::core::ffi::c_int,
                b"Start time\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*start_time).val as *mut ::core::ffi::c_char,
            );
            zend_string_release(start_time as *mut zend_string);
            if php_zend_type_core::value_is_nonzero((*accel_shared_globals).last_restart_time) {
                restart_time = php_format_date(
                    &raw mut (*(*date_ISO8601).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*date_ISO8601).value.str_0).len,
                    (*accel_shared_globals).last_restart_time,
                    1 as ::core::ffi::c_int != 0,
                );
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Last restart time\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*restart_time).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(restart_time as *mut zend_string);
            } else {
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Last restart time\0" as *const u8 as *const ::core::ffi::c_char,
                    b"none\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::value_is_nonzero((*accel_shared_globals).force_restart_time) {
                force_restart_time = php_format_date(
                    &raw mut (*(*date_ISO8601).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*date_ISO8601).value.str_0).len,
                    (*accel_shared_globals).force_restart_time,
                    1 as ::core::ffi::c_int != 0,
                );
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Last force restart time\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*force_restart_time).val as *mut ::core::ffi::c_char,
                );
                zend_string_release(force_restart_time as *mut zend_string);
            } else {
                php_info_print_table_row(
                    2 as ::core::ffi::c_int,
                    b"Last force restart time\0" as *const u8 as *const ::core::ffi::c_char,
                    b"none\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub static mut opcache_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: ACCELERATOR_PRODUCT_NAME.as_ptr(),
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_zend_accelerator
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_zend_accelerator
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_zend_accelerator
                as unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
        ),
        request_shutdown_func: None,
        info_func: Some(zend_accel_info as unsafe extern "C" fn(*mut zend_module_entry) -> ()),
        version: PHP_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL_1,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: Some(accel_post_deactivate as unsafe extern "C" fn() -> zend_result),
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe extern "C" fn accelerator_get_scripts(mut return_value: *mut zval) -> ::core::ffi::c_int {
    let mut i: uint32_t = 0;
    let mut persistent_script_report: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut cache_entry: *mut zend_accel_hash_entry =
        ::core::ptr::null_mut::<zend_accel_hash_entry>();
    let mut ta: *mut tm = ::core::ptr::null_mut::<tm>();
    if !accel_globals.accelerator_enabled
        || accelerator_shm_read_lock() as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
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
    i = 0 as uint32_t;
    while i < (*accel_shared_globals).hash.max_num_entries {
        cache_entry = zend_accel_hash_load_entry(
            (*accel_shared_globals).hash.hash_table.offset(i as isize),
        );
        while php_zend_type_core::ptr_is_present(cache_entry.is_null()) {
            let mut script: *mut zend_persistent_script =
                ::core::ptr::null_mut::<zend_persistent_script>();
            let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut len: size_t = 0;
            script = zend_accel_hash_direct_data(cache_entry)
                as *mut zend_persistent_script;
            if php_zend_type_core::ptr_is_present(script.is_null()) {
                let mut __arr_0: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z_0: *mut zval = &raw mut persistent_script_report;
                (*__z_0).value.arr = __arr_0 as *mut zend_array;
                (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_str(
                    &raw mut persistent_script_report,
                    b"full_path\0" as *const u8 as *const ::core::ffi::c_char,
                    zend_string_dup(
                        (*script).script.filename as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string,
                );
                add_assoc_long(
                    &raw mut persistent_script_report,
                    b"hits\0" as *const u8 as *const ::core::ffi::c_char,
                    (*script).dynamic_members.hits as zend_long,
                );
                add_assoc_long(
                    &raw mut persistent_script_report,
                    b"memory_consumption\0" as *const u8 as *const ::core::ffi::c_char,
                    (*script).dynamic_members.memory_consumption as zend_long,
                );
                ta = localtime(&raw mut (*script).dynamic_members.last_used);
                str = asctime(ta);
                len = strlen(str);
                if php_zend_type_core::value_is_positive(len)
                    && *str.offset(len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                        == '\n' as i32
                {
                    len = len.wrapping_sub(1);
                }
                add_assoc_stringl(
                    &raw mut persistent_script_report,
                    b"last_used\0" as *const u8 as *const ::core::ffi::c_char,
                    str,
                    len,
                );
                add_assoc_long(
                    &raw mut persistent_script_report,
                    b"last_used_timestamp\0" as *const u8 as *const ::core::ffi::c_char,
                    (*script).dynamic_members.last_used as zend_long,
                );
                if accel_globals.accel_directives.validate_timestamps {
                    add_assoc_long(
                        &raw mut persistent_script_report,
                        b"timestamp\0" as *const u8 as *const ::core::ffi::c_char,
                        (*script).timestamp as zend_long,
                    );
                }
                add_assoc_long(
                    &raw mut persistent_script_report,
                    b"revalidate\0" as *const u8 as *const ::core::ffi::c_char,
                    (*script).dynamic_members.revalidate as zend_long,
                );
                zend_hash_update(
                    (*return_value).value.arr as *mut HashTable,
                    (*cache_entry).key as *mut zend_string,
                    &raw mut persistent_script_report,
                );
            }
            cache_entry = (*cache_entry).next;
        }
        i = i.wrapping_add(1);
    }
    accelerator_shm_read_unlock();
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_get_status(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut reqs: zend_long = 0;
    let mut memory_usage: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut statistics: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut scripts: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fetch_scripts: bool = 1 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fetch_scripts,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !accel_startup_ok {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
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
    add_assoc_bool(
        return_value,
        b"opcache_enabled\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accelerator_enabled,
    );
    if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
        add_assoc_string(
            return_value,
            b"file_cache\0" as *const u8 as *const ::core::ffi::c_char,
            accel_globals.accel_directives.file_cache,
        );
    }
    if file_cache_only {
        add_assoc_bool(
            return_value,
            b"file_cache_only\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int != 0,
        );
        return;
    }
    add_assoc_bool(
        return_value,
        b"cache_full\0" as *const u8 as *const ::core::ffi::c_char,
        (*smm_shared_globals).memory_exhausted,
    );
    add_assoc_bool(
        return_value,
        b"restart_pending\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).restart_pending,
    );
    add_assoc_bool(
        return_value,
        b"restart_in_progress\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).restart_in_progress,
    );
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut memory_usage;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        &raw mut memory_usage,
        b"used_memory\0" as *const u8 as *const ::core::ffi::c_char,
        (accel_globals.accel_directives.memory_consumption as size_t)
            .wrapping_sub(zend_shared_alloc_get_free_memory())
            .wrapping_sub((*smm_shared_globals).wasted_shared_memory) as zend_long,
    );
    add_assoc_long(
        &raw mut memory_usage,
        b"free_memory\0" as *const u8 as *const ::core::ffi::c_char,
        zend_shared_alloc_get_free_memory() as zend_long,
    );
    add_assoc_long(
        &raw mut memory_usage,
        b"wasted_memory\0" as *const u8 as *const ::core::ffi::c_char,
        (*smm_shared_globals).wasted_shared_memory as zend_long,
    );
    add_assoc_double(
        &raw mut memory_usage,
        b"current_wasted_percentage\0" as *const u8 as *const ::core::ffi::c_char,
        (*smm_shared_globals).wasted_shared_memory as ::core::ffi::c_double
            / accel_globals.accel_directives.memory_consumption as ::core::ffi::c_double
            * 100.0f64,
    );
    add_assoc_zval(
        return_value,
        b"memory_usage\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut memory_usage,
    );
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).interned_strings.start.is_null())
        && php_zend_type_core::ptr_is_present((*accel_shared_globals).interned_strings.end.is_null())
    {
        let mut interned_strings_usage: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr_1: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_1: *mut zval = &raw mut interned_strings_usage;
        (*__z_1).value.arr = __arr_1 as *mut zend_array;
        (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_long(
            &raw mut interned_strings_usage,
            b"buffer_size\0" as *const u8 as *const ::core::ffi::c_char,
            ((*accel_shared_globals).interned_strings.end as *mut ::core::ffi::c_char).offset_from(
                accel_shared_globals.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            ) as zend_long,
        );
        add_assoc_long(
            &raw mut interned_strings_usage,
            b"used_memory\0" as *const u8 as *const ::core::ffi::c_char,
            ((*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char).offset_from(
                accel_shared_globals.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            ) as zend_long,
        );
        add_assoc_long(
            &raw mut interned_strings_usage,
            b"free_memory\0" as *const u8 as *const ::core::ffi::c_char,
            ((*accel_shared_globals).interned_strings.end as *mut ::core::ffi::c_char).offset_from(
                (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char,
            ) as zend_long,
        );
        add_assoc_long(
            &raw mut interned_strings_usage,
            b"number_of_strings\0" as *const u8 as *const ::core::ffi::c_char,
            (*accel_shared_globals).interned_strings.nNumOfElements as zend_long,
        );
        add_assoc_zval(
            return_value,
            b"interned_strings_usage\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut interned_strings_usage,
        );
    }
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = &raw mut statistics;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long(
        &raw mut statistics,
        b"num_cached_scripts\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).hash.num_direct_entries as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"num_cached_keys\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).hash.num_entries as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"max_cached_keys\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).hash.max_num_entries as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"hits\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).hits as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"start_time\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).start_time as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"last_restart_time\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).last_restart_time as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"oom_restarts\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).oom_restarts as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"hash_restarts\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).hash_restarts as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"manual_restarts\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).manual_restarts as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"misses\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero((*smm_shared_globals).memory_exhausted as ::core::ffi::c_int) {
            (*accel_shared_globals).misses
        } else {
            (*accel_shared_globals)
                .misses
                .wrapping_sub((*accel_shared_globals).blacklist_misses)
        }) as zend_long,
    );
    add_assoc_long(
        &raw mut statistics,
        b"blacklist_misses\0" as *const u8 as *const ::core::ffi::c_char,
        (*accel_shared_globals).blacklist_misses as zend_long,
    );
    reqs = (*accel_shared_globals)
        .hits
        .wrapping_add((*accel_shared_globals).misses) as zend_long;
    add_assoc_double(
        &raw mut statistics,
        b"blacklist_miss_ratio\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(reqs) {
            (*accel_shared_globals).blacklist_misses as ::core::ffi::c_double
                / reqs as ::core::ffi::c_double
                * 100.0f64
        } else {
            0 as ::core::ffi::c_int as ::core::ffi::c_double
        },
    );
    add_assoc_double(
        &raw mut statistics,
        b"opcache_hit_rate\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::value_is_nonzero(reqs) {
            (*accel_shared_globals).hits as ::core::ffi::c_double / reqs as ::core::ffi::c_double
                * 100.0f64
        } else {
            0 as ::core::ffi::c_int as ::core::ffi::c_double
        },
    );
    add_assoc_zval(
        return_value,
        b"opcache_statistics\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut statistics,
    );
    if php_zend_type_core::ptr_is_present((*accel_shared_globals).preload_script.is_null()) {
        let mut __arr_3: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z_3: *mut zval = &raw mut statistics;
        (*__z_3).value.arr = __arr_3 as *mut zend_array;
        (*__z_3).u1.type_info = IS_ARRAY_EX as uint32_t;
        add_assoc_long(
            &raw mut statistics,
            b"memory_consumption\0" as *const u8 as *const ::core::ffi::c_char,
            (*(*accel_shared_globals).preload_script)
                .dynamic_members
                .memory_consumption as zend_long,
        );
        if zend_hash_num_elements(
            &raw mut (*(*accel_shared_globals).preload_script)
                .script
                .function_table,
        ) != 0
        {
            let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
            let mut __arr_4: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_4: *mut zval = &raw mut scripts;
            (*__z_4).value.arr = __arr_4 as *mut zend_array;
            (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut __ht: *const HashTable = &raw mut (*(*accel_shared_globals).preload_script)
                .script
                .function_table;
            let mut _p: *mut Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end: *const Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset((*__ht).nNumUsed as isize);
            while _p != _end as *mut Bucket {
                let mut _z: *mut zval = &raw mut (*_p).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    op_array = (*_z).value.ptr as *mut zend_op_array;
                    add_next_index_str(&raw mut scripts, (*op_array).function_name);
                }
                _p = _p.offset(1);
            }
            add_assoc_zval(
                &raw mut statistics,
                b"functions\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut scripts,
            );
        }
        if zend_hash_num_elements(
            &raw mut (*(*accel_shared_globals).preload_script).script.class_table,
        ) != 0
        {
            let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut __arr_5: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_5: *mut zval = &raw mut scripts;
            (*__z_5).value.arr = __arr_5 as *mut zend_array;
            (*__z_5).u1.type_info = IS_ARRAY_EX as uint32_t;
            let mut __ht_0: *const HashTable =
                &raw mut (*(*accel_shared_globals).preload_script).script.class_table;
            let mut _p_0: *mut Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_0: *const Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset((*__ht_0).nNumUsed as isize);
            while _p_0 != _end_0 as *mut Bucket {
                let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    key = (*_p_0).key as *mut zend_string;
                    zv = _z_0;
                    if zval_get_type(zv) as ::core::ffi::c_int == IS_ALIAS_PTR {
                        add_next_index_str(&raw mut scripts, key);
                    } else {
                        add_next_index_str(&raw mut scripts, (*(*zv).value.ce).name);
                    }
                }
                _p_0 = _p_0.offset(1);
            }
            add_assoc_zval(
                &raw mut statistics,
                b"classes\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut scripts,
            );
        }
        if php_zend_type_core::ptr_is_present((*accel_shared_globals).saved_scripts.is_null()) {
            let mut p: *mut *mut zend_persistent_script = (*accel_shared_globals).saved_scripts;
            let mut __arr_6: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_6: *mut zval = &raw mut scripts;
            (*__z_6).value.arr = __arr_6 as *mut zend_array;
            (*__z_6).u1.type_info = IS_ARRAY_EX as uint32_t;
            while php_zend_type_core::ptr_is_present((*p).is_null()) {
                add_next_index_str(&raw mut scripts, (**p).script.filename);
                p = p.offset(1);
            }
            add_assoc_zval(
                &raw mut statistics,
                b"scripts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut scripts,
            );
        }
        add_assoc_zval(
            return_value,
            b"preload_statistics\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut statistics,
        );
    }
    if fetch_scripts {
        if accelerator_get_scripts(&raw mut scripts) != 0 {
            add_assoc_zval(
                return_value,
                b"scripts\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut scripts,
            );
        }
    }
    zend_jit_status(return_value);
}
unsafe extern "C" fn add_blacklist_path(
    mut p: *mut zend_blacklist_entry,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    add_next_index_stringl(return_value, (*p).path, (*p).path_length as size_t);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_get_configuration(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut directives: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut version: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut blacklist: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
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
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut directives;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_bool(
        &raw mut directives,
        b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.enabled,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.enable_cli\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.enable_cli,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.use_cwd\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.use_cwd,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.validate_timestamps\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.validate_timestamps,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.validate_permission\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.validate_permission,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.validate_root\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.validate_root,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.dups_fix\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.ignore_dups,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.revalidate_path\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.revalidate_path,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.log_verbosity_level\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.log_verbosity_level,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.memory_consumption\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.memory_consumption,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.interned_strings_buffer\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.interned_strings_buffer,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.max_accelerated_files\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.max_accelerated_files,
    );
    add_assoc_double(
        &raw mut directives,
        b"opcache.max_wasted_percentage\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.max_wasted_percentage,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.force_restart_timeout\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.force_restart_timeout,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.revalidate_freq\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.revalidate_freq as zend_long,
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.preferred_memory_model\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.memory_model.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.memory_model as *const ::core::ffi::c_char
        },
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.blacklist_filename\0" as *const u8 as *const ::core::ffi::c_char,
        if accel_globals
            .accel_directives
            .user_blacklist_filename
            .is_null()
        {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.user_blacklist_filename as *const ::core::ffi::c_char
        },
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.max_file_size\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.max_file_size,
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.error_log\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.error_log.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.error_log as *const ::core::ffi::c_char
        },
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.protect_memory\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.protect_memory,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.save_comments\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.save_comments,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.record_warnings\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.record_warnings,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.enable_file_override\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.file_override_enabled,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.optimization_level\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.optimization_level,
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.lockfile_path\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.lockfile_path.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.lockfile_path as *const ::core::ffi::c_char
        },
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.file_cache\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_present(accel_globals.accel_directives.file_cache.is_null()) {
            accel_globals.accel_directives.file_cache as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.file_cache_read_only\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.file_cache_read_only,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.file_cache_only\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.file_cache_only,
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.file_cache_consistency_checks\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.file_cache_consistency_checks,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.file_update_protection\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.file_update_protection as zend_long,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.opt_debug_level\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.opt_debug_level,
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.restrict_api\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.restrict_api.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.restrict_api as *const ::core::ffi::c_char
        },
    );
    add_assoc_bool(
        &raw mut directives,
        b"opcache.huge_code_pages\0" as *const u8 as *const ::core::ffi::c_char,
        accel_globals.accel_directives.huge_code_pages,
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.preload\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.preload.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.preload as *const ::core::ffi::c_char
        },
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.preload_user\0" as *const u8 as *const ::core::ffi::c_char,
        if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.preload_user.is_null()) {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            accel_globals.accel_directives.preload_user as *const ::core::ffi::c_char
        },
    );
    add_assoc_string(
        &raw mut directives,
        b"opcache.jit\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.options,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_buffer_size\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.buffer_size,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_debug\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.debug,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_bisect_limit\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.bisect_limit,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_blacklist_root_trace\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.blacklist_root_trace,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_blacklist_side_trace\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.blacklist_side_trace,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_hot_func\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.hot_func,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_hot_loop\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.hot_loop,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_hot_return\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.hot_return,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_hot_side_exit\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.hot_side_exit,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_exit_counters\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_exit_counters,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_loop_unrolls\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_loop_unrolls,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_polymorphic_calls\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_polymorphic_calls,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_recursive_calls\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_recursive_calls,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_recursive_returns\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_recursive_returns,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_root_traces\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_root_traces,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_side_traces\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_side_traces,
    );
    add_assoc_double(
        &raw mut directives,
        b"opcache.jit_prof_threshold\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.prof_threshold,
    );
    add_assoc_long(
        &raw mut directives,
        b"opcache.jit_max_trace_length\0" as *const u8 as *const ::core::ffi::c_char,
        jit_globals.max_trace_length,
    );
    add_assoc_zval(
        return_value,
        b"directives\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut directives,
    );
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = &raw mut version;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_string(
        &raw mut version,
        b"version\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_VERSION.as_ptr(),
    );
    add_assoc_string(
        &raw mut version,
        b"opcache_product_name\0" as *const u8 as *const ::core::ffi::c_char,
        ACCELERATOR_PRODUCT_NAME.as_ptr(),
    );
    add_assoc_zval(
        return_value,
        b"version\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut version,
    );
    let mut __arr_2: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_2: *mut zval = &raw mut blacklist;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    zend_accel_blacklist_apply(
        &raw mut accel_blacklist,
        Some(
            add_blacklist_path
                as unsafe extern "C" fn(*mut zend_blacklist_entry, *mut zval) -> ::core::ffi::c_int,
        ),
        &raw mut blacklist as *mut ::core::ffi::c_void,
    );
    add_assoc_zval(
        return_value,
        b"blacklist\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut blacklist,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_reset(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !accel_globals.enabled || !accel_startup_ok || !(*accel_shared_globals).accelerator_enabled {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    zend_shared_alloc_lock();
    zend_accel_schedule_restart(ACCEL_RESTART_USER);
    zend_shared_alloc_unlock();
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_invalidate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut script_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut force: bool = 0 as ::core::ffi::c_int != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S|b\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut script_name,
        &raw mut force,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if zend_accel_invalidate(script_name, force) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_compile_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut script_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut handle: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_15 {
            fp: ::core::ptr::null_mut::<FILE>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        opened_path: ::core::ptr::null_mut::<zend_string>(),
        type_0: 0,
        primary_script: false,
        in_list: false,
        buf: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
    };
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut orig_execute_data: *mut zend_execute_data =
        ::core::ptr::null_mut::<zend_execute_data>();
    let mut orig_compiler_options: uint32_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut script_name,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !accel_startup_ok {
        zend_error(
            E_NOTICE,
            b"Zend OPcache has not been properly started, can't compile file\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    zend_stream_init_filename_ex(&raw mut handle, script_name as *mut zend_string);
    orig_execute_data = executor_globals.current_execute_data as *mut zend_execute_data;
    orig_compiler_options = compiler_globals.compiler_options as uint32_t;
    compiler_globals.compiler_options |= ZEND_COMPILE_WITHOUT_EXECUTION as uint32_t;
    if php_zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_PRELOAD as uint32_t) {
        op_array = persistent_compile_file(&raw mut handle, ZEND_INCLUDE);
    } else {
        let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
        let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
            __jmpbuf: [0; 8],
            __mask_was_saved: 0,
            __saved_mask: __sigset_t { __val: [0; 16] },
        }; 1];
        executor_globals.bailout = &raw mut __bailout;
        if __sigsetjmp(
            &raw mut __bailout as *mut __jmp_buf_tag,
            0 as ::core::ffi::c_int,
        ) == 0 as ::core::ffi::c_int
        {
            op_array = persistent_compile_file(&raw mut handle, ZEND_INCLUDE);
        } else {
            executor_globals.bailout = __orig_bailout;
            executor_globals.current_execute_data = orig_execute_data as *mut _zend_execute_data;
            zend_error(
                E_WARNING,
                b"Zend OPcache could not compile file %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*handle.filename).val as *mut ::core::ffi::c_char,
            );
        }
        executor_globals.bailout = __orig_bailout;
    }
    compiler_globals.compiler_options = orig_compiler_options as uint32_t;
    if php_zend_type_core::ptr_is_present(op_array.is_null()) {
        destroy_op_array(op_array);
        _efree(op_array as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    }
    zend_destroy_file_handle(&raw mut handle);
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_is_script_cached(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut script_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args as uint32_t;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args as uint32_t, _max_num_args as uint32_t);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut script_name,
                    0 as ::core::ffi::c_int != 0,
                    _i as uint32_t,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i as uint32_t, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !accel_globals.accelerator_enabled {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if filename_is_in_cache(script_name) != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_opcache_is_script_cached_in_file_cache(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut script_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args as uint32_t;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_41: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args as uint32_t, _max_num_args as uint32_t);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 14447253356787937536;
            } else {
                current_block_41 = 12124785117276362961;
            }
        } else {
            current_block_41 = 12124785117276362961;
        }
        match current_block_41 {
            14447253356787937536 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_str(
                    _arg,
                    &raw mut script_name,
                    0 as ::core::ffi::c_int != 0,
                    _i as uint32_t,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i as uint32_t, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_zero(validate_api_restriction()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if !(php_zend_type_core::value_is_nonzero(accel_globals.accelerator_enabled as ::core::ffi::c_int)
        || php_zend_type_core::value_is_nonzero(accel_globals.accel_directives.file_cache_only as ::core::ffi::c_int))
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::ptr_is_absent(accel_globals.accel_directives.file_cache.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if filename_is_in_file_cache(script_name) != 0 {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
pub const ZEND_JIT_TRACE_MAX_LENGTH: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const ZEND_JIT_TRACE_MAX_CALL_DEPTH: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const ZEND_JIT_TRACE_MAX_RET_DEPTH: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_JIT_TRACE_MAX_LOOPS_UNROLL: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };
unsafe extern "C" fn run_static_initializers() {
    arginfo_opcache_reset = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_1,
            type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                    as uint32_t
            } else {
                (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                    (1 as uint32_t) << 21 as ::core::ffi::c_int
                } else {
                    (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                        (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    } else {
                        (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                    }) as uint32_t
                })
            }) | (if 0 as ::core::ffi::c_int != 0 {
                0x2 as uint32_t
            } else {
                0 as uint32_t
            }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })
                | (if 0 as ::core::ffi::c_int != 0 {
                    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                })) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    arginfo_opcache_get_status = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        }))) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"include_scripts\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"true\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_opcache_compile_file = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_opcache_invalidate = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"filename\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 6 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 6 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 6 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"force\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 18 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 18 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 18 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: b"false\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_opcache_jit_blacklist = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_1,
                type_mask: (if 14 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 14 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 14 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
                            (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                                | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                        } else {
                            (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                }) | (if 0 as ::core::ffi::c_int != 0 {
                    0x2 as uint32_t
                } else {
                    0 as uint32_t
                }) | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_internal_arg_info {
            name: b"closure\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: b"Closure\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                type_mask: (1 as uint32_t) << 23 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        _ZEND_TYPE_NULLABLE_BIT as uint32_t
                    } else {
                        0 as uint32_t
                    })
                    | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })
                        | (if 0 as ::core::ffi::c_int != 0 {
                            (1 as ::core::ffi::c_int)
                                << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                        } else {
                            0 as ::core::ffi::c_int
                        })) as uint32_t,
            },
            default_value: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    arginfo_opcache_get_configuration = [_zend_internal_arg_info {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: zend_type {
            ptr: NULL_1,
            type_mask: ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | ((0 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 2 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        (1 as ::core::ffi::c_int)
                            << 25 as ::core::ffi::c_int + 4 as ::core::ffi::c_int
                    } else {
                        0 as ::core::ffi::c_int
                    }))) as uint32_t,
        },
        default_value: ::core::ptr::null::<::core::ffi::c_char>(),
    }];
    ext_functions = [
        _zend_function_entry {
            fname: b"opcache_reset\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_reset as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_reset as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_get_status\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_get_status
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_get_status as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_compile_file\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_compile_file
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_compile_file as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_invalidate\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_invalidate
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_invalidate as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_jit_blacklist\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_jit_blacklist
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_jit_blacklist as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_get_configuration\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_get_configuration
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_get_configuration
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_is_script_cached\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_is_script_cached
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_compile_file as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"opcache_is_script_cached_in_file_cache\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_opcache_is_script_cached_in_file_cache
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_opcache_compile_file as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
    ini_entries = [
        _zend_ini_entry_def {
            name: b"opcache.enable\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnEnable
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 1 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.use_cwd\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.validate_timestamps\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 50 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.validate_permission\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 57 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.validate_root\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 58 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.dups_fix\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 49 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.revalidate_path\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 51 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.log_verbosity_level\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 96 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.memory_consumption\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMemoryConsumption
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"128\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.interned_strings_buffer\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateInternedStringsBuffer
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 128 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.max_accelerated_files\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMaxAcceleratedFiles
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"10000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.max_wasted_percentage\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMaxWastedPercentage
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"5\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.force_restart_timeout\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"180\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.revalidate_freq\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 64 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.file_update_protection\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 72 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.preferred_memory_model\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStringUnempty
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 88 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.blacklist_filename\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 32 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.max_file_size\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 120 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.protect_memory\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 54 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.save_comments\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 52 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.record_warnings\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 53 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.optimization_level\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 104 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0x7FFEBFFF\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.opt_debug_level\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 112 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.enable_file_override\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 55 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.enable_cli\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 56 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.error_log\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 80 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.restrict_api\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 136 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.lockfile_path\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateString
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 144 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"/tmp\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.file_cache\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateFileCache
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 152 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.file_cache_read_only\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 160 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.file_cache_only\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 161 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.file_cache_consistency_checks\0" as *const u8
                as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 162 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.huge_code_pages\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBool
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 163 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.preload\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStringUnempty
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 168 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.preload_user\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStringUnempty
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 176 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut accel_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateJit
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"disable\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_buffer_size\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"64M\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_debug\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateJitDebug
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_bisect_limit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 32 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_prof_threshold\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateReal
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0.005\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_root_traces\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 48 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1024\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_side_traces\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 56 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"128\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_exit_counters\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 64 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8192\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_hot_loop\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 72 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"61\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_hot_func\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 80 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"127\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_hot_return\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 88 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_hot_side_exit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 96 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_blacklist_root_trace\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 104 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"16\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_blacklist_side_trace\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateCounter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 112 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_loop_unrolls\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateUnrollL
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 120 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_recursive_calls\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateUnrollC
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 128 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_recursive_returns\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateUnrollR
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 136 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_polymorphic_calls\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLong
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 144 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"opcache.jit_max_trace_length\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMaxTraceLength
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 152 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut jit_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1024\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_1,
            mh_arg2: NULL_1,
            mh_arg3: NULL_1,
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: 0 as uint32_t,
            name_length: 0 as uint16_t,
            modifiable: 0 as uint8_t,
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
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_regexp_list {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_stack_frame {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_jit_trace_rec {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _sym_node {
    _private: [u8; 0],
}


// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust dropped this function with
// "name not declared: 'zend_ce_closure'" — the same importer quirk
// as the 7 hand-written closure functions in zend_closures.rs
// (rounds 5/6) and the 6 in ext_reflection.rs (round 14). Faithful
// translation of ZEND_FUNCTION(opcache_jit_blacklist) in
// ext/opcache/zend_accelerator_module.c.
// ---------------------------------------------------------------------------
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
    static mut zend_func_info_rid: ::core::ffi::c_int;
}

// Head of Zend/Optimizer/zend_func_info.h's _zend_func_info
// (num: int, flags: uint32_t, ...); only the flags word is read,
// at offset 4. Used to mirror the early-return guard of
// zend_jit_blacklist_function (ext/opcache/jit/zend_jit_trace.c:7787).
#[repr(C)]
struct ZendFuncInfoHead {
    num: ::core::ffi::c_int,
    flags: uint32_t,
}

#[no_mangle]
pub unsafe extern "C" fn zif_opcache_jit_blacklist(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut closure: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut closure,
        zend_ce_closure,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    // HAVE_JIT is defined in this build (the JIT TUs are in the DB).
    let mut func: *const zend_function =
        zend_get_closure_method_def((*closure).value.obj as *mut zend_object);
    if (*func).common.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        // zend_jit_blacklist_function (zend_jit_trace.c:7787) returns
        // early when the op_array has no JIT trace extension or the
        // function is not on a hot trace; no function compiled by the
        // harness ever gets one (JIT never runs), so the call below
        // is only reached if that ever changes. ZEND_FUNC_INFO(op_array)
        // = op_array->reserved[zend_func_info_rid]; the trace
        // extension starts with the zend_func_info whose flags word
        // is at offset 4 (ZEND_FUNC_JIT_ON_HOT_TRACE = 1<<16,
        // Zend/Optimizer/zend_func_info.h:41).
        let mut jit_ext: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
        if zend_func_info_rid >= 0 as ::core::ffi::c_int {
            jit_ext = (*func).op_array.reserved[zend_func_info_rid as usize];
        }
        if php_zend_type_core::ptr_is_present(jit_ext.is_null())
            && (*(jit_ext as *const ZendFuncInfoHead)).flags & (1 as uint32_t) << 16 != 0
        {
            zend_jit_blacklist_function(&raw const (*func).op_array as *mut zend_op_array);
        }
    }
}
