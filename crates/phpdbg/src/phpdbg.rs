// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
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
pub struct _zend_mm_heap {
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
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_strpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn destroy_op_array(op_array: *mut zend_op_array);
    fn zend_alter_ini_entry_ex(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
        force_change: bool,
    ) -> zend_result;
    fn zend_parse_parameters(
        num_args: uint32_t,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_mm_alloc(heap: *mut zend_mm_heap, size: size_t) -> *mut ::core::ffi::c_void;
    fn _zend_mm_free(heap: *mut zend_mm_heap, p: *mut ::core::ffi::c_void);
    fn _zend_mm_realloc(
        heap: *mut zend_mm_heap,
        p: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_mm_get_heap() -> *mut zend_mm_heap;
    fn zend_mm_set_custom_handlers(
        heap: *mut zend_mm_heap,
        _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
        _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        _realloc: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
            ) -> *mut ::core::ffi::c_void,
        >,
    );
    fn zend_mm_get_custom_handlers(
        heap: *mut zend_mm_heap,
        _malloc: *mut Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
        _free: *mut Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        _realloc: *mut Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
            ) -> *mut ::core::ffi::c_void,
        >,
    );
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn dup(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_add_empty_element(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn signal(__sig: ::core::ffi::c_int, __handler: __sighandler_t) -> __sighandler_t;
    fn zend_signal_activate();
    fn zend_signal_startup();
    fn zend_signal(
        signo: ::core::ffi::c_int,
        handler: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    );
    fn zend_sigaction(
        signo: ::core::ffi::c_int,
        act: *const sigaction,
        oldact: *mut sigaction,
    );
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn siglongjmp(__env: *mut __jmp_buf_tag, __val: ::core::ffi::c_int) -> !;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    static mut zend_execute_ex: Option<
        unsafe extern "C" fn(*mut zend_execute_data) -> (),
    >;
    fn zend_get_executed_filename() -> *const ::core::ffi::c_char;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_objects_store_mark_destructed(objects: *mut zend_objects_store);
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_string_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        strval: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_constant(c: *mut zend_constant) -> *mut zend_constant;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn _php_stream_get_url_stream_wrappers_hash() -> *mut HashTable;
    fn php_output_activate() -> ::core::ffi::c_int;
    fn php_output_deactivate();
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut php_stream_stdio_ops: php_stream_ops;
    fn _php_stream_fopen_from_fd(
        fd: ::core::ffi::c_int,
        mode: *const ::core::ffi::c_char,
        persistent_id: *const ::core::ffi::c_char,
        zero_position: bool,
    ) -> *mut php_stream;
    static mut core_globals: _php_core_globals;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_startup(sf: *mut sapi_module_struct);
    fn sapi_shutdown();
    fn sapi_deactivate();
    static mut php_import_environment_variables: Option<
        unsafe extern "C" fn(*mut zval) -> (),
    >;
    fn php_register_variable(
        var: *const ::core::ffi::c_char,
        val: *const ::core::ffi::c_char,
        track_vars_array: *mut zval,
    );
    fn php_getopt(
        argc: ::core::ffi::c_int,
        argv: *const *mut ::core::ffi::c_char,
        opts: *const opt_struct,
        optarg: *mut *mut ::core::ffi::c_char,
        optind: *mut ::core::ffi::c_int,
        show_err: ::core::ffi::c_int,
        arg_start: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_get_version(
        sapi_module_0: *mut sapi_module_struct,
    ) -> *mut ::core::ffi::c_char;
    fn php_request_startup() -> zend_result;
    fn php_request_shutdown(dummy: *mut ::core::ffi::c_void);
    fn php_module_startup(
        sf: *mut sapi_module_struct,
        additional_module: *mut zend_module_entry,
    ) -> zend_result;
    fn php_module_shutdown();
    fn php_module_shutdown_wrapper(
        sapi_globals_0: *mut sapi_module_struct,
    ) -> ::core::ffi::c_int;
    fn phpdbg_set_sigsafe_mem(mem: *mut ::core::ffi::c_char);
    fn phpdbg_clear_sigsafe_mem();
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_out_internal(
        fd: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_process_print(
        fd: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
        msg: *const ::core::ffi::c_char,
        msglen: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn phpdbg_resolve_path(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn phpdbg_set_color_ex(
        element: ::core::ffi::c_int,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
    );
    fn phpdbg_set_prompt(_: *const ::core::ffi::c_char);
    fn phpdbg_get_terminal_height() -> uint32_t;
    fn phpdbg_setup_watchpoints();
    fn phpdbg_destroy_watchpoints();
    fn phpdbg_release_watch_elements();
    fn phpdbg_purge_watchpoint_tree();
    fn phpdbg_watchpoint_segfault_handler(
        info: *mut siginfo_t,
        context: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn phpdbg_watch_efree(ptr: *mut ::core::ffi::c_void);
    fn phpdbg_set_breakpoint_file(
        filename: *const ::core::ffi::c_char,
        path_len: size_t,
        lineno: zend_ulong,
    );
    fn phpdbg_set_breakpoint_symbol(
        func_name: *const ::core::ffi::c_char,
        func_name_len: size_t,
    );
    fn phpdbg_set_breakpoint_method(
        class_name: *const ::core::ffi::c_char,
        func_name: *const ::core::ffi::c_char,
    );
    fn phpdbg_set_breakpoint_opline_ex(opline: phpdbg_opline_ptr_t);
    fn phpdbg_export_breakpoints_to_string(str: *mut *mut ::core::ffi::c_char);
    fn phpdbg_string_init(buffer: *mut ::core::ffi::c_char);
    fn phpdbg_init(
        init_file: *mut ::core::ffi::c_char,
        init_file_len: size_t,
        use_default: bool,
    );
    fn phpdbg_interactive(
        allow_async_unsafe: bool,
        input: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phpdbg_compile() -> ::core::ffi::c_int;
    fn phpdbg_compile_stdin(code: *mut zend_string) -> ::core::ffi::c_int;
    fn phpdbg_force_interruption();
    fn phpdbg_do_stdin(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_run(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_execute_ex(execute_data: *mut zend_execute_data);
    fn phpdbg_list_file(
        _: *mut zend_string,
        _: uint32_t,
        _: ::core::ffi::c_int,
        _: uint32_t,
    );
    fn phpdbg_init_list();
    fn phpdbg_list_update();
    fn phpdbg_print_opcodes(function: *const ::core::ffi::c_char);
    fn phpdbg_do_help_cmd(type_0: *const ::core::ffi::c_char);
    fn zend_vm_kind() -> ::core::ffi::c_int;
    fn php_ini_builder_prepend(
        b: *mut php_ini_builder,
        src: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn php_ini_builder_unquoted(
        b: *mut php_ini_builder,
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        value: *const ::core::ffi::c_char,
        value_length: size_t,
    );
    fn php_ini_builder_define(b: *mut php_ini_builder, arg: *const ::core::ffi::c_char);
    fn php_free_shutdown_functions();
}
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
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type size_t = usize;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type pthread_t = ::core::ffi::c_ulong;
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
pub type zend_mm_heap = _zend_mm_heap;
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
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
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
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_25,
    pub _timer: C2RustUnnamed_24,
    pub _rt: C2RustUnnamed_23,
    pub _sigchld: C2RustUnnamed_22,
    pub _sigfault: C2RustUnnamed_19,
    pub _sigpoll: C2RustUnnamed_18,
    pub _sigsys: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub _addr_bnd: C2RustUnnamed_21,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_26,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
}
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
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
pub type zend_function_entry = _zend_function_entry;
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
    pub is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error: [u8; 2],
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1) as u16
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3) as u16
    }
    pub fn set_in_free(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1) as u16
    }
    pub fn set_eof(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1) as u16
    }
    pub fn set___exposed(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3) as u16
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1) as u16
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1) as u16
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        ((u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1) as u16
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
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
        unsafe extern "C" fn(
            *mut php_stream_wrapper,
            *mut php_stream,
        ) -> ::core::ffi::c_int,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub read: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub close: Option<
        unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
        unsafe extern "C" fn(
            *mut php_stream,
            *mut php_stream_statbuf,
        ) -> ::core::ffi::c_int,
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
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_module_struct {
    pub name: *mut ::core::ffi::c_char,
    pub pretty_name: *mut ::core::ffi::c_char,
    pub startup: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub shutdown: Option<
        unsafe extern "C" fn(*mut _sapi_module_struct) -> ::core::ffi::c_int,
    >,
    pub activate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub deactivate: Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
    pub ub_write: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub flush: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub get_stat: Option<unsafe extern "C" fn() -> *mut zend_stat_t>,
    pub getenv: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            size_t,
        ) -> *mut ::core::ffi::c_char,
    >,
    pub sapi_error: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *const ::core::ffi::c_char, ...) -> (),
    >,
    pub header_handler: Option<
        unsafe extern "C" fn(
            *mut sapi_header_struct,
            sapi_header_op_enum,
            *mut sapi_headers_struct,
        ) -> ::core::ffi::c_int,
    >,
    pub send_headers: Option<
        unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
    >,
    pub send_header: Option<
        unsafe extern "C" fn(*mut sapi_header_struct, *mut ::core::ffi::c_void) -> (),
    >,
    pub read_post: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
    >,
    pub read_cookies: Option<unsafe extern "C" fn() -> *mut ::core::ffi::c_char>,
    pub register_server_variables: Option<unsafe extern "C" fn(*mut zval) -> ()>,
    pub log_message: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> (),
    >,
    pub get_request_time: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_double) -> zend_result,
    >,
    pub terminate_process: Option<unsafe extern "C" fn() -> ()>,
    pub php_ini_path_override: *mut ::core::ffi::c_char,
    pub default_post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub treat_data: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut ::core::ffi::c_char,
            *mut zval,
        ) -> (),
    >,
    pub executable_location: *mut ::core::ffi::c_char,
    pub php_ini_ignore: ::core::ffi::c_int,
    pub php_ini_ignore_cwd: ::core::ffi::c_int,
    pub get_fd: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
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
    pub options_cache: [C2RustUnnamed_27; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_27 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opt_struct {
    pub opt_char: ::core::ffi::c_char,
    pub need_param: ::core::ffi::c_int,
    pub opt_name: *mut ::core::ffi::c_char,
}
pub type opt_struct = _opt_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_signal_safe_mem {
    pub mem: *mut ::core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut zend_mm_heap,
    pub old_heap: *mut zend_mm_heap,
}
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_28 = 7;
pub const P_STDERR: C2RustUnnamed_28 = 6;
pub const P_STDOUT: C2RustUnnamed_28 = 5;
pub const P_WRITE: C2RustUnnamed_28 = 4;
pub const P_WRITELN: C2RustUnnamed_28 = 3;
pub const P_NOTICE: C2RustUnnamed_28 = 2;
pub const P_ERROR: C2RustUnnamed_28 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_30,
    pub ptr: C2RustUnnamed_29,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_29 {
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
pub union C2RustUnnamed_30 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_32,
    pub method: C2RustUnnamed_31,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_frame_t {
    pub num: ::core::ffi::c_int,
    pub generator: *mut zend_generator,
    pub execute_data: *mut zend_execute_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_lexer_data {
    pub len: ::core::ffi::c_uint,
    pub text: *mut ::core::ffi::c_uchar,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub marker: *mut ::core::ffi::c_uchar,
    pub ctxmarker: *mut ::core::ffi::c_uchar,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_34,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_33,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_34 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_element {
    pub id: uint32_t,
    pub watch: *mut phpdbg_watchpoint_t,
    pub flags: ::core::ffi::c_char,
    pub child: *mut _phpdbg_watch_element,
    pub parent: *mut _phpdbg_watch_element,
    pub child_container: HashTable,
    pub parent_container: *mut HashTable,
    pub name_in_parent: *mut zend_string,
    pub str_0: *mut zend_string,
    pub backup: C2RustUnnamed_35,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_35 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
pub type phpdbg_opline_ptr_t = *mut _zend_op;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breaksymbol_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub symbol: *const ::core::ffi::c_char,
}
pub type phpdbg_breaksymbol_t = _phpdbg_breaksymbol_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakop_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub name: *const ::core::ffi::c_char,
    pub hash: zend_ulong,
}
pub type phpdbg_breakop_t = _phpdbg_breakop_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_breakcond_t {
    pub id: ::core::ffi::c_int,
    pub type_0: uint8_t,
    pub hits: zend_ulong,
    pub disabled: bool,
    pub code: *const ::core::ffi::c_char,
    pub code_len: size_t,
    pub paramed: bool,
    pub param: phpdbg_param_t,
    pub hash: zend_ulong,
    pub ops: *mut zend_op_array,
}
pub type phpdbg_breakcond_t = _phpdbg_breakcond_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_entry {
    pub next: *mut phpdbg_oplog_entry,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub filename: *mut zend_string,
    pub opcodes: *mut zend_op,
    pub op: *mut zend_op,
}
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phpdbg_globals {
    pub bp: [HashTable; 11],
    pub registered: HashTable,
    pub seek: HashTable,
    pub seek_ex: *mut zend_execute_data,
    pub handled_exception: *mut zend_object,
    pub frame: phpdbg_frame_t,
    pub last_line: uint32_t,
    pub cur_command: *mut ::core::ffi::c_char,
    pub lexer: phpdbg_lexer_data,
    pub parser_stack: *mut phpdbg_param_t,
    pub old_sigsegv_signal: sigaction,
    pub watch_userfaultfd: ::core::ffi::c_int,
    pub watch_userfault_thread: pthread_t,
    pub watchpoint_tree: phpdbg_btree,
    pub watch_HashTables: phpdbg_btree,
    pub watch_elements: HashTable,
    pub watch_collisions: HashTable,
    pub watch_recreation: HashTable,
    pub watch_free: HashTable,
    pub watchlist_mem: *mut HashTable,
    pub original_watchlist_mem: *mut HashTable,
    pub watchlist_mem_backup: *mut HashTable,
    pub watchpoint_hit: bool,
    pub original_free_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    >,
    pub watch_tmp: *mut phpdbg_watch_element,
    pub exec: *mut ::core::ffi::c_char,
    pub exec_len: size_t,
    pub ops: *mut zend_op_array,
    pub retval: zval,
    pub bp_count: ::core::ffi::c_int,
    pub vmret: ::core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub init_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >,
    pub file_sources: HashTable,
    pub oplog_arena: *mut zend_arena,
    pub oplog_list: *mut phpdbg_oplog_list,
    pub oplog_cur: *mut phpdbg_oplog_entry,
    pub io: [C2RustUnnamed_37; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_36,
    pub req_id: zend_ulong,
    pub prompt: [*mut ::core::ffi::c_char; 2],
    pub colors: [*const phpdbg_color_t; 3],
    pub buffer: *mut ::core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut FILE,
    pub orig_url_wrap_php: *const php_stream_wrapper,
    pub input_buffer: [::core::ffi::c_char; 500],
    pub input_buflen: ::core::ffi::c_int,
    pub sigsafe_mem: phpdbg_signal_safe_mem,
    pub sigsegv_bailout: *mut sigjmp_buf,
    pub flags: uint64_t,
    pub sapi_name_ptr: *mut ::core::ffi::c_char,
    pub lines: zend_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_36 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_37 {
    pub fd: ::core::ffi::c_int,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_file_source {
    pub buf: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub op_array: zend_op_array,
    pub lines: uint32_t,
    pub line: [uint32_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_ini_builder {
    pub value: *mut ::core::ffi::c_char,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stdio_stream_data {
    pub file: *mut FILE,
    pub fd: ::core::ffi::c_int,
}
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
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
pub const IS_RESOURCE_EX: ::core::ffi::c_int = IS_RESOURCE
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_COMPILE_EXTENDED_STMT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_COMPILE_EXTENDED_FCALL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_COMPILE_EXTENDED_INFO: ::core::ffi::c_int = ZEND_COMPILE_EXTENDED_STMT
    | ZEND_COMPILE_EXTENDED_FCALL;
pub const ZEND_VM_KIND_HYBRID: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_NEW: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const ZEND_EXT_FCALL_BEGIN: ::core::ffi::c_int = 102 as ::core::ffi::c_int;
pub const ZEND_EXT_FCALL_END: ::core::ffi::c_int = 103 as ::core::ffi::c_int;
pub const ZEND_TICKS: ::core::ffi::c_int = 105 as ::core::ffi::c_int;
pub const ZEND_THROW: ::core::ffi::c_int = 108 as ::core::ffi::c_int;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_DECLARE_FUNCTION: ::core::ffi::c_int = 141 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CONST: ::core::ffi::c_int = 143 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CLASS: ::core::ffi::c_int = 144 as ::core::ffi::c_int;
pub const ZEND_DECLARE_CLASS_DELAYED: ::core::ffi::c_int = 145 as ::core::ffi::c_int;
pub const ZEND_DECLARE_ANON_CLASS: ::core::ffi::c_int = 146 as ::core::ffi::c_int;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163 as ::core::ffi::c_int;
pub const ZEND_BIND_GLOBAL: ::core::ffi::c_int = 168 as ::core::ffi::c_int;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203 as ::core::ffi::c_int;
pub const ZEND_DECLARE_ATTRIBUTED_CONST: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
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
unsafe extern "C" fn zend_string_free(mut s: *mut zend_string) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        };
    }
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
unsafe extern "C" fn zend_string_release_ex(
    mut s: *mut zend_string,
    mut persistent: bool,
) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_exists(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> bool {
    return !zend_hash_find(ht, key).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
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
pub const SA_SIGINFO: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SA_NODEFER: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_arena_create(mut size: size_t) -> *mut zend_arena {
    let mut arena: *mut zend_arena = (if 0 != 0 {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    }) as *mut zend_arena;
    (*arena).ptr = (arena as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
    (*arena).end = (arena as *mut ::core::ffi::c_char).offset(size as isize);
    (*arena).prev = ::core::ptr::null_mut::<zend_arena>();
    return arena;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_destroy(mut arena: *mut zend_arena) {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if php_zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    };
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const SAPI_HEADER_SENT_SUCCESSFULLY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PARSE_SERVER: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const S_IFREG: ::core::ffi::c_int = __S_IFREG;
pub const S_IFLNK: ::core::ffi::c_int = __S_IFLNK;
pub const PHPDBG_COLOR_PROMPT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_COLOR_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_COLOR_NOTICE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_PENDING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_SYM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPLINE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_COND: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_OPCODE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FUNCTION_OPLINE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_METHOD_OPLINE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_FILE_OPLINE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const PHPDBG_BREAK_MAP: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PHPDBG_NAME: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"phpdbg\0")
};
pub const PHPDBG_ISSUES: [::core::ffi::c_char; 38] = unsafe {
    ::core::mem::transmute::<
        [u8; 38],
        [::core::ffi::c_char; 38],
    >(*b"https://github.com/php/php-src/issues\0")
};
pub const PHPDBG_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
pub const PHPDBG_DEFAULT_PROMPT: [::core::ffi::c_char; 8] = unsafe {
    ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"prompt>\0")
};
pub const PHPDBG_NEXT: ::core::ffi::c_int = 2;
pub const PHPDBG_UNTIL: ::core::ffi::c_int = 3;
pub const PHPDBG_FINISH: ::core::ffi::c_int = 4;
pub const PHPDBG_LEAVE: ::core::ffi::c_int = 5;
pub const PHPDBG_IN_EVAL: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 12 as ::core::ffi::c_int;
pub const PHPDBG_STEP_OPCODE: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 14 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUIET: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 15 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUITTING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 16 as ::core::ffi::c_int;
pub const PHPDBG_IS_COLOURED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 17 as ::core::ffi::c_int;
pub const PHPDBG_IS_CLEANING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 18 as ::core::ffi::c_int;
pub const PHPDBG_IS_RUNNING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 19 as ::core::ffi::c_int;
pub const PHPDBG_IS_STEPONEVAL: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 24 as ::core::ffi::c_int;
pub const PHPDBG_IS_INITIALIZING: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 25 as ::core::ffi::c_int;
pub const PHPDBG_IS_SIGNALED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 26 as ::core::ffi::c_int;
pub const PHPDBG_IS_INTERACTIVE: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 27 as ::core::ffi::c_int;
pub const PHPDBG_PREVENT_INTERACTIVE: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 28 as ::core::ffi::c_int;
pub const PHPDBG_IS_BP_ENABLED: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 29 as ::core::ffi::c_int;
pub const PHPDBG_SHOW_REFCOUNTS: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 30 as ::core::ffi::c_int;
pub const PHPDBG_DISCARD_OUTPUT: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int;
pub const PHPDBG_HAS_PAGINATION: ::core::ffi::c_ulonglong = (1
    as ::core::ffi::c_ulonglong) << 33 as ::core::ffi::c_int;
pub const PHPDBG_IS_STOPPING: ::core::ffi::c_ulonglong = PHPDBG_IS_QUITTING
    | PHPDBG_IS_CLEANING;
pub const PHPDBG_PRESERVE_FLAGS_MASK: ::core::ffi::c_ulonglong = PHPDBG_SHOW_REFCOUNTS
    | PHPDBG_IS_STEPONEVAL | PHPDBG_IS_BP_ENABLED | PHPDBG_STEP_OPCODE | PHPDBG_IS_QUIET
    | PHPDBG_IS_COLOURED | PHPDBG_HAS_PAGINATION;
pub const PHPDBG_DEFAULT_FLAGS: ::core::ffi::c_ulonglong = PHPDBG_IS_QUIET
    | PHPDBG_IS_COLOURED | PHPDBG_IS_BP_ENABLED | PHPDBG_HAS_PAGINATION;
pub const PHPDBG_STDIN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_STDERR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_globals: zend_phpdbg_globals = _zend_phpdbg_globals {
    bp: [_zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    }; 11],
    registered: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    seek: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    seek_ex: ::core::ptr::null::<zend_execute_data>() as *mut zend_execute_data,
    handled_exception: ::core::ptr::null::<zend_object>() as *mut zend_object,
    frame: phpdbg_frame_t {
        num: 0,
        generator: ::core::ptr::null::<zend_generator>() as *mut zend_generator,
        execute_data: ::core::ptr::null::<zend_execute_data>() as *mut zend_execute_data,
    },
    last_line: 0,
    cur_command: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    lexer: phpdbg_lexer_data {
        len: 0,
        text: ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar,
        cursor: ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar,
        marker: ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar,
        ctxmarker: ::core::ptr::null::<::core::ffi::c_uchar>()
            as *mut ::core::ffi::c_uchar,
        state: 0,
    },
    parser_stack: ::core::ptr::null::<phpdbg_param_t>() as *mut phpdbg_param_t,
    old_sigsegv_signal: sigaction {
        __sigaction_handler: C2RustUnnamed_26 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    },
    watch_userfaultfd: 0,
    watch_userfault_thread: 0,
    watchpoint_tree: phpdbg_btree {
        count: 0,
        depth: 0,
        persistent: false,
        branch: ::core::ptr::null::<phpdbg_btree_branch>() as *mut phpdbg_btree_branch,
    },
    watch_HashTables: phpdbg_btree {
        count: 0,
        depth: 0,
        persistent: false,
        branch: ::core::ptr::null::<phpdbg_btree_branch>() as *mut phpdbg_btree_branch,
    },
    watch_elements: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    watch_collisions: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    watch_recreation: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    watch_free: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    watchlist_mem: ::core::ptr::null::<HashTable>() as *mut HashTable,
    original_watchlist_mem: ::core::ptr::null::<HashTable>() as *mut HashTable,
    watchlist_mem_backup: ::core::ptr::null::<HashTable>() as *mut HashTable,
    watchpoint_hit: false,
    original_free_function: None,
    watch_tmp: ::core::ptr::null::<phpdbg_watch_element>() as *mut phpdbg_watch_element,
    exec: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    exec_len: 0,
    ops: ::core::ptr::null::<zend_op_array>() as *mut zend_op_array,
    retval: _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    },
    bp_count: 0,
    vmret: 0,
    in_execution: false,
    unclean_eval: false,
    compile_file: None,
    init_compile_file: None,
    compile_string: None,
    file_sources: _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    },
    oplog_arena: ::core::ptr::null::<zend_arena>() as *mut zend_arena,
    oplog_list: ::core::ptr::null::<phpdbg_oplog_list>() as *mut phpdbg_oplog_list,
    oplog_cur: ::core::ptr::null::<phpdbg_oplog_entry>() as *mut phpdbg_oplog_entry,
    io: [C2RustUnnamed_37 { fd: 0 }; 3],
    php_stdiop_write: None,
    err_buf: C2RustUnnamed_36 {
        active: false,
        type_0: 0,
        fd: 0,
        msg: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        msglen: 0,
    },
    req_id: 0,
    prompt: [::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char; 2],
    colors: [::core::ptr::null::<phpdbg_color_t>(); 3],
    buffer: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    last_was_newline: false,
    stdin_file: ::core::ptr::null::<FILE>() as *mut FILE,
    orig_url_wrap_php: ::core::ptr::null::<php_stream_wrapper>(),
    input_buffer: [0; 500],
    input_buflen: 0,
    sigsafe_mem: phpdbg_signal_safe_mem {
        mem: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        allocated: false,
        heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
        old_heap: ::core::ptr::null::<zend_mm_heap>() as *mut zend_mm_heap,
    },
    sigsegv_bailout: ::core::ptr::null::<sigjmp_buf>() as *mut sigjmp_buf,
    flags: 0,
    sapi_name_ptr: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    lines: 0,
};
#[no_mangle]
pub static mut phpdbg_startup_run: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut phpdbg_booted: bool = 0 as ::core::ffi::c_int != 0;
static mut phpdbg_fully_started: bool = 0 as ::core::ffi::c_int != 0;
static mut use_mm_wrappers: bool = 1 as ::core::ffi::c_int != 0;
unsafe extern "C" fn php_phpdbg_destroy_bp_file(mut brake: *mut zval) {
    zend_hash_destroy((*brake).value.arr as *mut HashTable);
    _efree((*brake).value.arr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_phpdbg_destroy_bp_symbol(mut brake: *mut zval) {
    _efree(
        (*((*brake).value.ptr as *mut phpdbg_breaksymbol_t)).symbol
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
    );
    _efree((*brake).value.ptr);
}
unsafe extern "C" fn php_phpdbg_destroy_bp_opcode(mut brake: *mut zval) {
    _efree(
        (*((*brake).value.ptr as *mut phpdbg_breakop_t)).name as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
    );
    _efree((*brake).value.ptr);
}
unsafe extern "C" fn php_phpdbg_destroy_bp_opline(mut brake: *mut zval) {
    _efree((*brake).value.ptr);
}
unsafe extern "C" fn php_phpdbg_destroy_bp_methods(mut brake: *mut zval) {
    zend_hash_destroy((*brake).value.arr as *mut HashTable);
    _efree((*brake).value.arr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_phpdbg_destroy_bp_condition(mut data: *mut zval) {
    let mut brake: *mut phpdbg_breakcond_t = (*data).value.ptr
        as *mut phpdbg_breakcond_t;
    if php_zend_type_core::ptr_is_present((*brake).ops.is_null()) {
        destroy_op_array((*brake).ops);
        _efree((*brake).ops as *mut ::core::ffi::c_void);
    }
    _efree((*brake).code as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    _efree(brake as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn php_phpdbg_destroy_file_source(mut data: *mut zval) {
    let mut source: *mut phpdbg_file_source = (*data).value.ptr
        as *mut phpdbg_file_source;
    destroy_op_array(&raw mut (*source).op_array);
    if php_zend_type_core::ptr_is_present((*source).buf.is_null()) {
        _efree((*source).buf as *mut ::core::ffi::c_void);
    }
    _efree(source as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn php_phpdbg_globals_ctor(mut pg: *mut zend_phpdbg_globals) {
    (*pg).prompt[0 as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    (*pg).prompt[1 as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    (*pg).colors[0 as ::core::ffi::c_int as usize] = ::core::ptr::null::<
        phpdbg_color_t,
    >();
    (*pg).colors[1 as ::core::ffi::c_int as usize] = ::core::ptr::null::<
        phpdbg_color_t,
    >();
    (*pg).colors[2 as ::core::ffi::c_int as usize] = ::core::ptr::null::<
        phpdbg_color_t,
    >();
    (*pg).lines = phpdbg_get_terminal_height() as zend_ulong;
    (*pg).exec = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pg).exec_len = 0 as size_t;
    (*pg).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pg).last_was_newline = 1 as ::core::ffi::c_int != 0;
    (*pg).ops = ::core::ptr::null_mut::<zend_op_array>();
    (*pg).vmret = 0 as ::core::ffi::c_int;
    (*pg).in_execution = 0 as ::core::ffi::c_int != 0;
    (*pg).bp_count = 0 as ::core::ffi::c_int;
    (*pg).flags = PHPDBG_DEFAULT_FLAGS as uint64_t;
    memset(
        &raw mut (*pg).io as *mut C2RustUnnamed_37 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[C2RustUnnamed_37; 3]>() as size_t,
    );
    (*pg).frame.num = 0 as ::core::ffi::c_int;
    (*pg).frame.generator = ::core::ptr::null_mut::<zend_generator>();
    (*pg).sapi_name_ptr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pg).unclean_eval = 0 as ::core::ffi::c_int != 0;
    (*pg).req_id = 0 as zend_ulong;
    (*pg).err_buf.active = 0 as ::core::ffi::c_int != 0;
    (*pg).err_buf.type_0 = 0 as ::core::ffi::c_int;
    (*pg).input_buflen = 0 as ::core::ffi::c_int;
    (*pg).sigsafe_mem.mem = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pg).sigsegv_bailout = ::core::ptr::null_mut::<sigjmp_buf>();
    (*pg).oplog_list = ::core::ptr::null_mut::<phpdbg_oplog_list>();
    (*pg).stdin_file = ::core::ptr::null_mut::<FILE>();
    (*pg).cur_command = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*pg).last_line = 0 as uint32_t;
    (*pg).watch_userfaultfd = 0 as ::core::ffi::c_int;
    (*pg).watch_userfault_thread = 0 as pthread_t;
}
unsafe extern "C" fn zm_startup_phpdbg(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(0 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_file as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(1 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_file as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(2 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_symbol as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(7 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_methods as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(8 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_methods as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(9 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_methods as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(3 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_opline as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(6 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_opcode as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(4 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_methods as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(5 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        Some(php_phpdbg_destroy_bp_condition as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(10 as ::core::ffi::c_int as isize) as *mut HashTable,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.seek,
        8 as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.registered,
        8 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phpdbg_globals.file_sources,
        0 as uint32_t,
        Some(php_phpdbg_destroy_file_source as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    phpdbg_setup_watchpoints();
    zend_execute_ex = Some(
        phpdbg_execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
    ) as Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
    register_phpdbg_symbols(module_number);
    return SUCCESS;
}
unsafe extern "C" fn zm_shutdown_phpdbg(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_hash_destroy(&raw mut phpdbg_globals.registered);
    phpdbg_destroy_watchpoints();
    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUITTING) {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Script ended normally\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(phpdbg_globals.buffer.is_null()) {
        free(phpdbg_globals.buffer as *mut ::core::ffi::c_void);
        phpdbg_globals.buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
        free(phpdbg_globals.exec as *mut ::core::ffi::c_void);
        phpdbg_globals.exec = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(phpdbg_globals.oplog_list.is_null()) {
        let mut cur: *mut phpdbg_oplog_list = phpdbg_globals.oplog_list;
        loop {
            let mut prev: *mut phpdbg_oplog_list = (*cur).prev;
            _efree(cur as *mut ::core::ffi::c_void);
            cur = prev;
            if php_zend_type_core::ptr_is_absent(cur.is_null()) {
                break;
            }
        }
        zend_arena_destroy(phpdbg_globals.oplog_arena);
        phpdbg_globals.oplog_list = ::core::ptr::null_mut::<phpdbg_oplog_list>();
    }
    fflush(stdout);
    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.argv0.is_null()) {
        free(sapi_globals.request_info.argv0 as *mut ::core::ffi::c_void);
        sapi_globals.request_info.argv0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return SUCCESS;
}
unsafe extern "C" fn zm_activate_phpdbg(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    executor_globals.symtable_cache_limit = &raw mut executor_globals.symtable_cache
        as *mut *mut zend_array;
    if zend_vm_kind() != ZEND_VM_KIND_HYBRID {
        let mut key: *mut zend_string = zend_string_init(
            b"opcache.jit\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
            false_0 != 0,
        ) as *mut zend_string;
        let mut value: *mut zend_string = zend_string_init(
            b"off\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            false_0 != 0,
        ) as *mut zend_string;
        zend_alter_ini_entry_ex(
            key,
            value,
            ZEND_INI_SYSTEM,
            ZEND_INI_STAGE_STARTUP,
            false_0 != 0,
        );
        zend_string_release_ex(key as *mut zend_string, false_0 != 0);
        zend_string_release_ex(value as *mut zend_string, false_0 != 0);
    }
    return SUCCESS;
}
unsafe extern "C" fn zm_deactivate_phpdbg(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(phpdbg_globals.stdin_file.is_null()) {
        fclose(phpdbg_globals.stdin_file);
        phpdbg_globals.stdin_file = ::core::ptr::null_mut::<FILE>();
    }
    return SUCCESS;
}
unsafe extern "C" fn zm_post_zend_deactivate_phpdbg() -> zend_result {
    phpdbg_release_watch_elements();
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_exec(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut exec: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut exec,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut sb: zend_stat_t = stat {
        st_dev: 0 as __dev_t,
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
    let mut result: bool = 1 as ::core::ffi::c_int != 0;
    if stat(&raw mut (*exec).val as *mut ::core::ffi::c_char, &raw mut sb)
        != FAILURE as ::core::ffi::c_int
    {
        if sb.st_mode & (S_IFREG | S_IFLNK) as __mode_t != 0 {
            if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                let mut __z: *mut zval = return_value;
                let mut __s: *mut zend_string = zend_string_init(
                    phpdbg_globals.exec,
                    phpdbg_globals.exec_len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                free(phpdbg_globals.exec as *mut ::core::ffi::c_void);
                result = 0 as ::core::ffi::c_int != 0;
            }
            phpdbg_globals.exec = zend_strndup(
                &raw mut (*exec).val as *mut ::core::ffi::c_char,
                (*exec).len,
            );
            phpdbg_globals.exec_len = (*exec).len;
            if result {
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
            }
        } else {
            zend_error(
                E_WARNING,
                b"Failed to set execution context (%s), not a regular file or symlink\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*exec).val as *mut ::core::ffi::c_char,
            );
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
    } else {
        zend_error(
            E_WARNING,
            b"Failed to set execution context (%s) the file does not exist\0"
                as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*exec).val as *mut ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_break_next(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ex: *mut zend_execute_data = ::core::ptr::null_mut::<zend_execute_data>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    ex = executor_globals.current_execute_data as *mut zend_execute_data;
    while php_zend_type_core::ptr_is_present(ex.is_null()) && php_zend_type_core::ptr_is_present((*ex).func.is_null())
        && !((*(*ex).func).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION)
    {
        ex = (*ex).prev_execute_data as *mut zend_execute_data;
    }
    if php_zend_type_core::ptr_is_absent(ex.is_null()) {
        return;
    }
    phpdbg_set_breakpoint_opline_ex(
        ((*ex).opline as phpdbg_opline_ptr_t).offset(1 as ::core::ffi::c_int as isize),
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_break_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut flen: size_t = 0;
    let mut line: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"sl\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file,
        &raw mut flen,
        &raw mut line,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phpdbg_set_breakpoint_file(file, 0 as size_t, line as zend_ulong);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_break_method(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut class: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut method: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut clen: size_t = 0;
    let mut mlen: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut class,
        &raw mut clen,
        &raw mut method,
        &raw mut mlen,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phpdbg_set_breakpoint_method(class, method);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_break_function(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut function: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut function_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut function,
        &raw mut function_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phpdbg_set_breakpoint_symbol(function, function_len);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_clear(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_FILE as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_SYM as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
    );
    zend_hash_clean(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_COND as isize)
            as *mut HashTable,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_color(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut element: zend_long = 0;
    let mut color: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut color_len: size_t = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"ls\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut element,
        &raw mut color,
        &raw mut color_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    match element {
        2 | 1 | 0 => {
            phpdbg_set_color_ex(element as ::core::ffi::c_int, color, color_len);
        }
        _ => {
            zend_argument_value_error(
                1 as uint32_t,
                b"must be one of PHPDBG_COLOR_PROMPT, PHPDBG_COLOR_NOTICE, or PHPDBG_COLOR_ERROR\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_prompt(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prompt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prompt_len: size_t = 0 as size_t;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut prompt,
        &raw mut prompt_len,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    phpdbg_set_prompt(prompt);
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_start_oplog(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut prev: *mut phpdbg_oplog_list = ::core::ptr::null_mut::<phpdbg_oplog_list>();
    if (if (php_zend_type_core::value_is_zero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        zend_wrong_parameters_none_error();
        FAILURE as ::core::ffi::c_int
    }) == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    prev = phpdbg_globals.oplog_list;
    if php_zend_type_core::ptr_is_absent(prev.is_null()) {
        phpdbg_globals.oplog_arena = zend_arena_create(
            (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t,
        );
    }
    phpdbg_globals.oplog_list = (if 0 != 0 {
        if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<phpdbg_oplog_list>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<phpdbg_oplog_list>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<phpdbg_oplog_list>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<phpdbg_oplog_list>() as size_t)
    }) as *mut phpdbg_oplog_list;
    (*phpdbg_globals.oplog_list).prev = prev;
    phpdbg_globals.oplog_cur = &raw mut (*phpdbg_globals.oplog_list).start;
    (*phpdbg_globals.oplog_cur).next = ::core::ptr::null_mut::<phpdbg_oplog_entry>();
}
#[inline(always)]
unsafe extern "C" fn phpdbg_is_ignored_opcode(mut opcode: uint8_t) -> bool {
    return opcode as ::core::ffi::c_int == ZEND_NOP
        || opcode as ::core::ffi::c_int == ZEND_OP_DATA
        || opcode as ::core::ffi::c_int == ZEND_FE_FREE
        || opcode as ::core::ffi::c_int == ZEND_FREE
        || opcode as ::core::ffi::c_int == ZEND_ASSERT_CHECK
        || opcode as ::core::ffi::c_int == ZEND_VERIFY_RETURN_TYPE
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_CONST
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_ATTRIBUTED_CONST
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_CLASS
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_FUNCTION
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_CLASS_DELAYED
        || opcode as ::core::ffi::c_int == ZEND_DECLARE_ANON_CLASS
        || opcode as ::core::ffi::c_int == ZEND_FAST_RET
        || opcode as ::core::ffi::c_int == ZEND_TICKS
        || opcode as ::core::ffi::c_int == ZEND_EXT_STMT
        || opcode as ::core::ffi::c_int == ZEND_EXT_FCALL_BEGIN
        || opcode as ::core::ffi::c_int == ZEND_EXT_FCALL_END
        || opcode as ::core::ffi::c_int == ZEND_BIND_GLOBAL
        || opcode as ::core::ffi::c_int == ZEND_BIND_INIT_STATIC_OR_JMP;
}
unsafe extern "C" fn phpdbg_oplog_fill_executable(
    mut op_array: *mut zend_op_array,
    mut insert_ht: *mut HashTable,
    mut by_opcode: bool,
) {
    let mut cur: *mut zend_op = (*op_array)
        .opcodes
        .offset((*op_array).num_args as isize)
        .offset(
            (php_zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t))
                as ::core::ffi::c_int as isize,
        );
    let mut end: *mut zend_op = (*op_array).opcodes.offset((*op_array).last as isize);
    let mut insert_idx: zend_long = 0;
    let mut zero: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut zero;
    (*__z).value.lval = 0 as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    if (*op_array).last >= 1 as uint32_t
        && (((*end.offset(-(1 as ::core::ffi::c_int as isize))).opcode
            as ::core::ffi::c_int == ZEND_RETURN
            || (*end.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                as ::core::ffi::c_int == ZEND_RETURN_BY_REF
            || (*end.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                as ::core::ffi::c_int == ZEND_GENERATOR_RETURN)
            && ((*op_array).last > 1 as uint32_t
                && ((*end.offset(-(2 as ::core::ffi::c_int as isize))).opcode
                    as ::core::ffi::c_int == ZEND_RETURN
                    || (*end.offset(-(2 as ::core::ffi::c_int as isize))).opcode
                        as ::core::ffi::c_int == ZEND_RETURN_BY_REF
                    || (*end.offset(-(2 as ::core::ffi::c_int as isize))).opcode
                        as ::core::ffi::c_int == ZEND_GENERATOR_RETURN
                    || (*end.offset(-(2 as ::core::ffi::c_int as isize))).opcode
                        as ::core::ffi::c_int == ZEND_THROW)
                || php_zend_type_core::ptr_is_absent((*op_array).function_name.is_null())
                || (*end.offset(-(1 as ::core::ffi::c_int as isize))).extended_value
                    == -(1 as ::core::ffi::c_int) as uint32_t))
    {
        end = end.offset(-1);
    }
    while cur < end {
        let mut opcode: uint8_t = (*cur).opcode;
        if !phpdbg_is_ignored_opcode(opcode) {
            if by_opcode {
                insert_idx = cur.offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as zend_long;
            } else {
                insert_idx = (*cur).lineno as zend_long;
            }
            if opcode as ::core::ffi::c_int == ZEND_NEW
                && (*cur.offset(1 as ::core::ffi::c_int as isize)).opcode
                    as ::core::ffi::c_int == ZEND_DO_FCALL
            {
                cur = cur.offset(1);
            }
            zend_hash_index_update(insert_ht, insert_idx as zend_ulong, &raw mut zero);
        }
        cur = cur.offset(1);
    }
}
#[inline]
unsafe extern "C" fn phpdbg_add_empty_array(
    mut ht: *mut HashTable,
    mut name: *mut zend_string,
) -> *mut HashTable {
    let mut ht_zv: *mut zval = zend_hash_find(ht, name as *mut zend_string) as *mut zval;
    if php_zend_type_core::ptr_is_absent(ht_zv.is_null()) {
        let mut zv: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut zv;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        ht_zv = zend_hash_add_new(ht, name as *mut zend_string, &raw mut zv)
            as *mut zval;
    }
    return (*ht_zv).value.arr as *mut HashTable;
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_get_executable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut option_buffer: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut by_function: bool = false_0 != 0;
    let mut by_opcode: bool = false_0 != 0;
    let mut insert_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut files: *mut HashTable = &raw mut phpdbg_globals.file_sources;
    let mut files_tmp: HashTable = _zend_array {
        gc: _zend_refcounted_h {
            refcount: 0,
            u: C2RustUnnamed_5 { type_info: 0 },
        },
        u: C2RustUnnamed_6 {
            v: C2RustUnnamed_7 {
                flags: 0,
                _unused: 0,
                nIteratorsCount: 0,
                _unused2: 0,
            },
        },
        nTableMask: 0,
        c2rust_unnamed: C2RustUnnamed_4 {
            arHash: ::core::ptr::null::<uint32_t>() as *mut uint32_t,
        },
        nNumUsed: 0,
        nNumOfElements: 0,
        nTableSize: 0,
        nInternalPointer: 0,
        nNextFreeElement: 0,
        pDestructor: None,
    };
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|h\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            option_buffer = zend_hash_str_find(
                options,
                b"functions\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(option_buffer.is_null())
        }
    {
        by_function = zend_is_true(option_buffer);
    }
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            option_buffer = zend_hash_str_find(
                options,
                b"opcodes\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(option_buffer.is_null())
        }
    {
        if by_function {
            by_opcode = zend_is_true(option_buffer);
        }
    }
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            option_buffer = zend_hash_str_find(
                options,
                b"files\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(option_buffer.is_null())
        }
    {
        if (zval_get_type(option_buffer) as ::core::ffi::c_int
            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            option_buffer = &raw mut (*(*option_buffer).value.ref_0).val as *mut zval;
        }
        if zval_get_type(option_buffer) as ::core::ffi::c_int == IS_ARRAY
            && zend_hash_num_elements((*option_buffer).value.arr) > 0 as uint32_t
        {
            let mut filename: *mut zval = ::core::ptr::null_mut::<zval>();
            files = &raw mut files_tmp;
            _zend_hash_init(files, 0 as uint32_t, None, 0 as ::core::ffi::c_int != 0);
            let mut __ht: *const HashTable = (*option_buffer).value.arr;
            let mut _count: uint32_t = (*__ht).nNumUsed;
            let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                .wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                        .wrapping_mul(
                            (::core::mem::size_of::<Bucket>() as size_t)
                                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                .wrapping_div(HASH_FLAG_PACKED as size_t),
                        ),
                );
            let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
            while php_zend_type_core::value_is_positive(_count) {
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    filename = _z;
                    zend_hash_add_empty_element(
                        files,
                        zval_get_string(filename as *mut zval) as *mut zend_string,
                    );
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
        } else {
            zend_gc_addref(&raw mut (*files).gc);
        }
    } else {
        zend_gc_addref(&raw mut (*files).gc);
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
    let mut __ht_0: *const HashTable = executor_globals.function_table;
    let mut _p: *mut Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht_0)
        .c2rust_unnamed
        .arData
        .offset((*__ht_0).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z_0: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_0 = (*_z_0).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            name = (*_p).key as *mut zend_string;
            func = (*_z_0).value.ptr as *mut zend_function;
            if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
                if zend_hash_exists(
                    files,
                    (*func).op_array.filename as *mut zend_string,
                ) {
                    insert_ht = phpdbg_add_empty_array(
                        (*return_value).value.arr as *mut HashTable,
                        (*func).op_array.filename,
                    );
                    if by_function {
                        insert_ht = phpdbg_add_empty_array(insert_ht, name);
                    }
                    phpdbg_oplog_fill_executable(
                        &raw mut (*func).op_array,
                        insert_ht,
                        by_opcode,
                    );
                }
            }
        }
        _p = _p.offset(1);
    }
    let mut __ht_1: *const HashTable = executor_globals.class_table;
    let mut _p_0: *mut Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_0: *const Bucket = (*__ht_1)
        .c2rust_unnamed
        .arData
        .offset((*__ht_1).nNumUsed as isize);
    while _p_0 != _end_0 as *mut Bucket {
        let mut _z_1: *mut zval = &raw mut (*_p_0).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_1 = (*_z_1).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            name = (*_p_0).key as *mut zend_string;
            ce = (*_z_1).value.ptr as *mut zend_class_entry;
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_USER_CLASS {
                if zend_hash_exists(
                    files,
                    (*ce).info.user.filename as *mut zend_string,
                ) {
                    let mut __ht_2: *const HashTable = &raw mut (*ce).function_table;
                    let mut _p_1: *mut Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_1: *const Bucket = (*__ht_2)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_2).nNumUsed as isize);
                    while _p_1 != _end_1 as *mut Bucket {
                        let mut _z_2: *mut zval = &raw mut (*_p_1).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_2 = (*_z_2).value.zv as *mut zval;
                        }
                        if !((zval_get_type(_z_2) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            func = (*_z_2).value.ptr as *mut zend_function;
                            if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION
                                && zend_hash_exists(
                                    files,
                                    (*func).op_array.filename as *mut zend_string,
                                ) as ::core::ffi::c_int != 0
                            {
                                insert_ht = phpdbg_add_empty_array(
                                    (*return_value).value.arr as *mut HashTable,
                                    (*func).op_array.filename,
                                );
                                if by_function {
                                    let mut fn_name: *mut zend_string = zend_strpprintf(
                                        (*name)
                                            .len
                                            .wrapping_add((*(*func).op_array.function_name).len)
                                            .wrapping_add(2 as size_t),
                                        b"%.*s::%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                                        (*name).len as ::core::ffi::c_int,
                                        &raw mut (*name).val as *mut ::core::ffi::c_char,
                                        (*(*func).op_array.function_name).len as ::core::ffi::c_int,
                                        &raw mut (*(*func).op_array.function_name).val
                                            as *mut ::core::ffi::c_char,
                                    );
                                    insert_ht = phpdbg_add_empty_array(insert_ht, fn_name);
                                    zend_string_release(fn_name as *mut zend_string);
                                }
                                phpdbg_oplog_fill_executable(
                                    &raw mut (*func).op_array,
                                    insert_ht,
                                    by_opcode,
                                );
                            }
                        }
                        _p_1 = _p_1.offset(1);
                    }
                }
            }
        }
        _p_0 = _p_0.offset(1);
    }
    let mut __ht_3: *const HashTable = files;
    let mut _p_2: *mut Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_2: *const Bucket = (*__ht_3)
        .c2rust_unnamed
        .arData
        .offset((*__ht_3).nNumUsed as isize);
    while _p_2 != _end_2 as *mut Bucket {
        let mut _z_3: *mut zval = &raw mut (*_p_2).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_3 = (*_z_3).value.zv as *mut zval;
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            name = (*_p_2).key as *mut zend_string;
            let mut source: *mut phpdbg_file_source = zend_hash_find_ptr(
                &raw mut phpdbg_globals.file_sources,
                name as *mut zend_string,
            ) as *mut phpdbg_file_source;
            if php_zend_type_core::ptr_is_present(source.is_null()) {
                phpdbg_oplog_fill_executable(
                    &raw mut (*source).op_array,
                    phpdbg_add_empty_array(
                        (*return_value).value.arr as *mut HashTable,
                        (*source).op_array.filename,
                    ),
                    by_opcode,
                );
            }
        }
        _p_2 = _p_2.offset(1);
    }
    if zend_gc_delref(&raw mut (*files).gc) == 0 {
        zend_hash_destroy(files);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_phpdbg_end_oplog(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut cur: *mut phpdbg_oplog_entry = ::core::ptr::null_mut::<phpdbg_oplog_entry>();
    let mut prev: *mut phpdbg_oplog_list = ::core::ptr::null_mut::<phpdbg_oplog_list>();
    let mut options: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut option_buffer: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut by_function: bool = false_0 != 0;
    let mut by_opcode: bool = false_0 != 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|h\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut options,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(phpdbg_globals.oplog_list.is_null()) {
        zend_error(
            E_WARNING,
            b"Cannot end an oplog without starting it\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    cur = (*phpdbg_globals.oplog_list).start.next;
    prev = (*phpdbg_globals.oplog_list).prev;
    _efree(phpdbg_globals.oplog_list as *mut ::core::ffi::c_void);
    phpdbg_globals.oplog_list = prev;
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            option_buffer = zend_hash_str_find(
                options,
                b"functions\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(option_buffer.is_null())
        }
    {
        by_function = zend_is_true(option_buffer);
    }
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            option_buffer = zend_hash_str_find(
                options,
                b"opcodes\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            php_zend_type_core::ptr_is_present(option_buffer.is_null())
        }
    {
        if by_function {
            by_opcode = zend_is_true(option_buffer);
        }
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
    let mut last_file: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut file_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut last_function: *mut zend_string = !(0 as ::core::ffi::c_int as uintptr_t)
        as *mut ::core::ffi::c_void as *mut zend_string;
    let mut last_scope: *mut zend_class_entry = ::core::ptr::null_mut::<
        zend_class_entry,
    >();
    let mut insert_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut insert_idx: zend_long = 0;
    let mut current_block_62: u64;
    loop {
        let mut zero: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_0: *mut zval = &raw mut zero;
        (*__z_0).value.lval = 0 as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        if (*cur).filename != last_file {
            last_file = (*cur).filename;
            insert_ht = phpdbg_add_empty_array(
                (*return_value).value.arr as *mut HashTable,
                last_file,
            );
            file_ht = insert_ht;
        }
        if by_function {
            if php_zend_type_core::ptr_is_absent((*cur).function_name.is_null()) {
                if php_zend_type_core::ptr_is_present(last_function.is_null()) {
                    insert_ht = file_ht;
                }
                last_function = ::core::ptr::null_mut::<zend_string>();
            } else if (*cur).function_name != last_function || (*cur).scope != last_scope
            {
                let mut fn_name: *mut zend_string = ::core::ptr::null_mut::<
                    zend_string,
                >();
                last_function = (*cur).function_name;
                last_scope = (*cur).scope;
                if php_zend_type_core::ptr_is_absent(last_scope.is_null()) {
                    fn_name = zend_string_copy(last_function as *mut zend_string)
                        as *mut zend_string;
                } else {
                    fn_name = zend_strpprintf(
                        (*last_function)
                            .len
                            .wrapping_add((*(*last_scope).name).len)
                            .wrapping_add(2 as size_t),
                        b"%.*s::%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*last_scope).name).len as ::core::ffi::c_int,
                        &raw mut (*(*last_scope).name).val as *mut ::core::ffi::c_char,
                        (*last_function).len as ::core::ffi::c_int,
                        &raw mut (*last_function).val as *mut ::core::ffi::c_char,
                    );
                }
                insert_ht = phpdbg_add_empty_array(
                    (*return_value).value.arr as *mut HashTable,
                    fn_name,
                );
                zend_string_release(fn_name as *mut zend_string);
            }
        }
        if by_opcode {
            insert_idx = (*cur).op.offset_from((*cur).opcodes) as ::core::ffi::c_long
                as zend_long;
            current_block_62 = 13281731871476506071;
        } else if phpdbg_is_ignored_opcode((*(*cur).op).opcode) {
            current_block_62 = 7172762164747879670;
        } else {
            insert_idx = (*(*cur).op).lineno as zend_long;
            current_block_62 = 13281731871476506071;
        }
        match current_block_62 {
            13281731871476506071 => {
                let mut num: *mut zval = zend_hash_index_find(
                    insert_ht,
                    insert_idx as zend_ulong,
                ) as *mut zval;
                if php_zend_type_core::ptr_is_absent(num.is_null()) {
                    num = zend_hash_index_add_new(
                        insert_ht,
                        insert_idx as zend_ulong,
                        &raw mut zero,
                    ) as *mut zval;
                }
                (*num).value.lval += 1;
            }
            _ => {}
        }
        cur = (*cur).next;
        if php_zend_type_core::ptr_is_absent(cur.is_null()) {
            break;
        }
    }
    if php_zend_type_core::ptr_is_absent(prev.is_null()) {
        zend_arena_destroy(phpdbg_globals.oplog_arena);
    }
}
static mut sapi_phpdbg_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: PHPDBG_NAME.as_ptr(),
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_phpdbg
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_phpdbg
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: Some(
            zm_activate_phpdbg
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_shutdown_func: Some(
            zm_deactivate_phpdbg
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: None,
        version: PHPDBG_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL_1,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: Some(
            zm_post_zend_deactivate_phpdbg as unsafe extern "C" fn() -> zend_result,
        ),
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_1,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[inline]
unsafe extern "C" fn php_sapi_phpdbg_module_startup(
    mut module: *mut sapi_module_struct,
) -> ::core::ffi::c_int {
    if php_module_startup(module, &raw mut sapi_phpdbg_module_entry)
        as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    phpdbg_booted = 1 as ::core::ffi::c_int != 0;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sapi_phpdbg_read_cookies() -> *mut ::core::ffi::c_char {
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn php_sapi_phpdbg_header_handler(
    mut h: *mut sapi_header_struct,
    mut op: sapi_header_op_enum,
    mut s: *mut sapi_headers_struct,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sapi_phpdbg_send_headers(
    mut sapi_headers: *mut sapi_headers_struct,
) -> ::core::ffi::c_int {
    return SAPI_HEADER_SENT_SUCCESSFULLY;
}
unsafe extern "C" fn php_sapi_phpdbg_send_header(
    mut sapi_header: *mut sapi_header_struct,
    mut server_context: *mut ::core::ffi::c_void,
) {}
unsafe extern "C" fn php_sapi_phpdbg_log_message(
    mut message: *const ::core::ffi::c_char,
    mut syslog_type_int: ::core::ffi::c_int,
) {
    if phpdbg_booted {
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IN_EVAL) {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                message,
            );
            return;
        }
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            message,
        );
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_PREVENT_INTERACTIVE)
        {
            return;
        }
        if php_zend_type_core::flags_any_set(core_globals.last_error_type, E_FATAL_ERRORS) {
            let mut file_char: *const ::core::ffi::c_char = zend_get_executed_filename();
            let mut file: *mut zend_string = zend_string_init(
                file_char,
                strlen(file_char),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            phpdbg_list_file(
                file,
                3 as uint32_t,
                zend_get_executed_lineno().wrapping_sub(1 as uint32_t)
                    as ::core::ffi::c_int,
                zend_get_executed_lineno(),
            );
            zend_string_release(file as *mut zend_string);
            if !phpdbg_fully_started {
                return;
            }
            loop {
                match phpdbg_interactive(
                    1 as ::core::ffi::c_int != 0,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ) {
                    PHPDBG_LEAVE | PHPDBG_FINISH | PHPDBG_UNTIL | PHPDBG_NEXT => return,
                    _ => {}
                }
                if !(php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING))
                {
                    break;
                }
            }
        }
    } else {
        fprintf(stdout, b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, message);
    };
}
unsafe extern "C" fn php_sapi_phpdbg_activate() -> ::core::ffi::c_int {
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sapi_phpdbg_deactivate() -> ::core::ffi::c_int {
    zend_hash_destroy(&raw mut phpdbg_globals.file_sources);
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_FILE as isize)
            as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_PENDING as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_SYM as isize)
            as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FUNCTION_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_FILE_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPLINE as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_OPCODE as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable)
            .offset(PHPDBG_BREAK_METHOD as isize) as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_COND as isize)
            as *mut HashTable,
    );
    zend_hash_destroy(
        (&raw mut phpdbg_globals.bp as *mut HashTable).offset(PHPDBG_BREAK_MAP as isize)
            as *mut HashTable,
    );
    zend_hash_destroy(&raw mut phpdbg_globals.seek);
    if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
        destroy_op_array(phpdbg_globals.ops);
        _efree(phpdbg_globals.ops as *mut ::core::ffi::c_void);
        phpdbg_globals.ops = ::core::ptr::null_mut::<zend_op_array>();
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_sapi_phpdbg_register_vars(mut track_vars_array: *mut zval) {
    let mut len: size_t = 0;
    let mut docroot: *mut ::core::ffi::c_char = b"\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    php_import_environment_variables
        .expect("non-null function pointer")(track_vars_array as *mut zval);
    if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
        len = phpdbg_globals.exec_len;
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut phpdbg_globals.exec,
            phpdbg_globals.exec_len,
            &raw mut len,
        ) != 0
        {
            php_register_variable(
                b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_globals.exec,
                track_vars_array as *mut zval,
            );
        }
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut phpdbg_globals.exec,
            phpdbg_globals.exec_len,
            &raw mut len,
        ) != 0
        {
            php_register_variable(
                b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_globals.exec,
                track_vars_array as *mut zval,
            );
        }
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut phpdbg_globals.exec,
            phpdbg_globals.exec_len,
            &raw mut len,
        ) != 0
        {
            php_register_variable(
                b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_globals.exec,
                track_vars_array as *mut zval,
            );
        }
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"PATH_TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut phpdbg_globals.exec,
            phpdbg_globals.exec_len,
            &raw mut len,
        ) != 0
        {
            php_register_variable(
                b"PATH_TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_globals.exec,
                track_vars_array as *mut zval,
            );
        }
    }
    len = 0 as size_t;
    if sapi_module
        .input_filter
        .expect(
            "non-null function pointer",
        )(
        PARSE_SERVER,
        b"DOCUMENT_ROOT\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut docroot,
        len,
        &raw mut len,
    ) != 0
    {
        php_register_variable(
            b"DOCUMENT_ROOT\0" as *const u8 as *const ::core::ffi::c_char,
            docroot,
            track_vars_array as *mut zval,
        );
    }
}
#[inline]
unsafe extern "C" fn php_sapi_phpdbg_ub_write(
    mut message: *const ::core::ffi::c_char,
    mut length: size_t,
) -> size_t {
    return phpdbg_process_print(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        P_STDOUT as ::core::ffi::c_int,
        message,
        length as ::core::ffi::c_int,
    ) as size_t;
}
unsafe extern "C" fn phpdbg_stdiop_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0
        as *mut php_stdio_stream_data;
    if (*data).fd >= 0 as ::core::ffi::c_int {
        let mut stat_0: [stat; 3] = [stat {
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
        }; 3];
        memset(
            &raw mut stat_0 as *mut stat as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[stat; 3]>() as size_t,
        );
        let mut stat_stderr: ::core::ffi::c_int = fstat(
            fileno(stderr),
            (&raw mut stat_0 as *mut stat).offset(2 as ::core::ffi::c_int as isize)
                as *mut stat,
        );
        let mut stat_stdout: ::core::ffi::c_int = fstat(
            fileno(stdout),
            (&raw mut stat_0 as *mut stat).offset(0 as ::core::ffi::c_int as isize)
                as *mut stat,
        );
        let mut stat_datafd: ::core::ffi::c_int = fstat(
            (*data).fd,
            (&raw mut stat_0 as *mut stat).offset(1 as ::core::ffi::c_int as isize)
                as *mut stat,
        );
        if !(stat_stderr < 0 as ::core::ffi::c_int
            && stat_stdout < 0 as ::core::ffi::c_int
            || stat_datafd < 0 as ::core::ffi::c_int)
        {
            if stat_0[0 as ::core::ffi::c_int as usize].st_dev
                == stat_0[1 as ::core::ffi::c_int as usize].st_dev
                && stat_0[0 as ::core::ffi::c_int as usize].st_ino
                    == stat_0[1 as ::core::ffi::c_int as usize].st_ino
            {
                phpdbg_print(
                    P_STDOUT as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                    count as ::core::ffi::c_int,
                    buf,
                );
                return count as ssize_t;
            }
            if stat_0[2 as ::core::ffi::c_int as usize].st_dev
                == stat_0[1 as ::core::ffi::c_int as usize].st_dev
                && stat_0[2 as ::core::ffi::c_int as usize].st_ino
                    == stat_0[1 as ::core::ffi::c_int as usize].st_ino
            {
                phpdbg_print(
                    P_STDERR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                    count as ::core::ffi::c_int,
                    buf,
                );
                return count as ssize_t;
            }
        }
    }
    return phpdbg_globals
        .php_stdiop_write
        .expect("non-null function pointer")(stream, buf, count);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_register_file_handles() {
    let mut zin: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zout: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zerr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut s_in: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut s_out: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut s_err: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut sc_in: *mut php_stream_context = ::core::ptr::null_mut::<
        php_stream_context,
    >();
    let mut sc_out: *mut php_stream_context = ::core::ptr::null_mut::<
        php_stream_context,
    >();
    let mut sc_err: *mut php_stream_context = ::core::ptr::null_mut::<
        php_stream_context,
    >();
    let mut ic: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut oc: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    let mut ec: zend_constant = _zend_constant {
        value: _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        },
        name: ::core::ptr::null_mut::<zend_string>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        attributes: ::core::ptr::null_mut::<HashTable>(),
    };
    s_in = _php_stream_open_wrapper_ex(
        b"php://stdin\0" as *const u8 as *const ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        sc_in,
    );
    s_out = _php_stream_open_wrapper_ex(
        b"php://stdout\0" as *const u8 as *const ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        sc_out,
    );
    s_err = _php_stream_open_wrapper_ex(
        b"php://stderr\0" as *const u8 as *const ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        sc_err,
    );
    if php_zend_type_core::ptr_is_absent(s_in.is_null()) || php_zend_type_core::ptr_is_absent(s_out.is_null()) || php_zend_type_core::ptr_is_absent(s_err.is_null()) {
        if php_zend_type_core::ptr_is_present(s_in.is_null()) {
            _php_stream_free(s_in, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(s_out.is_null()) {
            _php_stream_free(s_out, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(s_err.is_null()) {
            _php_stream_free(s_err, PHP_STREAM_FREE_CLOSE);
        }
        return;
    }
    let mut __z: *mut zval = &raw mut zin;
    (*__z).value.res = (*s_in).res;
    (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*s_in).set___exposed(1 as uint16_t as uint16_t);
    let mut __z_0: *mut zval = &raw mut zout;
    (*__z_0).value.res = (*s_out).res;
    (*__z_0).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*s_out).set___exposed(1 as uint16_t as uint16_t);
    let mut __z_1: *mut zval = &raw mut zerr;
    (*__z_1).value.res = (*s_err).res;
    (*__z_1).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*s_err).set___exposed(1 as uint16_t as uint16_t);
    ic.value = zin as zval;
    ic.value.u2.constant_flags = 0 as uint32_t;
    ic.name = zend_string_init(
        b"STDIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_hash_del(executor_globals.zend_constants, ic.name as *mut zend_string);
    zend_register_constant(&raw mut ic);
    oc.value = zout as zval;
    oc.value.u2.constant_flags = 0 as uint32_t;
    oc.name = zend_string_init(
        b"STDOUT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_hash_del(executor_globals.zend_constants, oc.name as *mut zend_string);
    zend_register_constant(&raw mut oc);
    ec.value = zerr as zval;
    ec.value.u2.constant_flags = 0 as uint32_t;
    ec.name = zend_string_init(
        b"STDERR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    zend_hash_del(executor_globals.zend_constants, ec.name as *mut zend_string);
    zend_register_constant(&raw mut ec);
}
static mut phpdbg_sapi_module: sapi_module_struct = unsafe {
    _sapi_module_struct {
        name: b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        pretty_name: b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        startup: Some(
            php_sapi_phpdbg_module_startup
                as unsafe extern "C" fn(*mut sapi_module_struct) -> ::core::ffi::c_int,
        ),
        shutdown: Some(
            php_module_shutdown_wrapper
                as unsafe extern "C" fn(*mut sapi_module_struct) -> ::core::ffi::c_int,
        ),
        activate: Some(
            php_sapi_phpdbg_activate as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        deactivate: Some(
            php_sapi_phpdbg_deactivate as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        ub_write: Some(
            php_sapi_phpdbg_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ),
        flush: None,
        get_stat: None,
        getenv: None,
        sapi_error: Some(
            zend_error
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        header_handler: Some(
            php_sapi_phpdbg_header_handler
                as unsafe extern "C" fn(
                    *mut sapi_header_struct,
                    sapi_header_op_enum,
                    *mut sapi_headers_struct,
                ) -> ::core::ffi::c_int,
        ),
        send_headers: Some(
            php_sapi_phpdbg_send_headers
                as unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
        ),
        send_header: Some(
            php_sapi_phpdbg_send_header
                as unsafe extern "C" fn(
                    *mut sapi_header_struct,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        read_post: None,
        read_cookies: Some(
            php_sapi_phpdbg_read_cookies
                as unsafe extern "C" fn() -> *mut ::core::ffi::c_char,
        ),
        register_server_variables: Some(
            php_sapi_phpdbg_register_vars as unsafe extern "C" fn(*mut zval) -> (),
        ),
        log_message: Some(
            php_sapi_phpdbg_log_message
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        get_request_time: None,
        terminate_process: None,
        php_ini_path_override: ::core::ptr::null::<::core::ffi::c_char>()
            as *mut ::core::ffi::c_char,
        default_post_reader: None,
        treat_data: None,
        executable_location: ::core::ptr::null::<::core::ffi::c_char>()
            as *mut ::core::ffi::c_char,
        php_ini_ignore: 0 as ::core::ffi::c_int,
        php_ini_ignore_cwd: 0 as ::core::ffi::c_int,
        get_fd: None,
        force_http_10: None,
        get_target_uid: None,
        get_target_gid: None,
        input_filter: None,
        ini_defaults: None,
        phpinfo_as_text: 0 as ::core::ffi::c_int,
        ini_entries: ::core::ptr::null::<::core::ffi::c_char>(),
        additional_functions: ::core::ptr::null::<zend_function_entry>(),
        input_filter_init: None,
        pre_request_init: None,
    }
};
static mut OPTIONS: [opt_struct; 19] = [
    _opt_struct {
        opt_char: 'c' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"ini path override\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'd' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"define ini entry on command line\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'n' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"no php.ini\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'z' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"load zend_extension\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'q' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"no banner\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'v' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"disable quietness\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'b' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"boring colours\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'i' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"specify init\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'I' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"ignore init\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'O' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"opline log\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'r' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"run\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'e' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"generate ext_stmt opcodes\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'E' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"step-through-eval\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 's' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"script from stdin\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'S' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"sapi-name\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'p' as i32 as ::core::ffi::c_char,
        need_param: 2 as ::core::ffi::c_int,
        opt_name: b"show opcodes\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'h' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"help\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'V' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: '-' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    },
];
#[no_mangle]
pub static mut phpdbg_ini_hardcoded: [::core::ffi::c_char; 139] = unsafe {
    ::core::mem::transmute::<
        [u8; 139],
        [::core::ffi::c_char; 139],
    >(
        *b"html_errors=Off\nimplicit_flush=On\ndisplay_errors=Off\nlog_errors=On\nmax_execution_time=0\nmax_input_time=-1\nerror_log=\noutput_buffering=off\n\0",
    )
};
unsafe extern "C" fn phpdbg_welcome(mut cleaning: bool) {
    if !cleaning {
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Welcome to phpdbg, the interactive PHP debugger, v%s\0" as *const u8
                as *const ::core::ffi::c_char,
            PHPDBG_VERSION.as_ptr(),
        );
        phpdbg_print(
            P_WRITELN as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"To get help using phpdbg type \"help\" and press enter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        phpdbg_print(
            P_NOTICE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Please report bugs to <%s>\0" as *const u8 as *const ::core::ffi::c_char,
            PHPDBG_ISSUES.as_ptr(),
        );
    } else if phpdbg_startup_run == 0 as ::core::ffi::c_int {
        phpdbg_print(
            P_WRITE as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Classes              %d\nFunctions            %d\nConstants            %d\nIncludes             %d\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            zend_hash_num_elements(executor_globals.class_table),
            zend_hash_num_elements(executor_globals.function_table),
            zend_hash_num_elements(executor_globals.zend_constants),
            zend_hash_num_elements(&raw mut executor_globals.included_files),
        );
    }
}
#[inline]
unsafe extern "C" fn phpdbg_sigint_handler(mut signo: ::core::ffi::c_int) {
    if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_INTERACTIVE) {
        if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_SIGNALED) {
            let mut mem: [::core::ffi::c_char; 4194305] = [0; 4194305];
            phpdbg_set_sigsafe_mem(&raw mut mem as *mut ::core::ffi::c_char);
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
                phpdbg_force_interruption();
            }
            executor_globals.bailout = __orig_bailout;
            phpdbg_clear_sigsafe_mem();
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                & !PHPDBG_IS_SIGNALED) as uint64_t;
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING)
            {
                _zend_bailout(
                    b"/home/hatch/workspace/php-src/sapi/phpdbg/phpdbg.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1039 as uint32_t,
                );
            }
        } else {
            phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                | PHPDBG_IS_SIGNALED) as uint64_t;
            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_PREVENT_INTERACTIVE)
            {
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    | PHPDBG_HAS_PAGINATION) as uint64_t;
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    & !PHPDBG_PREVENT_INTERACTIVE) as uint64_t;
            }
        }
    }
}
unsafe extern "C" fn phpdbg_signal_handler(
    mut sig: ::core::ffi::c_int,
    mut info: *mut siginfo_t,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut is_handled: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    match sig {
        SIGBUS | SIGSEGV => {
            is_handled = phpdbg_watchpoint_segfault_handler(info, context)
                as ::core::ffi::c_int;
            if is_handled == FAILURE as ::core::ffi::c_int {
                if php_zend_type_core::ptr_is_present(phpdbg_globals.sigsegv_bailout.is_null()) {
                    siglongjmp(
                        &raw mut *phpdbg_globals.sigsegv_bailout as *mut __jmp_buf_tag,
                        FAILURE as ::core::ffi::c_int,
                    );
                }
                zend_sigaction(
                    sig,
                    &raw mut phpdbg_globals.old_sigsegv_signal,
                    ::core::ptr::null_mut::<sigaction>(),
                );
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn phpdbg_sighup_handler(mut sig: ::core::ffi::c_int) -> ! {
    exit(0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_malloc_wrapper(
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_mm_alloc(zend_mm_get_heap(), size);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_free_wrapper(mut p: *mut ::core::ffi::c_void) {
    let mut heap: *mut zend_mm_heap = zend_mm_get_heap();
    if !((heap == p as *mut zend_mm_heap) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0)
    {
        phpdbg_watch_efree(p);
        _zend_mm_free(heap, p);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_realloc_wrapper(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return _zend_mm_realloc(zend_mm_get_heap(), ptr, size);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stream_url_wrap_php(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    if strncasecmp(
        path,
        b"php://\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
    ) == 0
    {
        path = path.offset(6 as ::core::ffi::c_int as isize);
    }
    if strncasecmp(
        path,
        b"stdin\0" as *const u8 as *const ::core::ffi::c_char,
        6 as size_t,
    ) == 0 && php_zend_type_core::ptr_is_present(phpdbg_globals.stdin_file.is_null())
    {
        let mut stream: *mut php_stream = _php_stream_fopen_from_fd(
            dup(fileno(phpdbg_globals.stdin_file)),
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
            false_0 != 0,
        );
        return stream;
    }
    return (*(*phpdbg_globals.orig_url_wrap_php).wops)
        .stream_opener
        .expect(
            "non-null function pointer",
        )(wrapper, path, mode, options, opened_path, context);
}
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut phpdbg: *mut sapi_module_struct = &raw mut phpdbg_sapi_module;
    let mut sapi_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ini_builder: php_ini_builder = php_ini_builder {
        value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        length: 0,
    };
    let mut zend_extensions_list: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut zend_extensions_len: size_t = 0 as size_t;
    let mut ini_ignore: bool = false;
    let mut ini_override: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut exec: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut first_command: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut init_file: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut init_file_len: size_t = 0;
    let mut init_file_default: bool = false;
    let mut flags: uint64_t = 0;
    let mut php_optarg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut php_optind: ::core::ffi::c_int = 0;
    let mut opt: ::core::ffi::c_int = 0;
    let mut show_banner: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut cleaning: ::core::ffi::c_long = -(1 as ::core::ffi::c_int)
        as ::core::ffi::c_long;
    let mut quit_immediately: bool = 0 as ::core::ffi::c_int != 0;
    let mut settings: *mut zend_phpdbg_globals = ::core::ptr::null_mut::<
        zend_phpdbg_globals,
    >();
    let mut bp_tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut print_opline_func: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ext_stmt: bool = 0 as ::core::ffi::c_int != 0;
    let mut is_exit: bool = false;
    let mut exit_status: ::core::ffi::c_int = 0;
    let mut read_from_stdin: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut backup_phpdbg_compile: *mut zend_string = ::core::ptr::null_mut::<
        zend_string,
    >();
    let mut show_help: bool = 0 as ::core::ffi::c_int != 0;
    let mut show_version: bool = 0 as ::core::ffi::c_int != 0;
    let mut _malloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void> = None;
    let mut _free: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()> = None;
    let mut _realloc: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
        ) -> *mut ::core::ffi::c_void,
    > = None;
    let mut wrapper: php_stream_wrapper = _php_stream_wrapper {
        wops: ::core::ptr::null::<php_stream_wrapper_ops>(),
        abstract_0: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        is_url: 0,
    };
    let mut wops: php_stream_wrapper_ops = _php_stream_wrapper_ops {
        stream_opener: None,
        stream_closer: None,
        stream_stat: None,
        url_stat: None,
        dir_opener: None,
        label: ::core::ptr::null::<::core::ffi::c_char>(),
        unlink: None,
        rename: None,
        stream_mkdir: None,
        stream_rmdir: None,
        stream_metadata: None,
    };
    let mut signal_struct: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_26 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    signal_struct.__sigaction_handler.sa_sigaction = Some(
        phpdbg_signal_handler
            as unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut siginfo_t,
                *mut ::core::ffi::c_void,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut siginfo_t,
                *mut ::core::ffi::c_void,
            ) -> (),
        >;
    signal_struct.sa_flags = SA_SIGINFO | SA_NODEFER;
    loop {
        zend_signal_startup();
        php_ini_builder_init(&raw mut ini_builder);
        ini_ignore = 0 as ::core::ffi::c_int != 0;
        ini_override = ::core::ptr::null_mut::<::core::ffi::c_char>();
        init_file = ::core::ptr::null_mut::<::core::ffi::c_char>();
        init_file_len = 0 as size_t;
        init_file_default = 1 as ::core::ffi::c_int != 0;
        flags = PHPDBG_DEFAULT_FLAGS as uint64_t;
        is_exit = 0 as ::core::ffi::c_int != 0;
        php_optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        php_optind = 1 as ::core::ffi::c_int;
        opt = 0 as ::core::ffi::c_int;
        sapi_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
        exit_status = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(settings.is_null()) {
            exec = (*settings).exec;
        }
        loop {
            opt = php_getopt(
                argc,
                argv,
                &raw const OPTIONS as *const opt_struct,
                &raw mut php_optarg,
                &raw mut php_optind,
                0 as ::core::ffi::c_int,
                2 as ::core::ffi::c_int,
            );
            if !(opt != -(1 as ::core::ffi::c_int)) {
                break;
            }
            match opt {
                114 => {
                    if php_zend_type_core::ptr_is_absent(settings.is_null()) {
                        phpdbg_startup_run += 1;
                    }
                }
                110 => {
                    ini_ignore = 1 as ::core::ffi::c_int != 0;
                }
                99 => {
                    if php_zend_type_core::ptr_is_present(ini_override.is_null()) {
                        free(ini_override as *mut ::core::ffi::c_void);
                    }
                    ini_override = strdup(php_optarg);
                }
                100 => {
                    php_ini_builder_define(&raw mut ini_builder, php_optarg);
                }
                122 => {
                    zend_extensions_len = zend_extensions_len.wrapping_add(1);
                    if php_zend_type_core::ptr_is_present(zend_extensions_list.is_null()) {
                        zend_extensions_list = realloc(
                            zend_extensions_list as *mut ::core::ffi::c_void,
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>()
                                as size_t)
                                .wrapping_mul(zend_extensions_len),
                        ) as *mut *mut ::core::ffi::c_char;
                    } else {
                        zend_extensions_list = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>()
                                as size_t)
                                .wrapping_mul(zend_extensions_len),
                        ) as *mut *mut ::core::ffi::c_char;
                    }
                    let ref mut fresh0 = *zend_extensions_list
                        .offset(zend_extensions_len.wrapping_sub(1 as size_t) as isize);
                    *fresh0 = strdup(php_optarg);
                }
                115 => {
                    if php_zend_type_core::ptr_is_absent(settings.is_null()) {
                        read_from_stdin = strdup(php_optarg);
                    }
                }
                83 => {
                    sapi_name = strdup(php_optarg);
                }
                73 => {
                    init_file_default = 0 as ::core::ffi::c_int != 0;
                }
                105 => {
                    if php_zend_type_core::ptr_is_present(init_file.is_null()) {
                        free(init_file as *mut ::core::ffi::c_void);
                        init_file = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    }
                    init_file_len = strlen(php_optarg);
                    if php_zend_type_core::value_is_nonzero(init_file_len) {
                        init_file = strdup(php_optarg);
                    }
                }
                118 => {
                    flags = (flags as ::core::ffi::c_ulonglong & !PHPDBG_IS_QUIET)
                        as uint64_t;
                }
                101 => {
                    ext_stmt = 1 as ::core::ffi::c_int != 0;
                }
                69 => {
                    flags = (flags as ::core::ffi::c_ulonglong | PHPDBG_IS_STEPONEVAL)
                        as uint64_t;
                }
                98 => {
                    flags = (flags as ::core::ffi::c_ulonglong & !PHPDBG_IS_COLOURED)
                        as uint64_t;
                }
                113 => {
                    show_banner = 0 as ::core::ffi::c_int;
                }
                112 => {
                    print_opline_func = php_optarg;
                    show_banner = 0 as ::core::ffi::c_int;
                    settings = 0x1 as ::core::ffi::c_int as *mut ::core::ffi::c_void
                        as *mut zend_phpdbg_globals;
                }
                104 => {
                    show_help = 1 as ::core::ffi::c_int != 0;
                }
                86 => {
                    show_version = 1 as ::core::ffi::c_int != 0;
                }
                _ => {}
            }
            php_optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        ::core::ptr::write_volatile(
            &mut quit_immediately as *mut bool,
            phpdbg_startup_run > 1 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_absent(read_from_stdin.is_null()) && argc > php_optind {
            if php_zend_type_core::ptr_is_absent(exec.is_null()) && strlen(*argv.offset(php_optind as isize)) != 0 {
                exec = strdup(*argv.offset(php_optind as isize));
            }
            php_optind += 1;
        }
        if php_zend_type_core::ptr_is_present(sapi_name.is_null()) {
            (*phpdbg).name = sapi_name;
        }
        (*phpdbg).ini_defaults = None;
        (*phpdbg).phpinfo_as_text = 1 as ::core::ffi::c_int;
        (*phpdbg).php_ini_ignore_cwd = 1 as ::core::ffi::c_int;
        sapi_startup(phpdbg);
        (*phpdbg).executable_location = *argv.offset(0 as ::core::ffi::c_int as isize);
        (*phpdbg).phpinfo_as_text = 1 as ::core::ffi::c_int;
        (*phpdbg).php_ini_ignore = ini_ignore as ::core::ffi::c_int;
        (*phpdbg).php_ini_path_override = ini_override;
        php_ini_builder_prepend(
            &raw mut ini_builder,
            &raw const phpdbg_ini_hardcoded as *const ::core::ffi::c_char,
            strlen(&raw const phpdbg_ini_hardcoded as *const ::core::ffi::c_char),
        );
        if php_zend_type_core::value_is_nonzero(zend_extensions_len) {
            let mut zend_extension_index: size_t = 0 as size_t;
            while zend_extension_index < zend_extensions_len {
                let mut ze: *const ::core::ffi::c_char = *zend_extensions_list
                    .offset(zend_extension_index as isize);
                let mut ze_len: size_t = strlen(ze);
                php_ini_builder_unquoted(
                    &raw mut ini_builder,
                    b"zend_extension\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(
                        b"zend_extension\0" as *const u8 as *const ::core::ffi::c_char,
                    ),
                    ze,
                    ze_len,
                );
                free(
                    *zend_extensions_list.offset(zend_extension_index as isize)
                        as *mut ::core::ffi::c_void,
                );
                zend_extension_index = zend_extension_index.wrapping_add(1);
            }
            free(zend_extensions_list as *mut ::core::ffi::c_void);
        }
        (*phpdbg).ini_entries = php_ini_builder_finish(&raw mut ini_builder);
        php_phpdbg_globals_ctor(&raw mut phpdbg_globals);
        phpdbg_set_color_ex(
            PHPDBG_COLOR_PROMPT,
            b"white-bold\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        phpdbg_set_color_ex(
            PHPDBG_COLOR_ERROR,
            b"red-bold\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        phpdbg_set_color_ex(
            PHPDBG_COLOR_NOTICE,
            b"green\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if settings > 0x2 as ::core::ffi::c_int as *mut zend_phpdbg_globals {
            phpdbg_globals = *settings;
            free(settings as *mut ::core::ffi::c_void);
        } else {
            phpdbg_set_prompt(PHPDBG_DEFAULT_PROMPT.as_ptr());
        }
        phpdbg_globals.flags = flags;
        if (*phpdbg)
            .startup
            .expect("non-null function pointer")(phpdbg as *mut _sapi_module_struct)
            == SUCCESS as ::core::ffi::c_int
        {
            let mut mm_heap: *mut zend_mm_heap = ::core::ptr::null_mut::<zend_mm_heap>();
            if php_zend_type_core::value_is_nonzero(show_version as ::core::ffi::c_int)
                || php_zend_type_core::value_is_nonzero(show_help as ::core::ffi::c_int)
            {
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd = fileno(stdout);
                if show_help {
                    phpdbg_do_help_cmd(exec);
                } else if show_version {
                    let mut version_info: *mut ::core::ffi::c_char = php_get_version(
                        &raw mut phpdbg_sapi_module,
                    );
                    let mut prepended_version_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    zend_spprintf(
                        &raw mut prepended_version_info,
                        0 as size_t,
                        b"phpdbg %s, %s\0" as *const u8 as *const ::core::ffi::c_char,
                        PHPDBG_VERSION.as_ptr(),
                        version_info,
                    );
                    phpdbg_out_internal(
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        prepended_version_info,
                    );
                    _efree(prepended_version_info as *mut ::core::ffi::c_void);
                    _efree(version_info as *mut ::core::ffi::c_void);
                }
                phpdbg_globals.flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    | PHPDBG_IS_QUITTING) as uint64_t;
                php_module_shutdown();
                sapi_deactivate();
                sapi_shutdown();
                php_ini_builder_deinit(&raw mut ini_builder);
                if php_zend_type_core::ptr_is_present(ini_override.is_null()) {
                    free(ini_override as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(exec.is_null()) {
                    free(exec as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::ptr_is_present(init_file.is_null()) {
                    free(init_file as *mut ::core::ffi::c_void);
                }
                current_block = 10964768122987845850;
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
                    zend_signal_activate();
                }
                executor_globals.bailout = __orig_bailout;
                zend_signal(
                    SIGHUP,
                    ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(::core::ffi::c_int) -> !>,
                        Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
                    >(
                        Some(
                            phpdbg_sighup_handler
                                as unsafe extern "C" fn(::core::ffi::c_int) -> !,
                        ),
                    ),
                );
                mm_heap = zend_mm_get_heap();
                zend_mm_get_custom_handlers(
                    mm_heap,
                    &raw mut _malloc,
                    &raw mut _free,
                    &raw mut _realloc,
                );
                use_mm_wrappers = _malloc.is_none() && _realloc.is_none()
                    && _free.is_none();
                phpdbg_globals.original_free_function = _free;
                _free = Some(
                    phpdbg_watch_efree
                        as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                ) as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
                if use_mm_wrappers {
                    zend_mm_set_custom_handlers(
                        mm_heap,
                        Some(
                            phpdbg_malloc_wrapper
                                as unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void,
                        ),
                        Some(
                            phpdbg_free_wrapper
                                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                        ),
                        Some(
                            phpdbg_realloc_wrapper
                                as unsafe extern "C" fn(
                                    *mut ::core::ffi::c_void,
                                    size_t,
                                ) -> *mut ::core::ffi::c_void,
                        ),
                    );
                } else {
                    zend_mm_set_custom_handlers(mm_heap, _malloc, _free, _realloc);
                }
                _free = phpdbg_globals.original_free_function;
                phpdbg_init_list();
                phpdbg_globals.sapi_name_ptr = sapi_name;
                if php_zend_type_core::ptr_is_present(exec.is_null()) {
                    phpdbg_globals.exec = phpdbg_resolve_path(exec);
                    phpdbg_globals.exec_len = if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                        strlen(phpdbg_globals.exec)
                    } else {
                        0 as size_t
                    };
                    free(exec as *mut ::core::ffi::c_void);
                    exec = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                php_output_activate();
                php_output_deactivate();
                if php_zend_type_core::ptr_is_present(sapi_globals.sapi_headers.mimetype.is_null()) {
                    _efree(
                        sapi_globals.sapi_headers.mimetype as *mut ::core::ffi::c_void,
                    );
                    sapi_globals.sapi_headers.mimetype = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                }
                php_output_activate();
                let mut i: ::core::ffi::c_int = 0;
                sapi_globals.request_info.argc = argc - php_optind
                    + 1 as ::core::ffi::c_int;
                sapi_globals.request_info.argv = (if 0 != 0 {
                    if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 8 as usize
                    {
                        _emalloc_8()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 16 as usize
                    {
                        _emalloc_16()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 24 as usize
                    {
                        _emalloc_24()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 32 as usize
                    {
                        _emalloc_32()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 40 as usize
                    {
                        _emalloc_40()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 48 as usize
                    {
                        _emalloc_48()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 56 as usize
                    {
                        _emalloc_56()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 64 as usize
                    {
                        _emalloc_64()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 80 as usize
                    {
                        _emalloc_80()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 96 as usize
                    {
                        _emalloc_96()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 112 as usize
                    {
                        _emalloc_112()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 128 as usize
                    {
                        _emalloc_128()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 160 as usize
                    {
                        _emalloc_160()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 192 as usize
                    {
                        _emalloc_192()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 224 as usize
                    {
                        _emalloc_224()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 256 as usize
                    {
                        _emalloc_256()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 320 as usize
                    {
                        _emalloc_320()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 384 as usize
                    {
                        _emalloc_384()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 448 as usize
                    {
                        _emalloc_448()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 512 as usize
                    {
                        _emalloc_512()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 640 as usize
                    {
                        _emalloc_640()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 768 as usize
                    {
                        _emalloc_768()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 896 as usize
                    {
                        _emalloc_896()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 1024 as usize
                    {
                        _emalloc_1024()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 1280 as usize
                    {
                        _emalloc_1280()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 1536 as usize
                    {
                        _emalloc_1536()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 1792 as usize
                    {
                        _emalloc_1792()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 2048 as usize
                    {
                        _emalloc_2048()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 2560 as usize
                    {
                        _emalloc_2560()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= 3072 as usize
                    {
                        _emalloc_3072()
                    } else if (sapi_globals.request_info.argc as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                        ) <= ZEND_MM_MAX_LARGE_SIZE
                    {
                        _emalloc_large(
                            (sapi_globals.request_info.argc as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                ),
                        )
                    } else {
                        _emalloc_huge(
                            (sapi_globals.request_info.argc as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                                ),
                        )
                    }
                } else {
                    _emalloc(
                        (sapi_globals.request_info.argc as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                            ),
                    )
                }) as *mut *mut ::core::ffi::c_char;
                i = sapi_globals.request_info.argc;
                loop {
                    i -= 1;
                    if !(php_zend_type_core::value_is_nonzero(i)) {
                        break;
                    }
                    let ref mut fresh1 = *sapi_globals
                        .request_info
                        .argv
                        .offset(i as isize);
                    *fresh1 = _estrdup(
                        *argv.offset((php_optind - 1 as ::core::ffi::c_int + i) as isize),
                    );
                }
                let ref mut fresh2 = *sapi_globals
                    .request_info
                    .argv
                    .offset(0 as ::core::ffi::c_int as isize);
                *fresh2 = if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                    _estrdup(phpdbg_globals.exec)
                } else {
                    _estrdup(b"\0" as *const u8 as *const ::core::ffi::c_char)
                };
                if php_request_startup() as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    let mut __str: *const ::core::ffi::c_char = b"Could not startup\0"
                        as *const u8 as *const ::core::ffi::c_char;
                    php_output_write(__str, strlen(__str));
                } else {
                    if php_zend_type_core::value_is_zero(phpdbg_globals.watch_userfaultfd) {
                        let mut __orig_bailout_0: *mut sigjmp_buf = executor_globals
                            .bailout;
                        let mut __bailout_0: sigjmp_buf = [__jmp_buf_tag {
                            __jmpbuf: [0; 8],
                            __mask_was_saved: 0,
                            __saved_mask: __sigset_t { __val: [0; 16] },
                        }; 1];
                        executor_globals.bailout = &raw mut __bailout_0;
                        if __sigsetjmp(
                            &raw mut __bailout_0 as *mut __jmp_buf_tag,
                            0 as ::core::ffi::c_int,
                        ) == 0 as ::core::ffi::c_int
                        {
                            zend_sigaction(
                                SIGSEGV,
                                &raw mut signal_struct,
                                &raw mut phpdbg_globals.old_sigsegv_signal,
                            );
                        }
                        executor_globals.bailout = __orig_bailout_0;
                        let mut __orig_bailout_1: *mut sigjmp_buf = executor_globals
                            .bailout;
                        let mut __bailout_1: sigjmp_buf = [__jmp_buf_tag {
                            __jmpbuf: [0; 8],
                            __mask_was_saved: 0,
                            __saved_mask: __sigset_t { __val: [0; 16] },
                        }; 1];
                        executor_globals.bailout = &raw mut __bailout_1;
                        if __sigsetjmp(
                            &raw mut __bailout_1 as *mut __jmp_buf_tag,
                            0 as ::core::ffi::c_int,
                        ) == 0 as ::core::ffi::c_int
                        {
                            zend_sigaction(
                                SIGBUS,
                                &raw mut signal_struct,
                                &raw mut phpdbg_globals.old_sigsegv_signal,
                            );
                        }
                        executor_globals.bailout = __orig_bailout_1;
                    }
                    let mut __orig_bailout_2: *mut sigjmp_buf = executor_globals.bailout;
                    let mut __bailout_2: sigjmp_buf = [__jmp_buf_tag {
                        __jmpbuf: [0; 8],
                        __mask_was_saved: 0,
                        __saved_mask: __sigset_t { __val: [0; 16] },
                    }; 1];
                    executor_globals.bailout = &raw mut __bailout_2;
                    if __sigsetjmp(
                        &raw mut __bailout_2 as *mut __jmp_buf_tag,
                        0 as ::core::ffi::c_int,
                    ) == 0 as ::core::ffi::c_int
                    {
                        zend_signal(
                            SIGINT,
                            Some(
                                phpdbg_sigint_handler
                                    as unsafe extern "C" fn(::core::ffi::c_int) -> (),
                            ),
                        );
                    }
                    executor_globals.bailout = __orig_bailout_2;
                    phpdbg_globals.io[PHPDBG_STDIN as usize].fd = fileno(stdin);
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd = fileno(stdout);
                    phpdbg_globals.io[PHPDBG_STDERR as usize].fd = fileno(stderr);
                    phpdbg_globals.php_stdiop_write = php_stream_stdio_ops.write;
                    php_stream_stdio_ops.write = Some(
                        phpdbg_stdiop_write
                            as unsafe extern "C" fn(
                                *mut php_stream,
                                *const ::core::ffi::c_char,
                                size_t,
                            ) -> ssize_t,
                    )
                        as Option<
                            unsafe extern "C" fn(
                                *mut php_stream,
                                *const ::core::ffi::c_char,
                                size_t,
                            ) -> ssize_t,
                        >;
                    let mut zv: *mut zval = zend_hash_str_find(
                        _php_stream_get_url_stream_wrappers_hash(),
                        b"php\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as *mut zval;
                    let mut tmp_wrapper: *mut php_stream_wrapper = (*zv).value.ptr
                        as *mut php_stream_wrapper;
                    phpdbg_globals.orig_url_wrap_php = tmp_wrapper;
                    memcpy(
                        &raw mut wrapper as *mut ::core::ffi::c_void,
                        tmp_wrapper as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<php_stream_wrapper>() as size_t,
                    );
                    memcpy(
                        &raw mut wops as *mut ::core::ffi::c_void,
                        (*tmp_wrapper).wops as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<php_stream_wrapper_ops>() as size_t,
                    );
                    wops.stream_opener = Some(
                        phpdbg_stream_url_wrap_php
                            as unsafe extern "C" fn(
                                *mut php_stream_wrapper,
                                *const ::core::ffi::c_char,
                                *const ::core::ffi::c_char,
                                ::core::ffi::c_int,
                                *mut *mut zend_string,
                                *mut php_stream_context,
                            ) -> *mut php_stream,
                    )
                        as Option<
                            unsafe extern "C" fn(
                                *mut php_stream_wrapper,
                                *const ::core::ffi::c_char,
                                *const ::core::ffi::c_char,
                                ::core::ffi::c_int,
                                *mut *mut zend_string,
                                *mut php_stream_context,
                            ) -> *mut php_stream,
                        >;
                    wrapper.wops = &raw mut wops as *const php_stream_wrapper_ops;
                    (*zv).value.ptr = &raw mut wrapper as *mut ::core::ffi::c_void;
                    phpdbg_register_file_handles();
                    phpdbg_list_update();
                    if php_zend_type_core::value_is_nonzero(show_banner) && cleaning < 2 as ::core::ffi::c_long {
                        phpdbg_welcome(cleaning == 1 as ::core::ffi::c_long);
                    }
                    cleaning = -(1 as ::core::ffi::c_int) as ::core::ffi::c_long;
                    if ext_stmt {
                        compiler_globals.compiler_options
                            |= ZEND_COMPILE_EXTENDED_INFO as uint32_t;
                    }
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_IS_INITIALIZING)
                        as uint64_t;
                    let mut __orig_bailout_3: *mut sigjmp_buf = executor_globals.bailout;
                    let mut __bailout_3: sigjmp_buf = [__jmp_buf_tag {
                        __jmpbuf: [0; 8],
                        __mask_was_saved: 0,
                        __saved_mask: __sigset_t { __val: [0; 16] },
                    }; 1];
                    executor_globals.bailout = &raw mut __bailout_3;
                    if __sigsetjmp(
                        &raw mut __bailout_3 as *mut __jmp_buf_tag,
                        0 as ::core::ffi::c_int,
                    ) == 0 as ::core::ffi::c_int
                    {
                        phpdbg_init(init_file, init_file_len, init_file_default);
                    }
                    executor_globals.bailout = __orig_bailout_3;
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_IS_INITIALIZING)
                        as uint64_t;
                    if !(php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUITTING))
                    {
                        if php_zend_type_core::ptr_is_present(read_from_stdin.is_null()) {
                            if *read_from_stdin.offset(0 as ::core::ffi::c_int as isize)
                                == 0
                            {
                                if !quit_immediately {
                                    phpdbg_print(
                                        P_ERROR as ::core::ffi::c_int,
                                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                        b"Impossible to not specify a stdin delimiter without -rr\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                        as ::core::ffi::c_ulonglong | PHPDBG_IS_QUITTING)
                                        as uint64_t;
                                    current_block = 8291434401315744626;
                                } else {
                                    current_block = 15215693326018674154;
                                }
                            } else {
                                current_block = 15215693326018674154;
                            }
                            match current_block {
                                8291434401315744626 => {}
                                _ => {
                                    if php_zend_type_core::value_is_nonzero(show_banner)
                                        || *read_from_stdin.offset(0 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int != 0
                                    {
                                        phpdbg_print(
                                            P_NOTICE as ::core::ffi::c_int,
                                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                            b"Reading input from stdin; put '%s' followed by a newline on an own line after code to end input\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            read_from_stdin,
                                        );
                                    }
                                    if phpdbg_startup_run > 0 as ::core::ffi::c_int {
                                        phpdbg_globals.flags = (phpdbg_globals.flags
                                            as ::core::ffi::c_ulonglong | PHPDBG_DISCARD_OUTPUT)
                                            as uint64_t;
                                    }
                                    let mut __orig_bailout_4: *mut sigjmp_buf = executor_globals
                                        .bailout;
                                    let mut __bailout_4: sigjmp_buf = [__jmp_buf_tag {
                                        __jmpbuf: [0; 8],
                                        __mask_was_saved: 0,
                                        __saved_mask: __sigset_t { __val: [0; 16] },
                                    }; 1];
                                    executor_globals.bailout = &raw mut __bailout_4;
                                    if __sigsetjmp(
                                        &raw mut __bailout_4 as *mut __jmp_buf_tag,
                                        0 as ::core::ffi::c_int,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        let mut cmd: phpdbg_param_t = _phpdbg_param {
                                            type_0: EMPTY_PARAM,
                                            num: 0,
                                            addr: 0,
                                            file: C2RustUnnamed_32 {
                                                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                line: 0,
                                            },
                                            method: C2RustUnnamed_31 {
                                                class: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            },
                                            str_0: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            len: 0,
                                            next: ::core::ptr::null_mut::<phpdbg_param_t>(),
                                            top: ::core::ptr::null_mut::<phpdbg_param_t>(),
                                        };
                                        cmd.str_0 = read_from_stdin;
                                        cmd.len = strlen(read_from_stdin);
                                        phpdbg_do_stdin(&raw mut cmd);
                                    }
                                    executor_globals.bailout = __orig_bailout_4;
                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                        as ::core::ffi::c_ulonglong & !PHPDBG_DISCARD_OUTPUT)
                                        as uint64_t;
                                    current_block = 12032176231992402880;
                                }
                            }
                        } else {
                            if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                                if php_zend_type_core::ptr_is_present(settings.is_null())
                                    || phpdbg_startup_run > 0 as ::core::ffi::c_int
                                {
                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                        as ::core::ffi::c_ulonglong | PHPDBG_DISCARD_OUTPUT)
                                        as uint64_t;
                                }
                                let mut __orig_bailout_5: *mut sigjmp_buf = executor_globals
                                    .bailout;
                                let mut __bailout_5: sigjmp_buf = [__jmp_buf_tag {
                                    __jmpbuf: [0; 8],
                                    __mask_was_saved: 0,
                                    __saved_mask: __sigset_t { __val: [0; 16] },
                                }; 1];
                                executor_globals.bailout = &raw mut __bailout_5;
                                if __sigsetjmp(
                                    &raw mut __bailout_5 as *mut __jmp_buf_tag,
                                    0 as ::core::ffi::c_int,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    if php_zend_type_core::ptr_is_present(backup_phpdbg_compile.is_null()) {
                                        phpdbg_compile_stdin(backup_phpdbg_compile);
                                    } else {
                                        phpdbg_compile();
                                    }
                                }
                                executor_globals.bailout = __orig_bailout_5;
                                backup_phpdbg_compile = ::core::ptr::null_mut::<
                                    zend_string,
                                >();
                                phpdbg_globals.flags = (phpdbg_globals.flags
                                    as ::core::ffi::c_ulonglong & !PHPDBG_DISCARD_OUTPUT)
                                    as uint64_t;
                            }
                            current_block = 12032176231992402880;
                        }
                        match current_block {
                            8291434401315744626 => {}
                            _ => {
                                if php_zend_type_core::ptr_is_present(bp_tmp.is_null()) {
                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                        as ::core::ffi::c_ulonglong
                                        | (PHPDBG_DISCARD_OUTPUT | PHPDBG_IS_INITIALIZING))
                                        as uint64_t;
                                    phpdbg_string_init(bp_tmp);
                                    free(bp_tmp as *mut ::core::ffi::c_void);
                                    bp_tmp = ::core::ptr::null_mut::<::core::ffi::c_char>();
                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                        as ::core::ffi::c_ulonglong
                                        & (!PHPDBG_DISCARD_OUTPUT & !PHPDBG_IS_INITIALIZING))
                                        as uint64_t;
                                }
                                if settings
                                    == 0x1 as ::core::ffi::c_int as *mut ::core::ffi::c_void
                                        as *mut zend_phpdbg_globals
                                {
                                    if php_zend_type_core::ptr_is_present(phpdbg_globals.ops.is_null()) {
                                        phpdbg_print_opcodes(print_opline_func);
                                    } else {
                                        ({
                                            let mut __x: ssize_t = write(
                                                phpdbg_globals.io[2 as ::core::ffi::c_int as usize].fd,
                                                b"No opcodes could be compiled | No file specified or compilation failed?\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char
                                                    as *const ::core::ffi::c_void,
                                                (::core::mem::size_of::<[::core::ffi::c_char; 73]>()
                                                    as size_t)
                                                    .wrapping_sub(1 as size_t),
                                            ) as ssize_t;
                                        });
                                    }
                                } else {
                                    core_globals.during_request_startup = 0
                                        as ::core::ffi::c_int != 0;
                                    phpdbg_fully_started = 1 as ::core::ffi::c_int != 0;
                                    loop {
                                        let mut __orig_bailout_6: *mut sigjmp_buf = executor_globals
                                            .bailout;
                                        let mut __bailout_6: sigjmp_buf = [__jmp_buf_tag {
                                            __jmpbuf: [0; 8],
                                            __mask_was_saved: 0,
                                            __saved_mask: __sigset_t { __val: [0; 16] },
                                        }; 1];
                                        executor_globals.bailout = &raw mut __bailout_6;
                                        if __sigsetjmp(
                                            &raw mut __bailout_6 as *mut __jmp_buf_tag,
                                            0 as ::core::ffi::c_int,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            if php_zend_type_core::value_is_nonzero(phpdbg_startup_run) {
                                                phpdbg_startup_run = 0 as ::core::ffi::c_int;
                                                if quit_immediately {
                                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                                        as ::core::ffi::c_ulonglong & !PHPDBG_HAS_PAGINATION
                                                        | PHPDBG_IS_INTERACTIVE | PHPDBG_PREVENT_INTERACTIVE)
                                                        as uint64_t;
                                                } else {
                                                    phpdbg_globals.flags = (phpdbg_globals.flags
                                                        as ::core::ffi::c_ulonglong | PHPDBG_IS_INTERACTIVE)
                                                        as uint64_t;
                                                }
                                                let mut __orig_bailout_7: *mut sigjmp_buf = executor_globals
                                                    .bailout;
                                                let mut __bailout_7: sigjmp_buf = [__jmp_buf_tag {
                                                    __jmpbuf: [0; 8],
                                                    __mask_was_saved: 0,
                                                    __saved_mask: __sigset_t { __val: [0; 16] },
                                                }; 1];
                                                executor_globals.bailout = &raw mut __bailout_7;
                                                if __sigsetjmp(
                                                    &raw mut __bailout_7 as *mut __jmp_buf_tag,
                                                    0 as ::core::ffi::c_int,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    if php_zend_type_core::ptr_is_present(first_command.is_null()) {
                                                        phpdbg_interactive(
                                                            1 as ::core::ffi::c_int != 0,
                                                            _estrdup(first_command),
                                                        );
                                                    } else {
                                                        phpdbg_do_run(::core::ptr::null::<phpdbg_param_t>());
                                                    }
                                                }
                                                executor_globals.bailout = __orig_bailout_7;
                                                if quit_immediately {
                                                    executor_globals.bailout = __orig_bailout_6;
                                                    exit_status = executor_globals.exit_status;
                                                    break;
                                                }
                                            }
                                            compiler_globals.unclean_shutdown = 0 as ::core::ffi::c_int
                                                != 0;
                                            phpdbg_interactive(
                                                1 as ::core::ffi::c_int != 0,
                                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            );
                                        } else {
                                            executor_globals.bailout = __orig_bailout_6;
                                            if php_zend_type_core::flags_any_set(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_CLEANING)
                                            {
                                                let mut bp_tmp_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                                    ::core::ffi::c_char,
                                                >();
                                                phpdbg_globals.flags = (phpdbg_globals.flags
                                                    as ::core::ffi::c_ulonglong | PHPDBG_DISCARD_OUTPUT)
                                                    as uint64_t;
                                                phpdbg_export_breakpoints_to_string(&raw mut bp_tmp_str);
                                                phpdbg_globals.flags = (phpdbg_globals.flags
                                                    as ::core::ffi::c_ulonglong & !PHPDBG_DISCARD_OUTPUT)
                                                    as uint64_t;
                                                if php_zend_type_core::ptr_is_present(bp_tmp_str.is_null()) {
                                                    bp_tmp = strdup(bp_tmp_str);
                                                    free(bp_tmp_str as *mut ::core::ffi::c_void);
                                                }
                                                cleaning = 1 as ::core::ffi::c_long;
                                            } else {
                                                cleaning = 0 as ::core::ffi::c_long;
                                            }
                                        }
                                        executor_globals.bailout = __orig_bailout_6;
                                        if !(php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_STOPPING))
                                        {
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                phpdbg_purge_watchpoint_tree();
                if php_zend_type_core::ptr_is_present(first_command.is_null()) {
                    free(first_command as *mut ::core::ffi::c_void);
                    first_command = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                if cleaning <= 0 as ::core::ffi::c_long {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong & !PHPDBG_IS_CLEANING) as uint64_t;
                    cleaning = -(1 as ::core::ffi::c_int) as ::core::ffi::c_long;
                }
                let mut i_0: ::core::ffi::c_int = 0;
                i_0 = sapi_globals.request_info.argc;
                loop {
                    let fresh3 = i_0;
                    i_0 = i_0 - 1;
                    if !(php_zend_type_core::value_is_nonzero(fresh3)) {
                        break;
                    }
                    _efree(
                        *sapi_globals.request_info.argv.offset(i_0 as isize)
                            as *mut ::core::ffi::c_void,
                    );
                }
                _efree(sapi_globals.request_info.argv as *mut ::core::ffi::c_void);
                php_ini_builder_deinit(&raw mut ini_builder);
                if php_zend_type_core::ptr_is_present(ini_override.is_null()) {
                    free(ini_override as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_RUNNING)
                {
                    is_exit = !phpdbg_globals.in_execution;
                    compiler_globals.unclean_shutdown = is_exit as ::core::ffi::c_int
                        != 0 || php_zend_type_core::value_is_nonzero(phpdbg_globals.unclean_eval as ::core::ffi::c_int);
                }
                if phpdbg_globals.flags as ::core::ffi::c_ulonglong
                    & (PHPDBG_IS_CLEANING | PHPDBG_IS_RUNNING) == PHPDBG_IS_CLEANING
                {
                    php_free_shutdown_functions();
                    zend_objects_store_mark_destructed(
                        &raw mut executor_globals.objects_store,
                    );
                }
                if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null())
                    && strcmp(
                        b"Standard input code\0" as *const u8
                            as *const ::core::ffi::c_char,
                        phpdbg_globals.exec,
                    ) == SUCCESS as ::core::ffi::c_int
                {
                    let mut data: *mut phpdbg_file_source = zend_hash_str_find_ptr(
                        &raw mut phpdbg_globals.file_sources,
                        phpdbg_globals.exec,
                        phpdbg_globals.exec_len,
                    ) as *mut phpdbg_file_source;
                    let mut size: size_t = (*data).len.wrapping_add(2 as size_t);
                    backup_phpdbg_compile = zend_string_alloc(
                        size,
                        1 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    ap_php_snprintf(
                        &raw mut (*backup_phpdbg_compile).val
                            as *mut ::core::ffi::c_char,
                        size.wrapping_add(1 as size_t),
                        b"?>%.*s\0" as *const u8 as *const ::core::ffi::c_char,
                        (*data).len as ::core::ffi::c_int,
                        (*data).buf,
                    );
                }
                let mut __orig_bailout_8: *mut sigjmp_buf = executor_globals.bailout;
                let mut __bailout_8: sigjmp_buf = [__jmp_buf_tag {
                    __jmpbuf: [0; 8],
                    __mask_was_saved: 0,
                    __saved_mask: __sigset_t { __val: [0; 16] },
                }; 1];
                executor_globals.bailout = &raw mut __bailout_8;
                if __sigsetjmp(
                    &raw mut __bailout_8 as *mut __jmp_buf_tag,
                    0 as ::core::ffi::c_int,
                ) == 0 as ::core::ffi::c_int
                {
                    php_request_shutdown(NULL_1);
                }
                executor_globals.bailout = __orig_bailout_8;
                if cleaning > 0 as ::core::ffi::c_long && !quit_immediately {
                    settings = calloc(
                        1 as size_t,
                        ::core::mem::size_of::<zend_phpdbg_globals>() as size_t,
                    ) as *mut zend_phpdbg_globals;
                    php_phpdbg_globals_ctor(settings);
                    if php_zend_type_core::ptr_is_present(phpdbg_globals.exec.is_null()) {
                        (*settings).exec = zend_strndup(
                            phpdbg_globals.exec,
                            phpdbg_globals.exec_len,
                        );
                        (*settings).exec_len = phpdbg_globals.exec_len;
                    }
                    (*settings).prompt[0 as ::core::ffi::c_int as usize] = phpdbg_globals
                        .prompt[0 as ::core::ffi::c_int as usize];
                    (*settings).prompt[1 as ::core::ffi::c_int as usize] = phpdbg_globals
                        .prompt[1 as ::core::ffi::c_int as usize];
                    memcpy(
                        &raw mut (*settings).colors as *mut *const phpdbg_color_t
                            as *mut ::core::ffi::c_void,
                        &raw mut phpdbg_globals.colors as *mut *const phpdbg_color_t
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[*const phpdbg_color_t; 3]>() as size_t,
                    );
                    (*settings).input_buflen = phpdbg_globals.input_buflen;
                    memcpy(
                        &raw mut (*settings).input_buffer as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        &raw mut phpdbg_globals.input_buffer as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (*settings).input_buflen as size_t,
                    );
                    (*settings).flags = (phpdbg_globals.flags as ::core::ffi::c_ulonglong
                        & PHPDBG_PRESERVE_FLAGS_MASK) as uint64_t;
                    first_command = phpdbg_globals.cur_command;
                } else {
                    if !phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize].is_null()
                    {
                        free(
                            phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize]
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    if !phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize].is_null()
                    {
                        free(
                            phpdbg_globals.prompt[1 as ::core::ffi::c_int as usize]
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    if php_zend_type_core::ptr_is_present(phpdbg_globals.cur_command.is_null()) {
                        free(phpdbg_globals.cur_command as *mut ::core::ffi::c_void);
                    }
                }
                if exit_status == 0 as ::core::ffi::c_int {
                    exit_status = executor_globals.exit_status;
                }
                php_output_deactivate();
                if php_zend_type_core::flags_are_clear(phpdbg_globals.flags as ::core::ffi::c_ulonglong, PHPDBG_IS_QUITTING)
                {
                    phpdbg_globals.flags = (phpdbg_globals.flags
                        as ::core::ffi::c_ulonglong | PHPDBG_IS_QUITTING) as uint64_t;
                    if php_zend_type_core::value_is_nonzero(phpdbg_globals.in_execution as ::core::ffi::c_int)
                        || php_zend_type_core::value_is_nonzero(is_exit as ::core::ffi::c_int)
                    {
                        if !quit_immediately && php_zend_type_core::value_is_zero(phpdbg_startup_run) {
                            phpdbg_globals.flags = (phpdbg_globals.flags
                                as ::core::ffi::c_ulonglong)
                                .wrapping_sub(PHPDBG_IS_QUITTING) as uint64_t as uint64_t;
                            cleaning += 1;
                        }
                    }
                }
                let mut zv_0: *mut zval = zend_hash_str_find(
                    _php_stream_get_url_stream_wrappers_hash(),
                    b"php\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                (*zv_0).value.ptr = phpdbg_globals.orig_url_wrap_php
                    as *mut ::core::ffi::c_void;
                signal(SIGSEGV, SIG_DFL);
                signal(SIGBUS, SIG_DFL);
                php_stream_stdio_ops.write = phpdbg_globals.php_stdiop_write;
                current_block = 14561420262778215304;
            }
        } else {
            current_block = 14561420262778215304;
        }
        match current_block {
            14561420262778215304 => {
                php_module_shutdown();
                sapi_shutdown();
                if php_zend_type_core::ptr_is_present(sapi_name.is_null()) {
                    free(sapi_name as *mut ::core::ffi::c_void);
                }
            }
            _ => {}
        }
        if php_zend_type_core::ptr_is_present(read_from_stdin.is_null()) {
            free(read_from_stdin as *mut ::core::ffi::c_void);
            read_from_stdin = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if !(cleaning > 0 as ::core::ffi::c_long && !quit_immediately) {
            break;
        }
        php_getopt(
            -(1 as ::core::ffi::c_int),
            argv,
            &raw const OPTIONS as *const opt_struct,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            &raw mut php_optind,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    if php_zend_type_core::ptr_is_present(backup_phpdbg_compile.is_null()) {
        zend_string_free(backup_phpdbg_compile as *mut zend_string);
    }
    return exit_status;
}
static mut arginfo_phpdbg_break_next: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_phpdbg_break_file: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_phpdbg_break_method: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_phpdbg_break_function: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_phpdbg_color: [zend_internal_arg_info; 3] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 3];
static mut arginfo_phpdbg_prompt: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_phpdbg_exec: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_phpdbg_end_oplog: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut arginfo_phpdbg_get_executable: [zend_internal_arg_info; 2] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 2];
static mut ext_functions: [zend_function_entry; 12] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 12];
unsafe extern "C" fn register_phpdbg_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_string_constant(
        b"PHPDBG_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"8.5.15-dev\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHPDBG_COLOR_PROMPT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHPDBG_COLOR_NOTICE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
            .wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHPDBG_COLOR_ERROR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
}
#[inline]
unsafe extern "C" fn php_ini_builder_init(mut b: *mut php_ini_builder) {
    (*b).value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*b).length = 0 as size_t;
}
#[inline]
unsafe extern "C" fn php_ini_builder_deinit(mut b: *mut php_ini_builder) {
    free((*b).value as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn php_ini_builder_finish(
    mut b: *mut php_ini_builder,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present((*b).value.is_null()) {
        *(*b).value.offset((*b).length as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    return (*b).value;
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_long;
pub const E_FATAL_ERRORS: ::core::ffi::c_int = E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR
    | E_USER_ERROR | E_RECOVERABLE_ERROR | E_PARSE;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFREG: ::core::ffi::c_int = 0o100000 as ::core::ffi::c_int;
pub const __S_IFLNK: ::core::ffi::c_int = 0o120000 as ::core::ffi::c_int;
pub const SIG_DFL: __sighandler_t = None;
pub const SIGINT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIGSEGV: ::core::ffi::c_int = 11;
pub const SIGHUP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIGBUS: ::core::ffi::c_int = 7;
pub fn phpdbg_main_entry() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        ::std::process::exit(
            main_0(
                (args_ptrs.len() - 1) as ::core::ffi::c_int,
                args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
            ) as i32,
        )
    }
}
unsafe extern "C" fn run_static_initializers() {
    arginfo_phpdbg_break_next = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_break_file = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"file\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"line\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_break_method = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"class\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"method\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_break_function = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"function\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_color = [
        _zend_internal_arg_info {
            name: 2 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"element\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 4 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 4 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 4 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"color\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_prompt = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"string\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_exec = [
        _zend_internal_arg_info {
            name: 1 as ::core::ffi::c_int as uintptr_t as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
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
            name: b"context\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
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
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
    arginfo_phpdbg_end_oplog = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 1 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    arginfo_phpdbg_get_executable = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
        _zend_internal_arg_info {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            type_0: zend_type {
                ptr: NULL_0,
                type_mask: (if 7 as ::core::ffi::c_int == 18 as ::core::ffi::c_int {
                    ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as uint32_t
                } else {
                    (if 7 as ::core::ffi::c_int == 13 as ::core::ffi::c_int {
                        (1 as uint32_t) << 21 as ::core::ffi::c_int
                    } else {
                        (if 7 as ::core::ffi::c_int == 16 as ::core::ffi::c_int {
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
                            (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        }) as uint32_t
                    })
                })
                    | (if 0 as ::core::ffi::c_int != 0 {
                        0x2 as uint32_t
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
            default_value: b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"phpdbg_break_next\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_break_next
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_next
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_break_file\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_break_file
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_file
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_break_method\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_break_method
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_method
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_break_function\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_break_function
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_function
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_color\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_color
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_color as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 3]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_prompt\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_prompt
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_prompt as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_exec\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_exec
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_exec as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_clear\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_clear
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_next
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_start_oplog\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_start_oplog
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_break_next
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_end_oplog\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_end_oplog
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_end_oplog
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: b"phpdbg_get_executable\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_phpdbg_get_executable
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_phpdbg_get_executable
                as *const _zend_internal_arg_info,
            num_args: (::core::mem::size_of::<[zend_internal_arg_info; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<_zend_internal_arg_info>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        _zend_function_entry {
            fname: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
            num_args: 0 as uint32_t,
            flags: 0 as uint32_t,
            frameless_function_infos: ::core::ptr::null::<
                zend_frameless_function_info,
            >(),
            doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
