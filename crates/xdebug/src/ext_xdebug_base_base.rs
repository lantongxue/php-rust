#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    static mut zend_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >;
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >;
    static mut module_registry: HashTable;
    fn zend_read_property(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn _convert_to_string(op: *mut zval);
    fn convert_to_long(op: *mut zval);
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_ex: Option<
        unsafe extern "C" fn(*mut zend_execute_data) -> (),
    >;
    static mut zend_execute_internal: Option<
        unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
    >;
    static zend_pass_function: zend_internal_function;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    static mut core_globals: _php_core_globals;
    static mut zend_ce_error: *mut zend_class_entry;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    static mut zend_throw_exception_hook: Option<
        unsafe extern "C" fn(*mut zend_object) -> (),
    >;
    fn zend_is_unwind_exit(ex: *const zend_object) -> bool;
    fn zend_is_graceful_exit(ex: *const zend_object) -> bool;
    fn zend_get_parameter_attribute_str(
        attributes: *mut HashTable,
        str: *const ::core::ffi::c_char,
        len: size_t,
        offset: uint32_t,
    ) -> *mut zend_attribute;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_add_or_update(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_delete(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_extended_find(
        h: *mut xdebug_hash,
        str_key: *const ::core::ffi::c_char,
        str_key_len: ::core::ffi::c_uint,
        num_key: ::core::ffi::c_ulong,
        p: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    static mut xdebug_global_mode: ::core::ffi::c_int;
    fn xdebug_call_original_opcode_handler_if_set(
        opcode: ::core::ffi::c_int,
        execute_data: *mut zend_execute_data,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_string_dtor(
        dummy: *mut ::core::ffi::c_void,
        elem: *mut ::core::ffi::c_void,
    );
    fn xdebug_wrap_closure_location_around_function_name(
        opa: *mut zend_op_array,
        fname: *mut zend_string,
    ) -> *mut zend_string;
    fn xdebug_coverage_count_line_if_branch_check_active(
        op_array: *mut zend_op_array,
        file: *mut zend_string,
        lineno: ::core::ffi::c_int,
    );
    fn xdebug_coverage_compile_file(op_array: *mut zend_op_array);
    fn xdebug_coverage_execute_ex(
        fse: *mut function_stack_entry,
        op_array: *mut zend_op_array,
        tmp_filename: *mut *mut zend_string,
        tmp_function_name: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xdebug_coverage_execute_ex_end(
        fse: *mut function_stack_entry,
        op_array: *mut zend_op_array,
        tmp_filename: *mut zend_string,
        tmp_function_name: *mut ::core::ffi::c_char,
    );
    fn xdebug_debug_init_if_requested_at_startup();
    fn xdebug_debugger_set_program_name(filename: *mut zend_string);
    fn xdebug_debugger_register_eval(fse: *mut function_stack_entry);
    fn xdebug_debugger_restart_if_pid_changed();
    fn xdebug_debugger_throw_exception_hook(
        exception: *mut zend_object,
        file: *mut zval,
        line: *mut zval,
        code: *mut zval,
        code_str: *mut ::core::ffi::c_char,
        message: *mut zval,
    );
    fn xdebug_debugger_error_cb(
        error_filename: *mut zend_string,
        error_lineno: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
        error_type_str: *mut ::core::ffi::c_char,
        buffer: *mut ::core::ffi::c_char,
    );
    fn xdebug_debugger_handle_breakpoints(
        fse: *mut function_stack_entry,
        breakpoint_type: ::core::ffi::c_int,
        return_value: *mut zval,
    );
    fn xdebug_debugger_compile_file(op_array: *mut zend_op_array);
    fn xdebug_develop_throw_exception_hook(
        exception: *mut zend_object,
        file: *mut zval,
        line: *mut zval,
        code: *mut zval,
        code_str: *mut ::core::ffi::c_char,
        message: *mut zval,
    );
    fn xdebug_monitor_handler(fse: *mut function_stack_entry);
    fn xdebug_gcstats_init_if_requested(op_array: *mut zend_op_array);
    fn xdebug_profiler_pcntl_exec_handler();
    fn xdebug_profiler_exit_function_handler();
    fn xdebug_profiler_init_if_requested(op_array: *mut zend_op_array);
    fn xdebug_profiler_execute_ex(
        fse: *mut function_stack_entry,
        op_array: *mut zend_op_array,
    );
    fn xdebug_profiler_execute_ex_end(fse: *mut function_stack_entry);
    fn xdebug_profiler_execute_internal(fse: *mut function_stack_entry);
    fn xdebug_profiler_execute_internal_end(fse: *mut function_stack_entry);
    fn xdebug_tracing_init_if_requested(op_array: *mut zend_op_array);
    fn xdebug_tracing_execute_ex(fse: *mut function_stack_entry);
    fn xdebug_tracing_execute_ex_end(
        fse: *mut function_stack_entry,
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn xdebug_tracing_execute_internal(
        fse: *mut function_stack_entry,
    ) -> ::core::ffi::c_int;
    fn xdebug_tracing_execute_internal_end(
        fse: *mut function_stack_entry,
        return_value: *mut zval,
    );
    fn xdebug_get_nanotime() -> uint64_t;
    fn zend_observer_fcall_register(_: zend_observer_fcall_init);
    fn zend_observer_fiber_switch_register(handler: zend_observer_fiber_switch_handler);
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_filter_run(fse: *mut function_stack_entry);
    fn xdebug_control_socket_setup();
    fn xdebug_control_socket_teardown();
    fn xdebug_control_socket_dispatch();
    fn xdebug_develop_error_cb(
        orig_type: ::core::ffi::c_int,
        error_filename: *mut zend_string,
        error_lineno: uint32_t,
        message: *mut zend_string,
    );
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn xdebug_error_type(type_0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn xdebug_get_zval(
        zdata: *mut zend_execute_data,
        node_type: ::core::ffi::c_int,
        node: *const znode_op,
    ) -> *mut zval;
    fn xdebug_read_systemd_private_tmp_directory(
        private_tmp: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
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
pub type zend_object_get_properties_for_t = Option<
    unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array,
>;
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
    pub module_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub module_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_startup_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
    pub request_shutdown_func: Option<
        unsafe extern "C" fn(::core::ffi::c_int, ::core::ffi::c_int) -> zend_result,
    >,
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
pub type zif_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub displayer: Option<
        unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
    >,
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
    pub get_static_method: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_string,
        ) -> *mut zend_function,
    >,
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
    pub get_current_data: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> *mut zval,
    >,
    pub get_current_key: Option<
        unsafe extern "C" fn(*mut zend_object_iterator, *mut zval) -> (),
    >,
    pub move_forward: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub rewind: Option<unsafe extern "C" fn(*mut zend_object_iterator) -> ()>,
    pub invalidate_current: Option<
        unsafe extern "C" fn(*mut zend_object_iterator) -> (),
    >,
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
    pub create_object: Option<
        unsafe extern "C" fn(*mut zend_class_entry) -> *mut zend_object,
    >,
    pub interface_gets_implemented: Option<
        unsafe extern "C" fn(
            *mut zend_class_entry,
            *mut zend_class_entry,
        ) -> ::core::ffi::c_int,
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
pub type zend_object_compare_t = Option<
    unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int,
>;
pub type zend_object_do_operation_t = Option<
    unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result,
>;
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
pub type zend_object_get_debug_info_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable,
>;
pub type zend_object_count_elements_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result,
>;
pub type zend_object_cast_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result,
>;
pub type zend_object_get_class_name_t = Option<
    unsafe extern "C" fn(*const zend_object) -> *mut zend_string,
>;
pub type zend_object_get_constructor_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_function,
>;
pub type zend_object_get_method_t = Option<
    unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function,
>;
pub type zend_object_get_properties_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
>;
pub type zend_object_unset_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval) -> (),
>;
pub type zend_object_has_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
    ) -> ::core::ffi::c_int,
>;
pub type zend_object_unset_property_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut *mut ::core::ffi::c_void,
    ) -> (),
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
pub type zend_object_write_dimension_t = Option<
    unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> (),
>;
pub type zend_object_read_dimension_t = Option<
    unsafe extern "C" fn(
        *mut zend_object,
        *mut zval,
        ::core::ffi::c_int,
        *mut zval,
    ) -> *mut zval,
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
pub type zend_object_clone_obj_t = Option<
    unsafe extern "C" fn(*mut zend_object) -> *mut zend_object,
>;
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
pub type llist_dtor_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub type zend_stream_fsizer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_char,
        size_t,
    ) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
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
pub struct _zend_fcall_info {
    pub size: size_t,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut zend_object,
    pub param_count: uint32_t,
    pub named_params: *mut HashTable,
}
pub type zend_fcall_info = _zend_fcall_info;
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
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber {
    pub std: zend_object,
    pub flags: uint8_t,
    pub context: zend_fiber_context,
    pub caller: *mut zend_fiber_context,
    pub previous: *mut zend_fiber_context,
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
    pub execute_data: *mut zend_execute_data,
    pub stack_bottom: *mut zend_execute_data,
    pub vm_stack: zend_vm_stack,
    pub result: zval,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_fiber_context = _zend_fiber_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_context {
    pub handle: *mut ::core::ffi::c_void,
    pub kind: *mut ::core::ffi::c_void,
    pub function: zend_fiber_coroutine,
    pub cleanup: zend_fiber_clean,
    pub stack: *mut zend_fiber_stack,
    pub status: zend_fiber_status,
    pub top_observed_frame: *mut zend_execute_data,
    pub reserved: [*mut ::core::ffi::c_void; 6],
}
pub type zend_fiber_status = ::core::ffi::c_uint;
pub const ZEND_FIBER_STATUS_DEAD: zend_fiber_status = 3;
pub const ZEND_FIBER_STATUS_SUSPENDED: zend_fiber_status = 2;
pub const ZEND_FIBER_STATUS_RUNNING: zend_fiber_status = 1;
pub const ZEND_FIBER_STATUS_INIT: zend_fiber_status = 0;
pub type zend_fiber_stack = _zend_fiber_stack;
pub type zend_fiber_clean = Option<unsafe extern "C" fn(*mut zend_fiber_context) -> ()>;
pub type zend_fiber_coroutine = Option<
    unsafe extern "C" fn(*mut zend_fiber_transfer) -> (),
>;
pub type zend_fiber_transfer = _zend_fiber_transfer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_fiber_transfer {
    pub context: *mut zend_fiber_context,
    pub value: zval,
    pub flags: uint8_t,
}
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: uint32_t,
    pub lineno: uint32_t,
    pub offset: uint32_t,
    pub argc: uint32_t,
    pub args: [zend_attribute_arg; 1],
}
pub type zend_attribute = _zend_attribute;
pub type xdebug_llist_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub prev: *mut _xdebug_llist_element,
    pub next: *mut _xdebug_llist_element,
}
pub type xdebug_llist_element = _xdebug_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_llist {
    pub head: *mut xdebug_llist_element,
    pub tail: *mut xdebug_llist_element,
    pub dtor: xdebug_llist_dtor,
    pub size: size_t,
}
pub type xdebug_llist = _xdebug_llist;
pub type xdebug_hash_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type xdebug_hash_apply_sorter_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash {
    pub table: *mut *mut xdebug_llist,
    pub dtor: xdebug_hash_dtor_t,
    pub sorter: xdebug_hash_apply_sorter_t,
    pub slots: ::core::ffi::c_int,
    pub size: size_t,
}
pub type xdebug_hash = _xdebug_hash;
pub type xdebug_vector_dtor = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_vector {
    pub capacity: size_t,
    pub count: size_t,
    pub element_size: size_t,
    pub data: *mut ::core::ffi::c_void,
    pub dtor: xdebug_vector_dtor,
}
pub type xdebug_vector = _xdebug_vector;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_nanotime_context {
    pub start_abs: uint64_t,
    pub last_abs: uint64_t,
    pub start_rel: uint64_t,
    pub last_rel: uint64_t,
    pub use_rel_time: ::core::ffi::c_int,
}
pub type xdebug_nanotime_context = _xdebug_nanotime_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_globals_t {
    pub stack: *mut xdebug_vector,
    pub fiber_stacks: *mut xdebug_hash,
    pub nanotime_context: xdebug_nanotime_context,
    pub start_nanotime: uint64_t,
    pub working_tsc_clock: ::core::ffi::c_uint,
    pub prev_memory: ::core::ffi::c_uint,
    pub output_is_tty: ::core::ffi::c_int,
    pub in_debug_info: zend_bool,
    pub error_reporting_override: zend_long,
    pub error_reporting_overridden: zend_bool,
    pub function_count: ::core::ffi::c_uint,
    pub last_eval_statement: *mut zend_string,
    pub last_exception_trace: *mut ::core::ffi::c_char,
    pub in_execution: zend_bool,
    pub in_var_serialisation: zend_bool,
    pub private_tmp: *mut ::core::ffi::c_char,
    pub control_socket_path: *mut ::core::ffi::c_char,
    pub control_socket_last_trigger: zend_long,
    pub control_socket_fd: ::core::ffi::c_int,
    pub filter_type_code_coverage: zend_long,
    pub filter_type_stack: zend_long,
    pub filter_type_tracing: zend_long,
    pub filters_code_coverage: *mut xdebug_llist,
    pub filters_stack: *mut xdebug_llist,
    pub filters_tracing: *mut xdebug_llist,
    pub php_version_compile_time: *const ::core::ffi::c_char,
    pub php_version_run_time: *const ::core::ffi::c_char,
}
pub type xdebug_base_globals_t = _xdebug_base_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_base_settings_t {
    pub control_socket_granularity: ::core::ffi::c_int,
    pub control_socket_threshold_ms: zend_long,
    pub max_nesting_level: zend_long,
}
pub type xdebug_base_settings_t = _xdebug_base_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path {
    pub elements_count: ::core::ffi::c_uint,
    pub elements_size: ::core::ffi::c_uint,
    pub elements: *mut ::core::ffi::c_uint,
    pub hit: ::core::ffi::c_uchar,
}
pub type xdebug_path = _xdebug_path;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_path_info {
    pub paths_count: ::core::ffi::c_uint,
    pub paths_size: ::core::ffi::c_uint,
    pub paths: *mut *mut xdebug_path,
    pub path_hash: *mut xdebug_hash,
}
pub type xdebug_path_info = _xdebug_path_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_path_maps {
    pub remote_to_local_map: *mut xdebug_hash,
    pub local_to_remote_map: *mut xdebug_hash,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_name {
    pub name: *mut zend_string,
    pub data: zval,
    pub is_variadic: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_func {
    pub object_class: *mut zend_string,
    pub scope_class: *mut zend_string,
    pub function: *mut zend_string,
    pub include_filename: *mut zend_string,
    pub type_0: ::core::ffi::c_int,
    pub internal: ::core::ffi::c_int,
}
pub type xdebug_func = _xdebug_func;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_profile {
    pub nanotime: uint64_t,
    pub nanotime_mark: uint64_t,
    pub memory: ::core::ffi::c_long,
    pub mem_mark: ::core::ffi::c_long,
    pub call_list: *mut xdebug_llist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _function_stack_entry {
    pub function: xdebug_func,
    pub function_nr: ::core::ffi::c_uint,
    pub user_defined_level: [u8; 2],
    pub varc: ::core::ffi::c_ushort,
    pub var: *mut xdebug_var_name,
    pub return_value: *mut zval,
    pub declared_vars: *mut xdebug_llist,
    pub symbol_table: *mut HashTable,
    pub execute_data: *mut zend_execute_data,
    pub is_variadic: ::core::ffi::c_uchar,
    pub is_trampoline: ::core::ffi::c_uchar,
    pub arg_done: ::core::ffi::c_uchar,
    pub has_line_breakpoints: bool,
    pub filtered_code_coverage: ::core::ffi::c_uchar,
    pub filtered_stack: ::core::ffi::c_uchar,
    pub filtered_tracing: ::core::ffi::c_uchar,
    pub code_coverage_init: bool,
    pub code_coverage_function_name: *mut ::core::ffi::c_char,
    pub code_coverage_filename: *mut zend_string,
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub memory: ::core::ffi::c_long,
    pub prev_memory: ::core::ffi::c_long,
    pub nanotime: uint64_t,
    pub function_call_traced: bool,
    pub profile: xdebug_profile,
    pub profiler: C2RustUnnamed_16,
    pub op_array: *mut zend_op_array,
    pub soap_error_cb: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub lineno: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub function: *mut zend_string,
}
pub type function_stack_entry = _function_stack_entry;

// Hand-written replacement for the c2rust BitfieldStruct derive
// removed by cleanup: C `unsigned short user_defined:1; level:15;`
// (lib/lib.h) in the [u8; 2] user_defined_level storage, little-
// endian as on the x86_64 target. Setters mask to field width and
// preserve the sibling field, as the generated methods did.
impl _function_stack_entry {
    pub fn user_defined(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) & 1) as ::core::ffi::c_ushort
    }
    pub fn set_user_defined(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & !1u16) | (val as u16 & 1)).to_le_bytes();
    }
    pub fn level(&self) -> ::core::ffi::c_ushort {
        (u16::from_le_bytes(self.user_defined_level) >> 1) as ::core::ffi::c_ushort
    }
    pub fn set_level(&mut self, val: ::core::ffi::c_ushort) {
        let cur = u16::from_le_bytes(self.user_defined_level);
        self.user_defined_level =
            ((cur & 1u16) | ((val as u16 & 0x7fff) << 1)).to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_multi_opcode_handler_t {
    pub handler: user_opcode_handler_t,
    pub next: *mut xdebug_multi_opcode_handler_t,
}
pub type xdebug_multi_opcode_handler_t = _xdebug_multi_opcode_handler_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_globals_t {
    pub start_with_request: ::core::ffi::c_int,
    pub start_upon_error: ::core::ffi::c_int,
    pub mode_from_environment: ::core::ffi::c_int,
    pub active_execute_data: *mut zend_execute_data,
    pub active_stack_entry: *mut function_stack_entry,
    pub active_symbol_table: *mut HashTable,
    pub active_object: *mut zval,
    pub headers: *mut xdebug_llist,
    pub dumped: zend_bool,
    pub do_collect_errors: zend_bool,
    pub log_file: *mut FILE,
    pub log_opened_message_sent: zend_bool,
    pub log_open_timestring: *mut ::core::ffi::c_char,
    pub diagnosis_buffer: *mut xdebug_str,
    pub path_mapping_information: *mut xdebug_path_maps,
    pub trait_location_map: *mut xdebug_hash,
    pub original_opcode_handlers: [user_opcode_handler_t; 256],
    pub opcode_multi_handlers: [*mut xdebug_multi_opcode_handler_t; 256],
    pub opcode_handlers_set: *mut xdebug_set,
}
pub type xdebug_library_globals_t = _xdebug_library_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_library_settings_t {
    pub requested_mode: *mut ::core::ffi::c_char,
    pub output_dir: *mut ::core::ffi::c_char,
    pub trigger_value: *mut ::core::ffi::c_char,
    pub file_link_format: *mut ::core::ffi::c_char,
    pub filename_format: *mut ::core::ffi::c_char,
    pub path_mapping: zend_bool,
    pub use_compression: zend_bool,
    pub display_max_children: zend_long,
    pub display_max_data: zend_long,
    pub display_max_depth: zend_long,
    pub log: *mut ::core::ffi::c_char,
    pub log_level: zend_long,
}
pub type xdebug_library_settings_t = _xdebug_library_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_coverage_file {
    pub name: *mut zend_string,
    pub lines: *mut xdebug_hash,
    pub functions: *mut xdebug_hash,
    pub has_branch_info: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_globals_t {
    pub code_coverage_active: zend_bool,
    pub code_coverage_info: *mut xdebug_hash,
    pub code_coverage_unused: zend_bool,
    pub code_coverage_dead_code_analysis: zend_bool,
    pub code_coverage_branch_check: zend_bool,
    pub dead_code_analysis_tracker_offset: ::core::ffi::c_int,
    pub dead_code_last_start_id: ::core::ffi::c_long,
    pub code_coverage_filter_offset: ::core::ffi::c_long,
    pub prefill_function_count: size_t,
    pub prefill_class_count: size_t,
    pub previous_filename: *mut zend_string,
    pub previous_file: *mut xdebug_coverage_file,
    pub previous_mark_filename: *mut zend_string,
    pub previous_mark_file: *mut xdebug_coverage_file,
    pub paths_stack: *mut xdebug_path_info,
    pub fiber_path_info_stacks: *mut xdebug_hash,
    pub visited_branches: *mut xdebug_hash,
    pub branches: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub size: ::core::ffi::c_uint,
    pub last_branch_nr: *mut ::core::ffi::c_int,
}
pub type xdebug_coverage_globals_t = _xdebug_coverage_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_coverage_settings_t {
    pub dummy: ::core::ffi::c_int,
}
pub type xdebug_coverage_settings_t = _xdebug_coverage_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fd_buf {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: ::core::ffi::c_int,
}
pub type fd_buf = _fd_buf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_info {
    pub id: ::core::ffi::c_int,
    pub brk_type: ::core::ffi::c_int,
    pub resolved: ::core::ffi::c_int,
    pub classname: *mut ::core::ffi::c_char,
    pub functionname: *mut ::core::ffi::c_char,
    pub exceptionname: *mut ::core::ffi::c_char,
    pub function_break_type: ::core::ffi::c_int,
    pub filename: *mut zend_string,
    pub original_lineno: ::core::ffi::c_int,
    pub resolved_lineno: ::core::ffi::c_int,
    pub condition: *mut ::core::ffi::c_char,
    pub disabled: ::core::ffi::c_int,
    pub temporary: ::core::ffi::c_int,
    pub hit_count: ::core::ffi::c_int,
    pub hit_value: ::core::ffi::c_int,
    pub hit_condition: ::core::ffi::c_int,
}
pub type xdebug_brk_info = _xdebug_brk_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_con {
    pub socket: ::core::ffi::c_int,
    pub host_type: ::core::ffi::c_int,
    pub options: *mut ::core::ffi::c_void,
    pub handler: *mut xdebug_remote_handler,
    pub buffer: *mut fd_buf,
    pub program_name: *mut zend_string,
    pub breakpoint_list: *mut xdebug_hash,
    pub function_breakpoints: *mut xdebug_hash,
    pub eval_id_lookup: *mut xdebug_hash,
    pub eval_id_sequence: ::core::ffi::c_int,
    pub line_breakpoints: *mut xdebug_llist,
    pub exception_breakpoints: *mut xdebug_hash,
    pub list: xdebug_debug_list,
    pub do_break: ::core::ffi::c_int,
    pub pending_breakpoint: *mut xdebug_brk_info,
    pub next_stack: *mut xdebug_vector,
    pub do_step: ::core::ffi::c_int,
    pub do_next: ::core::ffi::c_int,
    pub next_level: ::core::ffi::c_int,
    pub do_finish: ::core::ffi::c_int,
    pub do_connect_to_client: ::core::ffi::c_int,
    pub finish_level: ::core::ffi::c_int,
    pub finish_func_nr: ::core::ffi::c_int,
    pub send_notifications: ::core::ffi::c_int,
    pub inhibit_notifications: ::core::ffi::c_int,
    pub resolved_breakpoints: ::core::ffi::c_int,
    pub breakpoint_details: ::core::ffi::c_int,
    pub breakpoint_include_return_value: ::core::ffi::c_int,
    pub virtual_exception_value: ::core::ffi::c_int,
    pub connected_hostname: *mut ::core::ffi::c_char,
    pub connected_port: ::core::ffi::c_int,
    pub detached_message: *mut ::core::ffi::c_char,
}
pub type xdebug_debug_list = _xdebug_debug_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debug_list {
    pub last_filename: *mut zend_string,
    pub last_line: ::core::ffi::c_int,
}
pub type xdebug_remote_handler = _xdebug_remote_handler;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_remote_handler {
    pub remote_init: Option<
        unsafe extern "C" fn(*mut xdebug_con, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub remote_deinit: Option<
        unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
    >,
    pub remote_error: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
            *mut xdebug_vector,
        ) -> ::core::ffi::c_int,
    >,
    pub break_on_line: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_brk_info,
            *mut zend_string,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_breakpoint: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_vector,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut xdebug_brk_info,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub resolve_breakpoints: Option<
        unsafe extern "C" fn(*mut xdebug_con, *mut zend_string) -> ::core::ffi::c_int,
    >,
    pub remote_stream_output: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            ::core::ffi::c_uint,
        ) -> ::core::ffi::c_int,
    >,
    pub remote_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut xdebug_str,
            ::core::ffi::c_long,
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
        ) -> ::core::ffi::c_int,
    >,
    pub user_notification: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut zend_string,
            ::core::ffi::c_long,
            *mut zval,
        ) -> ::core::ffi::c_int,
    >,
    pub register_eval_id: Option<
        unsafe extern "C" fn(
            *mut xdebug_con,
            *mut function_stack_entry,
        ) -> ::core::ffi::c_int,
    >,
}
pub type xdebug_con = _xdebug_con;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_globals_t {
    pub status: ::core::ffi::c_int,
    pub reason: ::core::ffi::c_int,
    pub lastcmd: *const ::core::ffi::c_char,
    pub lasttransid: *mut ::core::ffi::c_char,
    pub current_return_value: *mut zval,
    pub remote_connection_enabled: zend_bool,
    pub remote_connection_pid: zend_ulong,
    pub breakpoints_allowed: zend_bool,
    pub suppress_return_value_step: zend_bool,
    pub detached: zend_bool,
    pub context: xdebug_con,
    pub breakpoint_count: ::core::ffi::c_uint,
    pub no_exec: ::core::ffi::c_uint,
    pub ide_key: *mut ::core::ffi::c_char,
    pub function_count: size_t,
    pub class_count: size_t,
    pub breakable_lines_map: *mut xdebug_hash,
    pub stdout_mode: ::core::ffi::c_int,
}
pub type xdebug_debugger_globals_t = _xdebug_debugger_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_debugger_settings_t {
    pub cloud_id: *mut ::core::ffi::c_char,
    pub cloud_shared_key: *mut ::core::ffi::c_char,
    pub client_port: zend_long,
    pub client_host: *mut ::core::ffi::c_char,
    pub discover_client_host: zend_bool,
    pub client_discovery_header: *mut ::core::ffi::c_char,
    pub connect_timeout_ms: zend_long,
    pub ide_key_setting: *mut ::core::ffi::c_char,
}
pub type xdebug_debugger_settings_t = _xdebug_debugger_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_globals_t {
    pub do_monitor_functions: zend_bool,
    pub functions_to_monitor: *mut xdebug_hash,
    pub monitored_functions_found: *mut xdebug_llist,
    pub server: xdebug_llist,
    pub get: xdebug_llist,
    pub post: xdebug_llist,
    pub cookie: xdebug_llist,
    pub files: xdebug_llist,
    pub env: xdebug_llist,
    pub request: xdebug_llist,
    pub session: xdebug_llist,
    pub collected_errors: *mut xdebug_llist,
    pub in_at: zend_bool,
    pub last_exception_trace: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub next_slot: ::core::ffi::c_int,
    pub obj_ptr: [*mut zend_object; 8],
    pub stack_trace: [zval; 8],
}
pub type xdebug_develop_globals_t = _xdebug_develop_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_develop_settings_t {
    pub max_stack_frames: zend_long,
    pub show_ex_trace: zend_bool,
    pub show_error_trace: zend_bool,
    pub show_local_vars: zend_bool,
    pub force_display_errors: zend_bool,
    pub force_error_reporting: zend_long,
    pub halt_level: zend_long,
    pub cli_color: zend_long,
    pub dump_globals: zend_bool,
    pub dump_once: zend_bool,
    pub dump_undefined: zend_bool,
    pub do_scream: zend_bool,
}
pub type xdebug_develop_settings_t = _xdebug_develop_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_settings_t {
    pub output_name: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_settings_t = _xdebug_gc_stats_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_gc_stats_globals_t {
    pub active: zend_bool,
    pub file: *mut FILE,
    pub filename: *mut ::core::ffi::c_char,
}
pub type xdebug_gc_stats_globals_t = _xdebug_gc_stats_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gzFile_s {
    pub have: ::core::ffi::c_uint,
    pub next: *mut ::core::ffi::c_uchar,
    pub pos: off64_t,
}
pub type gzFile = *mut gzFile_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_file {
    pub type_0: ::core::ffi::c_int,
    pub fp: C2RustUnnamed_19,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub normal: *mut FILE,
    pub gz: gzFile,
}
pub type xdebug_file = _xdebug_file;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_globals_t {
    pub active: zend_bool,
    pub profiler_start_nanotime: uint64_t,
    pub profile_file: xdebug_file,
    pub profile_filename_refs: *mut xdebug_hash,
    pub profile_last_filename_ref: ::core::ffi::c_int,
    pub php_internal_seen_before: ::core::ffi::c_int,
    pub profile_functionname_refs: *mut xdebug_hash,
    pub profile_last_functionname_ref: ::core::ffi::c_int,
}
pub type xdebug_profiler_globals_t = _xdebug_profiler_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_profiler_settings_t {
    pub profiler_output_name: *mut ::core::ffi::c_char,
    pub profiler_append: zend_bool,
}
pub type xdebug_profiler_settings_t = _xdebug_profiler_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_21,
    pub ptr: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_trace_handler_t {
    pub init: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_char,
            *mut zend_string,
            ::core::ffi::c_long,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub deinit: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_header: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub write_footer: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_filename: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char,
    >,
    pub function_entry: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub function_exit: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut function_stack_entry) -> (),
    >,
    pub return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zval,
        ) -> (),
    >,
    pub generator_return_value: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut zend_generator,
        ) -> (),
    >,
    pub assignment: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut function_stack_entry,
            *mut ::core::ffi::c_char,
            *mut zval,
            *mut ::core::ffi::c_char,
            *const ::core::ffi::c_char,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_globals_t {
    pub trace_handler: *mut xdebug_trace_handler_t,
    pub trace_context: *mut ::core::ffi::c_void,
}
pub type xdebug_tracing_globals_t = _xdebug_tracing_globals_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_tracing_settings_t {
    pub trace_output_name: *mut ::core::ffi::c_char,
    pub trace_options: zend_long,
    pub trace_format: zend_long,
    pub collect_assignments: zend_bool,
    pub collect_params: zend_bool,
    pub collect_return: zend_bool,
}
pub type xdebug_tracing_settings_t = _xdebug_tracing_settings_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_xdebug_globals {
    pub globals: C2RustUnnamed_23,
    pub settings: C2RustUnnamed_22,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub base: xdebug_base_settings_t,
    pub coverage: xdebug_coverage_settings_t,
    pub debugger: xdebug_debugger_settings_t,
    pub develop: xdebug_develop_settings_t,
    pub gc_stats: xdebug_gc_stats_settings_t,
    pub library: xdebug_library_settings_t,
    pub profiler: xdebug_profiler_settings_t,
    pub tracing: xdebug_tracing_settings_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub base: xdebug_base_globals_t,
    pub coverage: xdebug_coverage_globals_t,
    pub debugger: xdebug_debugger_globals_t,
    pub develop: xdebug_develop_globals_t,
    pub gc_stats: xdebug_gc_stats_globals_t,
    pub library: xdebug_library_globals_t,
    pub profiler: xdebug_profiler_globals_t,
    pub tracing: xdebug_tracing_globals_t,
}
pub type zend_xdebug_globals = _zend_xdebug_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_fiber_entry {
    pub stack: *mut xdebug_vector,
}
pub type zend_observer_fcall_begin_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type zend_observer_fcall_end_handler = Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_observer_fcall_handlers {
    pub begin: zend_observer_fcall_begin_handler,
    pub end: zend_observer_fcall_end_handler,
}
pub type zend_observer_fcall_handlers = _zend_observer_fcall_handlers;
pub type zend_observer_fcall_init = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> zend_observer_fcall_handlers,
>;
pub type zend_observer_fiber_switch_handler = Option<
    unsafe extern "C" fn(*mut zend_fiber_context, *mut zend_fiber_context) -> (),
>;
pub const _ZEND_TYPE_EXTRA_FLAGS_SHIFT: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_CLOSURE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_GENERATOR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_SYMBOL_TABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: ::core::ffi::c_int = (1
    as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_EVAL_CODE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_EVAL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INCLUDE: uint32_t = 2 as uint32_t;
pub const ZEND_INCLUDE_ONCE: uint32_t = 4 as uint32_t;
pub const ZEND_REQUIRE: uint32_t = 8 as uint32_t;
pub const ZEND_REQUIRE_ONCE: uint32_t = 16 as uint32_t;
pub const _ZEND_IS_VARIADIC_BIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << _ZEND_TYPE_EXTRA_FLAGS_SHIFT + 2 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const EG_FLAGS_IN_SHUTDOWN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zval_copy_ctor(mut zvalue: *mut zval) {
    if zval_get_type(zvalue) as ::core::ffi::c_int == IS_ARRAY {
        let mut __arr: *mut zend_array = zend_array_dup((*zvalue).value.arr)
            as *mut zend_array;
        let mut __z: *mut zval = zvalue;
        (*__z).value.arr = __arr;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else if php_zend_type_core::value_is_nonzero((*zvalue).u1.v.type_flags as ::core::ffi::c_int)
    {
        zval_addref_p(zvalue);
    }
}
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
unsafe extern "C" fn __xdebug_grow_vector_if_needed(mut v: *mut xdebug_vector) {
    if (*v).count.wrapping_add(1 as size_t) > (*v).capacity {
        if php_zend_type_core::value_is_zero((*v).capacity) {
            (*v).capacity = 32 as size_t;
        } else {
            (*v).capacity = (*v)
                .capacity
                .wrapping_mul(3 as size_t)
                .wrapping_div(2 as size_t);
        }
        (*v).data = realloc((*v).data, (*v).capacity.wrapping_mul((*v).element_size));
    }
}
#[inline]
unsafe extern "C" fn xdebug_vector_push(
    mut v: *mut xdebug_vector,
) -> *mut ::core::ffi::c_void {
    let mut tmp_top: *mut ::core::ffi::c_void = NULL_0;
    __xdebug_grow_vector_if_needed(v);
    (*v).count = (*v).count.wrapping_add(1);
    tmp_top = ((*v).data as *mut ::core::ffi::c_char)
        .offset(
            (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size) as isize,
        ) as *mut ::core::ffi::c_void;
    memset(tmp_top, '\0' as i32, (*v).element_size);
    return tmp_top;
}
#[inline]
unsafe extern "C" fn xdebug_vector_pop(mut v: *mut xdebug_vector) {
    (*v)
        .dtor
        .expect(
            "non-null function pointer",
        )(
        ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            ) as *mut ::core::ffi::c_void,
    );
    (*v).count = (*v).count.wrapping_sub(1);
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL_0;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_is_valid(
    mut v: *mut xdebug_vector,
    mut element: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if (element as *mut ::core::ffi::c_char) < (*v).data as *mut ::core::ffi::c_char {
        return 0 as ::core::ffi::c_int;
    }
    if element as *mut ::core::ffi::c_char
        > ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            )
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn xdebug_vector_alloc(
    mut element_size: size_t,
    mut dtor: xdebug_vector_dtor,
) -> *mut xdebug_vector {
    let mut tmp: *mut xdebug_vector = ::core::ptr::null_mut::<xdebug_vector>();
    tmp = malloc(::core::mem::size_of::<xdebug_vector>() as size_t)
        as *mut xdebug_vector;
    (*tmp).capacity = 0 as size_t;
    (*tmp).count = 0 as size_t;
    (*tmp).data = NULL_0;
    (*tmp).dtor = dtor;
    (*tmp).element_size = element_size;
    return tmp;
}
#[inline]
unsafe extern "C" fn xdebug_vector_destroy(mut v: *mut xdebug_vector) {
    while php_zend_type_core::value_is_nonzero((*v).count) {
        xdebug_vector_pop(v);
    }
    free((*v).data);
    free(v as *mut ::core::ffi::c_void);
}
pub const XFUNC_UNKNOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XFUNC_NORMAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XFUNC_STATIC_MEMBER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XFUNC_MEMBER: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const XFUNC_INCLUDES: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XFUNC_EVAL: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const XFUNC_INCLUDE: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const XFUNC_INCLUDE_ONCE: ::core::ffi::c_int = 0x12 as ::core::ffi::c_int;
pub const XFUNC_REQUIRE: ::core::ffi::c_int = 0x13 as ::core::ffi::c_int;
pub const XFUNC_REQUIRE_ONCE: ::core::ffi::c_int = 0x14 as ::core::ffi::c_int;
pub const XFUNC_MAIN: ::core::ffi::c_int = 0x15 as ::core::ffi::c_int;
pub const XFUNC_FIBER: ::core::ffi::c_int = 0x16 as ::core::ffi::c_int;
pub const XFUNC_ZEND_PASS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const XDEBUG_BUILT_IN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_USER_DEFINED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_OFF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_DEFAULT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_CONTROL_SOCKET_TIME: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_CALL: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_RETURN: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_EXTERNAL: ::core::ffi::c_int = 0x40
    as ::core::ffi::c_int;
pub const OUTPUT_NOT_CHECKED: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut orig_error_reporting_func: zif_handler = None;
#[no_mangle]
pub static mut orig_set_time_limit_func: zif_handler = None;
#[no_mangle]
pub static mut orig_pcntl_exec_func: zif_handler = None;
#[no_mangle]
pub static mut orig_pcntl_fork_func: zif_handler = None;
#[no_mangle]
pub static mut orig_exit_func: zif_handler = None;
#[no_mangle]
pub static mut xdebug_old_error_cb: Option<
    unsafe extern "C" fn(
        ::core::ffi::c_int,
        *mut zend_string,
        uint32_t,
        *mut zend_string,
    ) -> (),
> = None;
#[no_mangle]
pub static mut xdebug_new_error_cb: Option<
    unsafe extern "C" fn(
        ::core::ffi::c_int,
        *mut zend_string,
        uint32_t,
        *mut zend_string,
    ) -> (),
> = None;
#[no_mangle]
pub static mut old_compile_file: Option<
    unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
> = None;
static mut xdebug_old_execute_ex: Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
> = None;
static mut xdebug_old_execute_internal: Option<
    unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
> = None;
pub unsafe extern "C" fn xdebug_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    op_array = old_compile_file.expect("non-null function pointer")(file_handle, type_0);
    if php_zend_type_core::ptr_is_absent(op_array.is_null()) {
        return ::core::ptr::null_mut::<zend_op_array>();
    }
    xdebug_coverage_compile_file(op_array);
    xdebug_debugger_compile_file(op_array);
    return op_array;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_func_dtor_by_ref(mut elem: *mut xdebug_func) {
    if php_zend_type_core::ptr_is_present((*elem).function.is_null()) {
        zend_string_release((*elem).function as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*elem).object_class.is_null()) {
        zend_string_release((*elem).object_class as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*elem).scope_class.is_null()) {
        zend_string_release((*elem).scope_class as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*elem).include_filename.is_null()) {
        zend_string_release((*elem).include_filename as *mut zend_string);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_func_dtor(mut elem: *mut xdebug_func) {
    xdebug_func_dtor_by_ref(elem);
    free(elem as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn function_stack_entry_dtor(mut elem: *mut ::core::ffi::c_void) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut e: *mut function_stack_entry = elem as *mut function_stack_entry;
    xdebug_func_dtor_by_ref(&raw mut (*e).function);
    if php_zend_type_core::ptr_is_present((*e).filename.is_null()) {
        zend_string_release((*e).filename as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*e).var.is_null()) {
        i = 0 as ::core::ffi::c_uint;
        while i < (*e).varc as ::core::ffi::c_uint {
            if !(*(*e).var.offset(i as isize)).name.is_null() {
                zend_string_release(
                    (*(*e).var.offset(i as isize)).name as *mut zend_string,
                );
            }
            zval_ptr_dtor(&raw mut (*(*e).var.offset(i as isize)).data);
            i = i.wrapping_add(1);
        }
        free((*e).var as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present((*e).declared_vars.is_null()) {
        xdebug_llist_destroy((*e).declared_vars, NULL_1);
        (*e).declared_vars = ::core::ptr::null_mut::<xdebug_llist>();
    }
    if php_zend_type_core::ptr_is_present((*e).profile.call_list.is_null()) {
        xdebug_llist_destroy((*e).profile.call_list, NULL_1);
        (*e).profile.call_list = ::core::ptr::null_mut::<xdebug_llist>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_include_or_eval_handler(
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut opline: *const zend_op = (*execute_data).opline;
    let mut inc_filename: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp_inc_filename: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*opline).extended_value != ZEND_EVAL as uint32_t {
        return xdebug_call_original_opcode_handler_if_set(
            (*opline).opcode as ::core::ffi::c_int,
            execute_data,
        );
    }
    inc_filename = xdebug_get_zval(
        execute_data,
        (*opline).op1_type as ::core::ffi::c_int,
        &raw const (*opline).op1,
    );
    if php_zend_type_core::ptr_is_absent(inc_filename.is_null()) {
        return xdebug_call_original_opcode_handler_if_set(
            (*opline).opcode as ::core::ffi::c_int,
            execute_data,
        );
    }
    if zval_get_type(inc_filename) as ::core::ffi::c_int != IS_STRING {
        tmp_inc_filename = *inc_filename;
        zval_copy_ctor(&raw mut tmp_inc_filename);
        if zval_get_type(&raw mut tmp_inc_filename) as ::core::ffi::c_int != IS_STRING {
            _convert_to_string(&raw mut tmp_inc_filename);
        }
        inc_filename = &raw mut tmp_inc_filename;
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.last_eval_statement.is_null()) {
        zend_string_release(
            xdebug_globals.globals.base.last_eval_statement as *mut zend_string,
        );
    }
    xdebug_globals.globals.base.last_eval_statement = zend_string_init(
        &raw mut (*(*inc_filename).value.str_0).val as *mut ::core::ffi::c_char,
        (*(*inc_filename).value.str_0).len,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    if inc_filename == &raw mut tmp_inc_filename {
        zval_ptr_dtor_nogc(&raw mut tmp_inc_filename);
    }
    return xdebug_call_original_opcode_handler_if_set(
        (*opline).opcode as ::core::ffi::c_int,
        execute_data,
    );
}
unsafe extern "C" fn find_line_number_for_current_execute_point(
    mut edata: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    let mut ptr: *mut zend_execute_data = edata;
    while php_zend_type_core::ptr_is_present(ptr.is_null())
        && (php_zend_type_core::ptr_is_absent((*ptr).func.is_null())
            || !((*(*ptr).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION))
    {
        ptr = (*ptr).prev_execute_data;
    }
    if php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::ptr_is_present((*ptr).opline.is_null()) {
        return (*(*ptr).opline).lineno as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_build_fname(
    mut tmp: *mut xdebug_func,
    mut edata: *mut zend_execute_data,
) {
    memset(
        tmp as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xdebug_func>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(edata.is_null()) && php_zend_type_core::ptr_is_present((*edata).func.is_null())
        && (*edata).func == &raw const zend_pass_function as *mut zend_function
    {
        (*tmp).type_0 = XFUNC_ZEND_PASS;
        (*tmp).function = zend_string_init(
            b"{zend_pass}\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"{zend_pass}\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    } else if php_zend_type_core::ptr_is_present(edata.is_null()) && php_zend_type_core::ptr_is_present((*edata).func.is_null()) {
        (*tmp).type_0 = XFUNC_NORMAL;
        if zval_get_type(&raw mut (*edata).This) as ::core::ffi::c_int == IS_OBJECT {
            (*tmp).type_0 = XFUNC_MEMBER;
            if !(*(*edata).func).common.scope.is_null()
                && !strstr(
                        &raw mut (*(*(*(*edata).func).common.scope).name).val
                            as *mut ::core::ffi::c_char,
                        b"@anonymous\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
            {
                let mut tmp_object_class: *mut ::core::ffi::c_char = xdebug_sprintf(
                    b"{anonymous-class:%s:%d-%d}\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*(*(*edata).func).common.scope).info.user.filename).val
                        as *mut ::core::ffi::c_char,
                    (*(*(*edata).func).common.scope).info.user.line_start,
                    (*(*(*edata).func).common.scope).info.user.line_end,
                );
                (*tmp).object_class = zend_string_init(
                    tmp_object_class,
                    strlen(tmp_object_class),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                free(tmp_object_class as *mut ::core::ffi::c_void);
            } else {
                if !(*(*edata).func).common.scope.is_null() {
                    (*tmp).scope_class = zend_string_copy(
                        (*(*(*edata).func).common.scope).name as *mut zend_string,
                    ) as *mut zend_string;
                }
                (*tmp).object_class = zend_string_copy(
                    (*(*(*edata).This.value.obj).ce).name as *mut zend_string,
                ) as *mut zend_string;
            }
        } else if !(*(*edata).func).common.scope.is_null() {
            (*tmp).type_0 = XFUNC_STATIC_MEMBER;
            (*tmp).object_class = zend_string_copy(
                (*(*(*edata).func).common.scope).name as *mut zend_string,
            ) as *mut zend_string;
        }
        if !(*(*edata).func).common.function_name.is_null() {
            if php_zend_type_core::flags_any_set((*(*edata).func).common.fn_flags, ZEND_ACC_CLOSURE as uint32_t) {
                (*tmp).function = xdebug_wrap_closure_location_around_function_name(
                    &raw mut (*(*edata).func).op_array,
                    (*(*edata).func).common.function_name,
                );
            } else {
                let mut current_block_34: u64;
                if strncmp(
                    &raw mut (*(*(*edata).func).common.function_name).val
                        as *mut ::core::ffi::c_char,
                    b"call_user_func\0" as *const u8 as *const ::core::ffi::c_char,
                    14 as size_t,
                ) == 0 as ::core::ffi::c_int
                {
                    let mut fname: *mut zend_string = ::core::ptr::null_mut::<
                        zend_string,
                    >();
                    let mut lineno: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    if php_zend_type_core::ptr_is_present((*edata).prev_execute_data.is_null())
                        && !(*(*edata).prev_execute_data).func.is_null()
                        && (*(*(*edata).prev_execute_data).func).type_0
                            as ::core::ffi::c_int == ZEND_USER_FUNCTION
                    {
                        fname = (*(*(*edata).prev_execute_data).func).op_array.filename;
                    }
                    if php_zend_type_core::ptr_is_absent(fname.is_null()) {
                        let mut tmp_fse: *mut function_stack_entry = xdebug_vector_element_get(
                            xdebug_globals.globals.base.stack,
                            (*xdebug_globals.globals.base.stack)
                                .count
                                .wrapping_sub(1 as size_t),
                        ) as *mut function_stack_entry;
                        if php_zend_type_core::ptr_is_present((*tmp_fse).filename.is_null()) {
                            fname = (*tmp_fse).filename;
                        }
                    }
                    if php_zend_type_core::ptr_is_absent(fname.is_null()) {
                        current_block_34 = 15144752117372207261;
                    } else {
                        lineno = find_line_number_for_current_execute_point(edata);
                        (*tmp).function = zend_strpprintf(
                            0 as size_t,
                            b"%s:{%s:%d}\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*(*edata).func).common.function_name).val
                                as *mut ::core::ffi::c_char,
                            &raw mut (*fname).val as *mut ::core::ffi::c_char,
                            lineno,
                        );
                        current_block_34 = 18153031941552419006;
                    }
                } else {
                    current_block_34 = 15144752117372207261;
                }
                match current_block_34 {
                    15144752117372207261 => {
                        (*tmp).function = zend_string_copy(
                            (*(*edata).func).common.function_name as *mut zend_string,
                        ) as *mut zend_string;
                    }
                    _ => {}
                }
            }
        } else if php_zend_type_core::ptr_is_present(edata.is_null()) && php_zend_type_core::ptr_is_present((*edata).func.is_null())
            && (*(*edata).func).type_0 as ::core::ffi::c_int == ZEND_EVAL_CODE
            && php_zend_type_core::ptr_is_present((*edata).prev_execute_data.is_null())
            && !(*(*edata).prev_execute_data).func.is_null()
            && !(*(*(*edata).prev_execute_data).func).common.function_name.is_null()
            && (strncmp(
                &raw mut (*(*(*(*edata).prev_execute_data).func).common.function_name)
                    .val as *mut ::core::ffi::c_char,
                b"assert\0" as *const u8 as *const ::core::ffi::c_char,
                6 as size_t,
            ) == 0 as ::core::ffi::c_int
                || strncmp(
                    &raw mut (*(*(*(*edata).prev_execute_data).func)
                        .common
                        .function_name)
                        .val as *mut ::core::ffi::c_char,
                    b"create_function\0" as *const u8 as *const ::core::ffi::c_char,
                    15 as size_t,
                ) == 0 as ::core::ffi::c_int)
        {
            (*tmp).type_0 = XFUNC_NORMAL;
            (*tmp).function = zend_string_init(
                b"{internal eval}\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"{internal eval}\0" as *const u8 as *const ::core::ffi::c_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        } else if php_zend_type_core::ptr_is_present(edata.is_null()) && php_zend_type_core::ptr_is_present((*edata).prev_execute_data.is_null())
            && !(*(*edata).prev_execute_data).func.is_null()
            && (*(*(*edata).prev_execute_data).func).type_0 as ::core::ffi::c_int
                == ZEND_USER_FUNCTION && !(*(*edata).prev_execute_data).opline.is_null()
            && (*(*(*edata).prev_execute_data).opline).opcode as ::core::ffi::c_int
                == ZEND_INCLUDE_OR_EVAL
        {
            match (*(*(*edata).prev_execute_data).opline).extended_value {
                1 => {
                    (*tmp).type_0 = XFUNC_EVAL;
                }
                2 => {
                    (*tmp).type_0 = XFUNC_INCLUDE;
                }
                8 => {
                    (*tmp).type_0 = XFUNC_REQUIRE;
                }
                4 => {
                    (*tmp).type_0 = XFUNC_INCLUDE_ONCE;
                }
                16 => {
                    (*tmp).type_0 = XFUNC_REQUIRE_ONCE;
                }
                _ => {
                    (*tmp).type_0 = XFUNC_UNKNOWN;
                }
            }
        } else if php_zend_type_core::ptr_is_present(edata.is_null()) && php_zend_type_core::ptr_is_present((*edata).prev_execute_data.is_null()) {
            xdebug_build_fname(tmp, (*edata).prev_execute_data);
        } else {
            (*tmp).type_0 = XFUNC_UNKNOWN;
        }
    }
}
pub const NO_VARIADIC: ::core::ffi::c_int = INT_MAX;
unsafe extern "C" fn collect_params_internal(
    mut fse: *mut function_stack_entry,
    mut zdata: *mut zend_execute_data,
    mut op_array: *mut zend_op_array,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut is_variadic: ::core::ffi::c_int = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t)) as ::core::ffi::c_int;
    let mut is_trampoline: ::core::ffi::c_int = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)) as ::core::ffi::c_int;
    let mut variadic_at_pos: ::core::ffi::c_int = NO_VARIADIC;
    let mut variadic_sensitive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut names_expected: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arguments_sent: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arguments_storage: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    arguments_sent = (*zdata).This.u2.num_args as ::core::ffi::c_int;
    if arguments_sent > USHRT_MAX {
        return;
    }
    names_expected = (*(*zdata).func).internal_function.num_args as ::core::ffi::c_int;
    if names_expected > arguments_sent {
        names_expected = arguments_sent;
    }
    if php_zend_type_core::value_is_nonzero(is_variadic) && php_zend_type_core::value_is_zero(is_trampoline) {
        names_expected += 1;
    }
    if names_expected > arguments_sent {
        arguments_storage = names_expected;
    } else {
        arguments_storage = arguments_sent;
    }
    (*fse).varc = arguments_storage as ::core::ffi::c_ushort;
    (*fse).var = malloc(
        ((*fse).varc as size_t)
            .wrapping_mul(::core::mem::size_of::<xdebug_var_name>() as size_t),
    ) as *mut xdebug_var_name;
    i = 0 as ::core::ffi::c_int;
    while i < (*fse).varc as ::core::ffi::c_int {
        let ref mut fresh1 = (*(*fse).var.offset(i as isize)).name;
        *fresh1 = ::core::ptr::null_mut::<zend_string>();
        (*(*fse).var.offset(i as isize)).data.u1.type_info = IS_UNDEF as uint32_t;
        (*(*fse).var.offset(i as isize)).is_variadic = 0 as ::core::ffi::c_int;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < names_expected {
        if !(*(*op_array).arg_info.offset(i as isize)).name.is_null() {
            let ref mut fresh2 = (*(*fse).var.offset(i as isize)).name;
            *fresh2 = zend_string_init(
                (*(*(*zdata).func).internal_function.arg_info.offset(i as isize)).name,
                strlen(
                    (*(*(*zdata).func).internal_function.arg_info.offset(i as isize))
                        .name,
                ),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            if (*(*op_array).arg_info.offset(i as isize)).type_0.type_mask
                & _ZEND_IS_VARIADIC_BIT as uint32_t != 0 as uint32_t
                && variadic_at_pos == NO_VARIADIC
            {
                (*(*fse).var.offset(i as isize)).is_variadic = 1 as ::core::ffi::c_int;
                variadic_at_pos = i;
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < arguments_sent {
        let mut attribute: *mut zend_attribute = ::core::ptr::null_mut::<
            zend_attribute,
        >();
        attribute = zend_get_parameter_attribute_str(
            (*(*zdata).func).common.attributes,
            b"sensitiveparameter\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
            i as uint32_t,
        );
        if php_zend_type_core::ptr_is_present(attribute.is_null()) && (*(*fse).var.offset(i as isize)).is_variadic != 0 {
            variadic_sensitive = 1 as ::core::ffi::c_int;
        }
        if (php_zend_type_core::value_is_nonzero(variadic_sensitive) || php_zend_type_core::ptr_is_present(attribute.is_null()))
            && (*(*fse).var.offset(i as isize)).is_variadic == 0
        {
            let mut _s: *const ::core::ffi::c_char = b"[Sensitive Parameter]\0"
                as *const u8 as *const ::core::ffi::c_char;
            let mut __z: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
            let mut __s: *mut zend_string = zend_string_init(
                _s,
                strlen(_s),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut _z1: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
            let mut _z2: *const zval = (zdata as *mut zval)
                .offset(
                    ((::core::mem::size_of::<zend_execute_data>() as usize)
                        .wrapping_add(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as ::core::ffi::c_int
                        + (i + 1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                        as isize,
                );
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        }
        i += 1;
    }
    if php_zend_type_core::flags_any_set((*zdata).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut i_0: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
        (*fse).varc = ((*fse).varc as uint32_t)
            .wrapping_add(zend_hash_num_elements((*zdata).extra_named_params))
            as ::core::ffi::c_ushort as ::core::ffi::c_ushort;
        (*fse).var = realloc(
            (*fse).var as *mut ::core::ffi::c_void,
            ((*fse).varc as size_t)
                .wrapping_mul(::core::mem::size_of::<xdebug_var_name>() as size_t),
        ) as *mut xdebug_var_name;
        let mut __ht: *const HashTable = (*zdata).extra_named_params;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_0: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_0;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_0 = __z_0.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                name = __key;
                param = _z;
                let ref mut fresh3 = (*(*fse).var.offset(i_0 as isize)).name;
                *fresh3 = zend_string_copy(name as *mut zend_string) as *mut zend_string;
                let mut _z1_0: *mut zval = &raw mut (*(*fse).var.offset(i_0 as isize))
                    .data;
                let mut _z2_0: *const zval = param;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                (*(*fse).var.offset(i_0 as isize)).is_variadic = 0 as ::core::ffi::c_int;
                i_0 += 1;
            }
            _count = _count.wrapping_sub(1);
        }
    }
}
unsafe extern "C" fn collect_params(
    mut fse: *mut function_stack_entry,
    mut zdata: *mut zend_execute_data,
    mut op_array: *mut zend_op_array,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut is_variadic: ::core::ffi::c_int = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t)) as ::core::ffi::c_int;
    let mut is_trampoline: ::core::ffi::c_int = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)) as ::core::ffi::c_int;
    let mut variadic_at_pos: ::core::ffi::c_int = NO_VARIADIC;
    let mut variadic_sensitive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut names_expected: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arguments_sent: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arguments_storage: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    arguments_sent = (*zdata).This.u2.num_args as ::core::ffi::c_int;
    names_expected = (*op_array).num_args as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(is_variadic) && php_zend_type_core::value_is_zero(is_trampoline) {
        names_expected += 1;
        arguments_sent += 1;
    }
    if names_expected > arguments_sent {
        arguments_storage = names_expected;
    } else {
        arguments_storage = arguments_sent;
    }
    (*fse).varc = arguments_storage as ::core::ffi::c_ushort;
    (*fse).var = malloc(
        ((*fse).varc as size_t)
            .wrapping_mul(::core::mem::size_of::<xdebug_var_name>() as size_t),
    ) as *mut xdebug_var_name;
    i = 0 as ::core::ffi::c_int;
    while i < (*fse).varc as ::core::ffi::c_int {
        let ref mut fresh4 = (*(*fse).var.offset(i as isize)).name;
        *fresh4 = ::core::ptr::null_mut::<zend_string>();
        (*(*fse).var.offset(i as isize)).data.u1.type_info = IS_UNDEF as uint32_t;
        (*(*fse).var.offset(i as isize)).is_variadic = 0 as ::core::ffi::c_int;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < names_expected {
        if !(*(*op_array).arg_info.offset(i as isize)).name.is_null() {
            let ref mut fresh5 = (*(*fse).var.offset(i as isize)).name;
            *fresh5 = zend_string_copy(
                (*(*op_array).arg_info.offset(i as isize)).name as *mut zend_string,
            ) as *mut zend_string;
        }
        if (*(*op_array).arg_info.offset(i as isize)).type_0.type_mask
            & _ZEND_IS_VARIADIC_BIT as uint32_t != 0 as uint32_t
            && variadic_at_pos == NO_VARIADIC
        {
            (*(*fse).var.offset(i as isize)).is_variadic = 1 as ::core::ffi::c_int;
            variadic_at_pos = i;
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*fse).varc as ::core::ffi::c_int {
        let mut attribute: *mut zend_attribute = ::core::ptr::null_mut::<
            zend_attribute,
        >();
        if i < names_expected || php_zend_type_core::value_is_nonzero(is_trampoline) {
            attribute = zend_get_parameter_attribute_str(
                (*(*zdata).func).common.attributes,
                b"sensitiveparameter\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                    .wrapping_sub(1 as size_t),
                i as uint32_t,
            );
            if php_zend_type_core::ptr_is_present(attribute.is_null()) && (*(*fse).var.offset(i as isize)).is_variadic != 0
            {
                variadic_sensitive = 1 as ::core::ffi::c_int;
            }
            if (php_zend_type_core::value_is_nonzero(variadic_sensitive) || php_zend_type_core::ptr_is_present(attribute.is_null()))
                && (*(*fse).var.offset(i as isize)).is_variadic == 0
            {
                let mut _s: *const ::core::ffi::c_char = b"[Sensitive Parameter]\0"
                    as *const u8 as *const ::core::ffi::c_char;
                let mut __z: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
                let mut __s: *mut zend_string = zend_string_init(
                    _s,
                    strlen(_s),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            } else {
                let mut _z1: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
                let mut _z2: *const zval = (zdata as *mut zval)
                    .offset(
                        ((::core::mem::size_of::<zend_execute_data>() as usize)
                            .wrapping_add(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            as ::core::ffi::c_int
                            + (i + 1 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                            as isize,
                    );
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            }
        } else if php_zend_type_core::value_is_nonzero(variadic_sensitive) {
            let mut _s_0: *const ::core::ffi::c_char = b"[Sensitive Parameter]\0"
                as *const u8 as *const ::core::ffi::c_char;
            let mut __z_0: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
            let mut __s_0: *mut zend_string = zend_string_init(
                _s_0,
                strlen(_s_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
            (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut _z1_0: *mut zval = &raw mut (*(*fse).var.offset(i as isize)).data;
            let mut _z2_0: *const zval = (zdata as *mut zval)
                .offset(
                    ((::core::mem::size_of::<zend_execute_data>() as usize)
                        .wrapping_add(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        as ::core::ffi::c_int
                        + ((*(*zdata).func).op_array.last_var as uint32_t)
                            .wrapping_add((*(*zdata).func).op_array.T)
                            .wrapping_add(i as uint32_t)
                            .wrapping_sub(names_expected as uint32_t)
                            as ::core::ffi::c_int) as isize,
                );
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
            if php_zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_0).gc);
            }
        }
        i += 1;
    }
    if php_zend_type_core::flags_any_set((*zdata).This.u1.type_info, ZEND_CALL_HAS_EXTRA_NAMED_PARAMS as uint32_t) {
        let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut param: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut i_0: ::core::ffi::c_int = (*fse).varc as ::core::ffi::c_int;
        (*fse).varc = ((*fse).varc as uint32_t)
            .wrapping_add(zend_hash_num_elements((*zdata).extra_named_params))
            as ::core::ffi::c_ushort as ::core::ffi::c_ushort;
        (*fse).var = realloc(
            (*fse).var as *mut ::core::ffi::c_void,
            ((*fse).varc as size_t)
                .wrapping_mul(::core::mem::size_of::<xdebug_var_name>() as size_t),
        ) as *mut xdebug_var_name;
        let mut __ht: *const HashTable = (*zdata).extra_named_params;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_1: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z_1;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_1 = __z_1.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z_1 as *mut Bucket;
                __z_1 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                name = __key;
                param = _z;
                let ref mut fresh6 = (*(*fse).var.offset(i_0 as isize)).name;
                *fresh6 = zend_string_copy(name as *mut zend_string) as *mut zend_string;
                let mut _z1_1: *mut zval = &raw mut (*(*fse).var.offset(i_0 as isize))
                    .data;
                let mut _z2_1: *const zval = param;
                let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                (*_z1_1).value.counted = _gc_1;
                (*_z1_1).u1.type_info = _t_1;
                if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_1).gc);
                }
                (*(*fse).var.offset(i_0 as isize)).is_variadic = 0 as ::core::ffi::c_int;
                i_0 += 1;
            }
            _count = _count.wrapping_sub(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_add_stack_frame(
    mut zdata: *mut zend_execute_data,
    mut op_array: *mut zend_op_array,
    mut type_0: ::core::ffi::c_int,
) -> *mut function_stack_entry {
    let mut edata: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    let mut opline_ptr: *mut *mut zend_op = ::core::ptr::null_mut::<*mut zend_op>();
    let mut tmp: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut cur_opcode: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if type_0 == XDEBUG_USER_DEFINED {
        edata = (*zdata).prev_execute_data;
    } else {
        edata = zdata;
    }
    if php_zend_type_core::ptr_is_present(edata.is_null()) {
        opline_ptr = &raw mut (*edata).opline as *mut *mut zend_op;
    }
    tmp = xdebug_vector_push(xdebug_globals.globals.base.stack)
        as *mut function_stack_entry;
    (*tmp)
        .set_level(
            (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_ushort
                as ::core::ffi::c_ushort,
        );
    (*tmp).set_user_defined(type_0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    (*tmp).op_array = op_array;
    xdebug_globals.globals.base.function_count = xdebug_globals
        .globals
        .base
        .function_count
        .wrapping_add(1);
    (*tmp).function_nr = xdebug_globals.globals.base.function_count;
    let mut ptr: *mut zend_execute_data = edata;
    while php_zend_type_core::ptr_is_present(ptr.is_null())
        && (php_zend_type_core::ptr_is_absent((*ptr).func.is_null())
            || !((*(*ptr).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION))
    {
        ptr = (*ptr).prev_execute_data;
    }
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        (*tmp).filename = zend_string_copy(
            (*(*ptr).func).op_array.filename as *mut zend_string,
        ) as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_absent((*tmp).filename.is_null()) {
        (*tmp).filename = (if type_0 == XDEBUG_USER_DEFINED && php_zend_type_core::ptr_is_present(op_array.is_null())
            && php_zend_type_core::ptr_is_present((*op_array).filename.is_null())
        {
            zend_string_copy((*op_array).filename as *mut zend_string)
        } else {
            ::core::ptr::null_mut::<zend_string>()
        }) as *mut zend_string;
    }
    if php_zend_type_core::ptr_is_absent((*tmp).filename.is_null()) && php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.stack.is_null()) {
        let mut tail_fse: *mut function_stack_entry = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        if php_zend_type_core::ptr_is_present((*tail_fse).filename.is_null()) {
            (*tmp).filename = zend_string_copy((*tail_fse).filename as *mut zend_string)
                as *mut zend_string;
        }
    }
    if php_zend_type_core::ptr_is_absent((*tmp).filename.is_null()) {
        (*tmp).filename = zend_string_init(
            b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    (*tmp).lineno = 0 as ::core::ffi::c_int;
    (*tmp).prev_memory = xdebug_globals.globals.base.prev_memory as ::core::ffi::c_long;
    (*tmp).memory = zend_memory_usage(0 as ::core::ffi::c_int != 0)
        as ::core::ffi::c_long;
    xdebug_globals.globals.base.prev_memory = (*tmp).memory as ::core::ffi::c_uint;
    if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) != 0
        || (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
    {
        (*tmp).nanotime = xdebug_get_nanotime();
    } else {
        (*tmp).nanotime = 0 as uint64_t;
    }
    xdebug_build_fname(&raw mut (*tmp).function, zdata);
    if php_zend_type_core::value_is_zero((*tmp).function.type_0) {
        (*tmp).function.function = zend_string_init(
            b"{main}\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"{main}\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*tmp).function.object_class = ::core::ptr::null_mut::<zend_string>();
        (*tmp).function.scope_class = ::core::ptr::null_mut::<zend_string>();
        (*tmp).function.type_0 = XFUNC_MAIN;
    } else if php_zend_type_core::flags_any_set((*tmp).function.type_0, XFUNC_INCLUDES) {
        (*tmp).lineno = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(opline_ptr.is_null()) {
            cur_opcode = *opline_ptr;
            if php_zend_type_core::ptr_is_present(cur_opcode.is_null()) {
                (*tmp).lineno = (*cur_opcode).lineno as ::core::ffi::c_int;
            }
        }
        if (*tmp).function.type_0 == XFUNC_EVAL
            && php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.last_eval_statement.is_null())
        {
            (*tmp).function.include_filename = zend_string_copy(
                xdebug_globals.globals.base.last_eval_statement as *mut zend_string,
            ) as *mut zend_string;
        } else {
            (*tmp).function.include_filename = zend_string_copy(
                zend_get_executed_filename_ex() as *mut zend_string,
            ) as *mut zend_string;
        }
    } else {
        (*tmp).lineno = find_line_number_for_current_execute_point(edata);
        (*tmp).is_variadic = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_VARIADIC as uint32_t)) as ::core::ffi::c_int
            as ::core::ffi::c_uchar;
        (*tmp).is_trampoline = (php_zend_type_core::flags_any_set((*(*zdata).func).common.fn_flags, ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t)) as ::core::ffi::c_int
            as ::core::ffi::c_uchar;
        if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) != 0
            || (if xdebug_global_mode
                & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
            {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) != 0
        {
            if (*(*zdata).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
                collect_params(tmp, zdata, op_array);
            } else {
                collect_params_internal(tmp, zdata, op_array);
            }
        }
    }
    xdebug_filter_run(tmp);
    xdebug_coverage_count_line_if_branch_check_active(
        op_array,
        (*tmp).filename,
        (*tmp).lineno,
    );
    return tmp;
}
unsafe extern "C" fn xdebug_execute_user_code_begin(
    mut execute_data: *mut zend_execute_data,
) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    if php_zend_type_core::flags_are_clear((*(*execute_data).func).op_array.fn_flags, ZEND_ACC_GENERATOR as uint32_t) {
        (*execute_data).opline = (*(*execute_data).func).op_array.opcodes;
    }
    if php_zend_type_core::value_is_nonzero(xdebug_globals.globals.base.in_execution as ::core::ffi::c_int)
        && php_zend_type_core::value_is_zero((*xdebug_globals.globals.base.stack).count)
        && php_zend_type_core::flags_are_clear(executor_globals.flags as ::core::ffi::c_int, EG_FLAGS_IN_SHUTDOWN)
    {
        if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            xdebug_debugger_set_program_name((*op_array).filename);
            xdebug_debug_init_if_requested_at_startup();
        }
        if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            xdebug_gcstats_init_if_requested(op_array);
        }
        if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            xdebug_profiler_init_if_requested(op_array);
        }
        if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0
        {
            xdebug_tracing_init_if_requested(op_array);
        }
    }
    if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) != 0
        && (*xdebug_globals.globals.base.stack).count as zend_long
            >= xdebug_globals.settings.base.max_nesting_level
        && xdebug_globals.settings.base.max_nesting_level
            != -(1 as ::core::ffi::c_int) as zend_long
    {
        zend_throw_exception_ex(
            zend_ce_error,
            0 as zend_long,
            b"Xdebug has detected a possible infinite loop, and aborted your script with a stack depth of '%ld' frames\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.base.max_nesting_level,
        );
    }
    fse = xdebug_add_stack_frame(execute_data, op_array, XDEBUG_USER_DEFINED);
    (*fse).function.internal = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(fse.is_null())
        && xdebug_vector_element_is_valid(
            xdebug_globals.globals.base.stack,
            fse.offset(-(1 as ::core::ffi::c_int as isize)) as *mut ::core::ffi::c_void,
        ) != 0 && php_zend_type_core::ptr_is_present((*fse).function.function.is_null())
        && zend_string_equals_cstr(
            (*fse).function.function,
            b"__call\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        let ref mut fresh0 = *fse.offset(-(1 as ::core::ffi::c_int as isize));
        (*fresh0)
            .set_user_defined(
                XDEBUG_USER_DEFINED as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
            );
    }
    xdebug_control_socket_dispatch();
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_monitor_handler(fse);
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_tracing_execute_ex(fse);
    }
    (*fse).execute_data = (*execute_data).prev_execute_data;
    if php_zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t) {
        (*fse).symbol_table = (*execute_data).symbol_table as *mut HashTable;
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        (*fse).code_coverage_init = xdebug_coverage_execute_ex(
            fse,
            op_array,
            &raw mut (*fse).code_coverage_filename,
            &raw mut (*fse).code_coverage_function_name,
        ) != 0;
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        if (*fse).function.type_0 == XFUNC_EVAL {
            xdebug_debugger_register_eval(fse);
        }
        xdebug_debugger_handle_breakpoints(
            fse,
            XDEBUG_BREAKPOINT_TYPE_CALL | XDEBUG_BREAKPOINT_TYPE_EXTERNAL,
            ::core::ptr::null_mut::<zval>(),
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_profiler_execute_ex(fse, op_array);
    }
}
unsafe extern "C" fn xdebug_execute_user_code_end(
    mut execute_data: *mut zend_execute_data,
    mut retval: *mut zval,
) {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_profiler_execute_ex_end(fse);
    }
    if (*fse).code_coverage_init {
        xdebug_coverage_execute_ex_end(
            fse,
            op_array,
            (*fse).code_coverage_filename,
            (*fse).code_coverage_function_name,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_tracing_execute_ex_end(fse, execute_data, retval);
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        let mut return_value: *mut zval = ::core::ptr::null_mut::<zval>();
        if php_zend_type_core::value_is_zero((*fse).is_trampoline) && php_zend_type_core::ptr_is_present(retval.is_null())
            && php_zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_GENERATOR as uint32_t)
        {
            return_value = (*execute_data).return_value;
        }
        xdebug_debugger_handle_breakpoints(
            fse,
            XDEBUG_BREAKPOINT_TYPE_RETURN | XDEBUG_BREAKPOINT_TYPE_EXTERNAL,
            return_value,
        );
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.stack.is_null()) {
        xdebug_vector_pop(xdebug_globals.globals.base.stack);
    }
}
unsafe extern "C" fn should_run_user_handler(
    mut execute_data: *mut zend_execute_data,
) -> bool {
    let mut op_array: *mut zend_op_array = &raw mut (*(*execute_data).func).op_array;
    let mut prev_edata: *mut zend_execute_data = (*execute_data).prev_execute_data;
    if !((*op_array).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION) {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(op_array.is_null())
        && (*op_array).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        && php_zend_type_core::ptr_is_present((*op_array).filename.is_null()) && php_zend_type_core::ptr_is_present((*op_array).filename.is_null())
        && strcmp(
            b"xdebug://debug-eval\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*op_array).filename).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(prev_edata.is_null()) && php_zend_type_core::ptr_is_present((*prev_edata).func.is_null())
        && (*(*prev_edata).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        && php_zend_type_core::ptr_is_present((*prev_edata).opline.is_null())
        && (*(*prev_edata).opline).opcode as ::core::ffi::c_int == ZEND_EXT_STMT
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn should_run_user_handler_wrapper(
    mut execute_data: *mut zend_execute_data,
) -> bool {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.stack.is_null()) {
        return false_0 != 0;
    }
    return !should_run_user_handler(execute_data);
}
pub unsafe extern "C" fn xdebug_execute_ex(mut execute_data: *mut zend_execute_data) {
    let mut run_user_handler: bool = should_run_user_handler_wrapper(execute_data);
    if run_user_handler {
        xdebug_execute_user_code_begin(execute_data);
    }
    xdebug_old_execute_ex.expect("non-null function pointer")(execute_data);
    if run_user_handler {
        xdebug_execute_user_code_end(execute_data, (*execute_data).return_value);
    }
}
unsafe extern "C" fn check_soap_call(
    mut fse: *mut function_stack_entry,
    mut execute_data: *mut zend_execute_data,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*fse).function.object_class.is_null())
        && php_zend_type_core::ptr_is_present((*execute_data).This.value.obj.is_null())
        && zval_get_type(&raw mut (*execute_data).This) as ::core::ffi::c_int
            == IS_OBJECT
        && !zend_hash_str_find_ptr(
                &raw mut module_registry,
                b"soap\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            .is_null()
    {
        let mut soap_server_ce: *mut zend_class_entry = ::core::ptr::null_mut::<
            zend_class_entry,
        >();
        let mut soap_client_ce: *mut zend_class_entry = ::core::ptr::null_mut::<
            zend_class_entry,
        >();
        soap_server_ce = zend_hash_str_find_ptr(
            compiler_globals.class_table,
            b"soapserver\0" as *const u8 as *const ::core::ffi::c_char,
            10 as size_t,
        ) as *mut zend_class_entry;
        soap_client_ce = zend_hash_str_find_ptr(
            compiler_globals.class_table,
            b"soapclient\0" as *const u8 as *const ::core::ffi::c_char,
            10 as size_t,
        ) as *mut zend_class_entry;
        if php_zend_type_core::ptr_is_absent(soap_server_ce.is_null()) || php_zend_type_core::ptr_is_absent(soap_client_ce.is_null()) {
            return 0 as ::core::ffi::c_int;
        }
        if instanceof_function((*(*execute_data).This.value.obj).ce, soap_server_ce)
            as ::core::ffi::c_int != 0
            || instanceof_function((*(*execute_data).This.value.obj).ce, soap_client_ce)
                as ::core::ffi::c_int != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn should_run_internal_handler(
    mut execute_data: *mut zend_execute_data,
) -> bool {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.stack.is_null()) {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_absent(execute_data.is_null()) || php_zend_type_core::ptr_is_absent((*execute_data).func.is_null())
        || (*(*execute_data).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn xdebug_execute_internal_begin(
    mut execute_data: *mut zend_execute_data,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) != 0
        && (*xdebug_globals.globals.base.stack).count as zend_long
            >= xdebug_globals.settings.base.max_nesting_level
        && xdebug_globals.settings.base.max_nesting_level
            != -(1 as ::core::ffi::c_int) as zend_long
    {
        zend_throw_exception_ex(
            zend_ce_error,
            0 as zend_long,
            b"Xdebug has detected a possible infinite loop, and aborted your script with a stack depth of '%ld' frames\0"
                as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.settings.base.max_nesting_level,
        );
    }
    fse = xdebug_add_stack_frame(
        execute_data,
        &raw mut (*(*execute_data).func).op_array,
        XDEBUG_BUILT_IN,
    );
    (*fse).function.internal = 1 as ::core::ffi::c_int;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_monitor_handler(fse);
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        (*fse).function_call_traced = xdebug_tracing_execute_internal(fse) != 0;
    }
    (*fse).execute_data = (*execute_data).prev_execute_data;
    if php_zend_type_core::flags_any_set((*execute_data).This.u1.type_info, ZEND_CALL_HAS_SYMBOL_TABLE as uint32_t) {
        (*fse).symbol_table = (*execute_data).symbol_table as *mut HashTable;
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_debugger_handle_breakpoints(
            fse,
            XDEBUG_BREAKPOINT_TYPE_CALL,
            ::core::ptr::null_mut::<zval>(),
        );
    }
    if check_soap_call(fse, execute_data) != 0 {
        (*fse).soap_error_cb = zend_error_cb;
        xdebug_base_use_original_error_cb();
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_profiler_execute_internal(fse);
    }
}
unsafe extern "C" fn xdebug_execute_internal_end(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_profiler_execute_internal_end(fse);
    }
    if (*fse).soap_error_cb.is_some() {
        zend_error_cb = (*fse).soap_error_cb;
    }
    if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) != 0 && php_zend_type_core::value_is_nonzero((*fse).function_call_traced as ::core::ffi::c_int)
    {
        xdebug_tracing_execute_internal_end(fse, return_value);
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_debugger_handle_breakpoints(
            fse,
            XDEBUG_BREAKPOINT_TYPE_RETURN,
            return_value,
        );
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.stack.is_null()) {
        xdebug_vector_pop(xdebug_globals.globals.base.stack);
    }
}
unsafe extern "C" fn xdebug_execute_begin(mut execute_data: *mut zend_execute_data) {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.stack.is_null()) {
        return;
    }
    if should_run_user_handler(execute_data) {
        xdebug_execute_user_code_begin(execute_data);
    }
    if should_run_internal_handler(execute_data) {
        xdebug_execute_internal_begin(execute_data);
    }
}
unsafe extern "C" fn xdebug_execute_end(
    mut execute_data: *mut zend_execute_data,
    mut retval: *mut zval,
) {
    if php_zend_type_core::ptr_is_absent(xdebug_globals.globals.base.stack.is_null()) {
        return;
    }
    if should_run_user_handler(execute_data) {
        xdebug_execute_user_code_end(execute_data, retval);
    }
    if should_run_internal_handler(execute_data) {
        xdebug_execute_internal_end(execute_data, retval);
    }
}
unsafe extern "C" fn xdebug_observer_init(
    mut execute_data: *mut zend_execute_data,
) -> zend_observer_fcall_handlers {
    return _zend_observer_fcall_handlers {
        begin: Some(
            xdebug_execute_begin as unsafe extern "C" fn(*mut zend_execute_data) -> (),
        ),
        end: Some(
            xdebug_execute_end
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ),
    };
}
unsafe extern "C" fn xdebug_base_overloaded_functions_setup() {
    let mut orig: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"set_time_limit\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        orig_set_time_limit_func = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_xdebug_set_time_limit
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"error_reporting\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        orig_error_reporting_func = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_xdebug_error_reporting
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"pcntl_exec\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        orig_pcntl_exec_func = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_xdebug_pcntl_exec
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"pcntl_fork\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        orig_pcntl_fork_func = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_xdebug_pcntl_fork
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
    orig = zend_hash_str_find_ptr(
        compiler_globals.function_table,
        b"exit\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    if php_zend_type_core::ptr_is_present(orig.is_null()) {
        orig_exit_func = (*orig).internal_function.handler;
        (*orig).internal_function.handler = Some(
            zif_xdebug_exit
                as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
        ) as zif_handler;
    }
}
unsafe extern "C" fn xdebug_closure_serialize_deny_wrapper(
    mut object: *mut zval,
    mut buffer: *mut *mut ::core::ffi::c_uchar,
    mut buf_len: *mut size_t,
    mut data: *mut zend_serialize_data,
) -> ::core::ffi::c_int {
    let mut ce: *mut zend_class_entry = (*(*object).value.obj).ce
        as *mut zend_class_entry;
    if !xdebug_globals.globals.base.in_var_serialisation {
        zend_throw_exception_ex(
            ::core::ptr::null_mut::<zend_class_entry>(),
            0 as zend_long,
            b"Serialization of '%s' is not allowed\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
        );
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_fiber_entry_ctor(
    mut stack: *mut xdebug_vector,
) -> *mut xdebug_fiber_entry {
    let mut tmp: *mut xdebug_fiber_entry = malloc(
        ::core::mem::size_of::<xdebug_fiber_entry>() as size_t,
    ) as *mut xdebug_fiber_entry;
    (*tmp).stack = stack;
    return tmp;
}
unsafe extern "C" fn xdebug_fiber_entry_dtor(mut entry: *mut xdebug_fiber_entry) {
    xdebug_vector_destroy((*entry).stack);
    free(entry as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn create_key_for_fiber(
    mut fiber: *mut zend_fiber_context,
) -> *mut zend_string {
    return zend_strpprintf(
        0 as size_t,
        b"{fiber:%0lX}\0" as *const u8 as *const ::core::ffi::c_char,
        fiber as uintptr_t,
    );
}
unsafe extern "C" fn add_fiber_main(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) {
    let mut tmp: *mut function_stack_entry = xdebug_vector_push(
        xdebug_globals.globals.base.stack,
    ) as *mut function_stack_entry;
    (*tmp)
        .set_level(
            (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_ushort
                as ::core::ffi::c_ushort,
        );
    (*tmp)
        .set_user_defined(
            XDEBUG_BUILT_IN as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
        );
    (*tmp).function.type_0 = XFUNC_FIBER;
    (*tmp).function.object_class = ::core::ptr::null_mut::<zend_string>();
    (*tmp).function.scope_class = ::core::ptr::null_mut::<zend_string>();
    (*tmp).function.function = zend_string_copy(fiber_key as *mut zend_string)
        as *mut zend_string;
    (*tmp).filename = zend_string_copy(
        zend_get_executed_filename_ex() as *mut zend_string,
    ) as *mut zend_string;
    (*tmp).lineno = zend_get_executed_lineno() as ::core::ffi::c_int;
    (*tmp).prev_memory = xdebug_globals.globals.base.prev_memory as ::core::ffi::c_long;
    (*tmp).memory = zend_memory_usage(0 as ::core::ffi::c_int != 0)
        as ::core::ffi::c_long;
    xdebug_globals.globals.base.prev_memory = (*tmp).memory as ::core::ffi::c_uint;
    (*tmp).nanotime = xdebug_get_nanotime();
}
unsafe extern "C" fn create_stack_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) -> *mut xdebug_vector {
    let mut tmp_stack: *mut xdebug_vector = xdebug_vector_alloc(
        ::core::mem::size_of::<function_stack_entry>() as size_t,
        Some(
            function_stack_entry_dtor
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
    );
    let mut entry: *mut xdebug_fiber_entry = xdebug_fiber_entry_ctor(tmp_stack);
    xdebug_hash_add_or_update(
        xdebug_globals.globals.base.fiber_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        entry as *const ::core::ffi::c_void,
    );
    return tmp_stack;
}
unsafe extern "C" fn remove_stack_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) {
    xdebug_hash_extended_delete(
        xdebug_globals.globals.base.fiber_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
    );
}
unsafe extern "C" fn find_stack_for_fiber(
    mut fiber_key: *mut zend_string,
    mut fiber: *mut zend_fiber_context,
) -> *mut xdebug_vector {
    let mut entry: *mut xdebug_fiber_entry = ::core::ptr::null_mut::<
        xdebug_fiber_entry,
    >();
    xdebug_hash_extended_find(
        xdebug_globals.globals.base.fiber_stacks,
        &raw mut (*fiber_key).val as *mut ::core::ffi::c_char,
        (*fiber_key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut entry as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    );
    return (*entry).stack;
}
unsafe extern "C" fn xdebug_fiber_switch_observer(
    mut from: *mut zend_fiber_context,
    mut to: *mut zend_fiber_context,
) {
    let mut current_stack: *mut xdebug_vector = ::core::ptr::null_mut::<xdebug_vector>();
    let mut to_key: *mut zend_string = create_key_for_fiber(to);
    if (*from).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut from_key: *mut zend_string = create_key_for_fiber(from);
        if xdebug_globals.globals.debugger.context.next_stack
            == find_stack_for_fiber(from_key, from)
        {
            xdebug_globals.globals.debugger.context.next_stack = ::core::ptr::null_mut::<
                xdebug_vector,
            >();
        }
        remove_stack_for_fiber(from_key, from);
        zend_string_release(from_key as *mut zend_string);
    }
    if (*to).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        current_stack = create_stack_for_fiber(to_key, to);
    } else {
        current_stack = find_stack_for_fiber(to_key, to);
    }
    xdebug_globals.globals.base.stack = current_stack;
    if (*to).status as ::core::ffi::c_uint
        == ZEND_FIBER_STATUS_INIT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        add_fiber_main(to_key, to);
    }
    zend_string_release(to_key as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_minit(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) {
    xdebug_old_error_cb = zend_error_cb;
    xdebug_new_error_cb = Some(
        xdebug_error_cb
            as unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut zend_string,
                ::core::ffi::c_uint,
                *mut zend_string,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut zend_string,
                uint32_t,
                *mut zend_string,
            ) -> (),
        >;
    zend_observer_fcall_register(
        Some(
            xdebug_observer_init
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                ) -> zend_observer_fcall_handlers,
        ),
    );
    xdebug_old_execute_ex = zend_execute_ex;
    zend_execute_ex = Some(
        xdebug_execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
    ) as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    xdebug_globals.globals.base.error_reporting_override = 0 as zend_long;
    xdebug_globals.globals.base.error_reporting_overridden = 0 as ::core::ffi::c_int
        != 0;
    xdebug_globals.globals.base.output_is_tty = OUTPUT_NOT_CHECKED;
    zend_observer_fiber_switch_register(
        Some(
            xdebug_fiber_switch_observer
                as unsafe extern "C" fn(
                    *mut zend_fiber_context,
                    *mut zend_fiber_context,
                ) -> (),
        ),
    );
    xdebug_globals.globals.base.private_tmp = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_read_systemd_private_tmp_directory(
        &raw mut xdebug_globals.globals.base.private_tmp,
    );
    xdebug_globals.globals.base.control_socket_path = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_globals.globals.base.control_socket_fd = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.base.control_socket_last_trigger = 0 as zend_long;
    xdebug_base_overloaded_functions_setup();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_mshutdown() {
    zend_compile_file = old_compile_file;
    zend_execute_ex = xdebug_old_execute_ex;
    zend_execute_internal = xdebug_old_execute_internal;
    zend_error_cb = xdebug_old_error_cb;
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.private_tmp.is_null()) {
        free(xdebug_globals.globals.base.private_tmp as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_post_startup() {
    old_compile_file = zend_compile_file;
    zend_compile_file = Some(
        xdebug_compile_file
            as unsafe extern "C" fn(
                *mut zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut zend_op_array,
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut zend_op_array,
        >;
}

extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}
// Hand-restored: c2rust dropped this function with
// "name not declared: 'zend_ce_closure'" (base.c:1326); faithful
// translation of base.c xdebug_base_rinit (see cleanup.py header).
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_rinit() {
    if (xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
        || xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0)
        && zend_hash_str_find(
            core_globals.http_globals[3].value.arr,
            b"HTTP_SOAPACTION\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        .is_null()
    {
        xdebug_base_use_xdebug_error_cb();
        xdebug_base_use_xdebug_throw_exception_hook();
    }
    {
        let mut fiber_key: *mut zend_string =
            create_key_for_fiber(executor_globals.main_fiber_context);
        xdebug_globals.globals.base.fiber_stacks = xdebug_hash_alloc(
            64 as ::core::ffi::c_int,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut xdebug_fiber_entry) -> ()>,
                xdebug_hash_dtor_t,
            >(Some(
                xdebug_fiber_entry_dtor
                    as unsafe extern "C" fn(*mut xdebug_fiber_entry) -> (),
            )),
        );
        xdebug_globals.globals.base.stack =
            create_stack_for_fiber(fiber_key, executor_globals.main_fiber_context);
        zend_string_release(fiber_key as *mut zend_string);
    }
    xdebug_globals.globals.base.in_debug_info = 0 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.base.prev_memory = 0 as ::core::ffi::c_uint;
    xdebug_globals.globals.base.function_count =
        (-1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    xdebug_globals.globals.base.last_eval_statement =
        ::core::ptr::null_mut::<zend_string>();
    xdebug_globals.globals.base.last_exception_trace =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    xdebug_globals.globals.base.start_nanotime = xdebug_get_nanotime();
    xdebug_globals.globals.base.in_var_serialisation = 0 as ::core::ffi::c_int != 0;
    (*zend_ce_closure).serialize = Some(
        xdebug_closure_serialize_deny_wrapper
            as unsafe extern "C" fn(
                *mut zval,
                *mut *mut ::core::ffi::c_uchar,
                *mut size_t,
                *mut zend_serialize_data,
            ) -> ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_zero(xdebug_globals.globals.base.working_tsc_clock) {
        if xdebug_globals.settings.base.control_socket_granularity
            == 2 as ::core::ffi::c_int
        {
            xdebug_log_ex(
                0 as ::core::ffi::c_int,
                3 as ::core::ffi::c_int,
                b"TSC-NO\0" as *const u8 as *const ::core::ffi::c_char,
                b"Not setting up control socket with default value due to unavailable 'tsc' clock\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_globals.settings.base.control_socket_granularity =
                1 as ::core::ffi::c_int;
        }
        if xdebug_globals.settings.base.control_socket_granularity
            == 3 as ::core::ffi::c_int
        {
            xdebug_log_ex(
                0 as ::core::ffi::c_int,
                3 as ::core::ffi::c_int,
                b"TSC-INFREQ\0" as *const u8 as *const ::core::ffi::c_char,
                b"Due to unavailable TSC clock, setting poll granularity to 100ms instead of 25ms\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_globals.settings.base.control_socket_threshold_ms =
                100 as zend_long;
        }
    }
    if xdebug_globals.settings.base.control_socket_granularity
        != 1 as ::core::ffi::c_int
    {
        xdebug_control_socket_setup();
    }
    xdebug_globals.globals.base.in_execution = 1 as ::core::ffi::c_int != 0;
    xdebug_globals.globals.base.filter_type_code_coverage = 0 as zend_long;
    xdebug_globals.globals.base.filter_type_stack = 0 as zend_long;
    xdebug_globals.globals.base.filter_type_tracing = 0 as zend_long;
    xdebug_globals.globals.base.filters_code_coverage = xdebug_llist_alloc(Some(
        xdebug_llist_string_dtor
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> (),
    ));
    xdebug_globals.globals.base.filters_stack = xdebug_llist_alloc(Some(
        xdebug_llist_string_dtor
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> (),
    ));
    xdebug_globals.globals.base.filters_tracing = xdebug_llist_alloc(Some(
        xdebug_llist_string_dtor
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
            ) -> (),
    ));
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.private_tmp.is_null()) {
        xdebug_log_ex(
            0 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
            b"PRIVTMP\0" as *const u8 as *const ::core::ffi::c_char,
            b"Systemd Private Temp Directory is enabled (%s)\0" as *const u8
                as *const ::core::ffi::c_char,
            xdebug_globals.globals.base.private_tmp,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_post_deactivate() {
    xdebug_hash_destroy(xdebug_globals.globals.base.fiber_stacks);
    xdebug_globals.globals.base.fiber_stacks = ::core::ptr::null_mut::<xdebug_hash>();
    xdebug_globals.globals.base.stack = ::core::ptr::null_mut::<xdebug_vector>();
    xdebug_globals.globals.base.in_debug_info = 0 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.last_eval_statement.is_null()) {
        zend_string_release(
            xdebug_globals.globals.base.last_eval_statement as *mut zend_string,
        );
        xdebug_globals.globals.base.last_eval_statement = ::core::ptr::null_mut::<
            zend_string,
        >();
    }
    if php_zend_type_core::ptr_is_present(xdebug_globals.globals.base.last_exception_trace.is_null()) {
        free(
            xdebug_globals.globals.base.last_exception_trace as *mut ::core::ffi::c_void,
        );
        xdebug_globals.globals.base.last_exception_trace = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    xdebug_llist_destroy(xdebug_globals.globals.base.filters_code_coverage, NULL_1);
    xdebug_llist_destroy(xdebug_globals.globals.base.filters_stack, NULL_1);
    xdebug_llist_destroy(xdebug_globals.globals.base.filters_tracing, NULL_1);
    xdebug_globals.globals.base.filters_tracing = ::core::ptr::null_mut::<
        xdebug_llist,
    >();
    xdebug_globals.globals.base.filters_code_coverage = ::core::ptr::null_mut::<
        xdebug_llist,
    >();
    xdebug_control_socket_teardown();
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_rshutdown() {
    xdebug_globals.globals.base.in_execution = 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn xdebug_error_cb(
    mut orig_type: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    error_lineno: ::core::ffi::c_uint,
    mut message: *mut zend_string,
) {
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        let mut type_0: ::core::ffi::c_int = orig_type & E_ALL;
        let mut error_type_str: *mut ::core::ffi::c_char = xdebug_error_type(type_0);
        xdebug_debugger_error_cb(
            error_filename,
            error_lineno as ::core::ffi::c_int,
            type_0,
            error_type_str,
            &raw mut (*message).val as *mut ::core::ffi::c_char,
        );
        free(error_type_str as *mut ::core::ffi::c_void);
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_develop_error_cb(
            orig_type,
            error_filename,
            error_lineno as uint32_t,
            message,
        );
    } else {
        xdebug_old_error_cb
            .expect(
                "non-null function pointer",
            )(orig_type, error_filename, error_lineno as uint32_t, message);
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_use_original_error_cb() {
    zend_error_cb = xdebug_old_error_cb;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_use_xdebug_error_cb() {
    zend_error_cb = xdebug_new_error_cb;
}
unsafe extern "C" fn xdebug_throw_exception_hook(mut exception: *mut zend_object) {
    let mut code: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut message: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut file: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut line: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut exception_ce: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    let mut code_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut dummy: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    }) == 0
        && (if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
            != 0
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(exception.is_null()) {
        return;
    }
    if zend_is_unwind_exit(exception) {
        return;
    }
    if zend_is_graceful_exit(exception) {
        return;
    }
    exception_ce = (*exception).ce as *mut zend_class_entry;
    code = zend_read_property(
        exception_ce,
        exception,
        b"code\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    message = zend_read_property(
        exception_ce,
        exception,
        b"message\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    file = zend_read_property(
        exception_ce,
        exception,
        b"file\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    line = zend_read_property(
        exception_ce,
        exception,
        b"line\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        &raw mut dummy,
    );
    if zval_get_type(code) as ::core::ffi::c_int == IS_LONG {
        if php_zend_type_core::value_is_nonzero((*code).value.lval) {
            code_str = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*code).value.lval,
            );
        }
    } else if zval_get_type(code) as ::core::ffi::c_int != IS_STRING {
        code_str = strdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if zval_get_type(message) as ::core::ffi::c_int != IS_STRING {
        message = ::core::ptr::null_mut::<zval>();
    }
    if zval_get_type(file) as ::core::ffi::c_int != IS_STRING {
        _convert_to_string(file as *mut zval);
    }
    convert_to_long(line as *mut zval);
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_develop_throw_exception_hook(
            exception,
            file,
            line,
            code,
            code_str,
            message,
        );
    }
    if if xdebug_global_mode & (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int != 0
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } != 0
    {
        xdebug_debugger_throw_exception_hook(
            exception,
            file,
            line,
            code,
            code_str,
            message,
        );
    }
    if php_zend_type_core::ptr_is_present(code_str.is_null()) {
        free(code_str as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_base_use_xdebug_throw_exception_hook() {
    zend_throw_exception_hook = Some(
        xdebug_throw_exception_hook as unsafe extern "C" fn(*mut zend_object) -> (),
    ) as Option<unsafe extern "C" fn(*mut zend_object) -> ()>;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_set_time_limit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        orig_set_time_limit_func
            .expect("non-null function pointer")(execute_data, return_value);
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_error_reporting(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)
        && xdebug_globals.globals.base.error_reporting_overridden as ::core::ffi::c_int
            != 0 && xdebug_globals.globals.debugger.remote_connection_enabled
    {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = xdebug_globals.globals.base.error_reporting_override;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    orig_error_reporting_func
        .expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_pcntl_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    xdebug_profiler_pcntl_exec_handler();
    orig_pcntl_exec_func.expect("non-null function pointer")(execute_data, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_exit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    orig_exit_func.expect("non-null function pointer")(execute_data, return_value);
    xdebug_profiler_exit_function_handler();
}
#[no_mangle]
pub unsafe extern "C" fn zif_xdebug_pcntl_fork(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    orig_pcntl_fork_func.expect("non-null function pointer")(execute_data, return_value);
    xdebug_debugger_restart_if_pid_changed();
}
pub const XDEBUG_FILTER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_CHAN_CONFIG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const USHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__ * 2 as ::core::ffi::c_int
    + 1 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_long;
pub const E_COMPILE_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_long;
pub const E_USER_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_long;
pub const E_USER_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_long;
pub const E_ALL: ::core::ffi::c_int = E_ERROR | E_WARNING | E_PARSE | E_NOTICE
    | E_CORE_ERROR | E_CORE_WARNING | E_COMPILE_ERROR | E_COMPILE_WARNING | E_USER_ERROR
    | E_USER_WARNING | E_USER_NOTICE | E_RECOVERABLE_ERROR | E_DEPRECATED
    | E_USER_DEPRECATED;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
