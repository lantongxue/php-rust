// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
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
#[repr(C)]
pub struct _fcgi_request {
    _private: [u8; 0],
}
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_dirname(path: *mut ::core::ffi::c_char, len: size_t) -> size_t;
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
    fn zend_ini_boolean_displayer_cb(
        ini_entry: *mut zend_ini_entry,
        type_0: ::core::ffi::c_int,
    );
    fn OnUpdateBool(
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
    fn zend_parse_ini_string(
        str: *const ::core::ffi::c_char,
        unbuffered_errors: bool,
        scanner_mode: ::core::ffi::c_int,
        ini_parser_cb: zend_ini_parser_cb_t,
        arg: *mut ::core::ffi::c_void,
    ) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_copy(dst: *mut zend_llist, src: *mut zend_llist);
    fn zend_llist_apply(l: *mut zend_llist, func: llist_apply_func_t);
    fn zend_llist_sort(l: *mut zend_llist, comp_func: llist_compare_func_t);
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __nbytes: size_t,
    ) -> ssize_t;
    fn write(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ssize_t;
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_copy(
        target: *mut HashTable,
        source: *const HashTable,
        pCopyConstructor: copy_ctor_func_t,
    );
    fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: sort_func_t,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn signal(__sig: ::core::ffi::c_int, __handler: __sighandler_t) -> __sighandler_t;
    fn zend_signal_startup();
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn ap_php_slprintf(
        buf: *mut ::core::ffi::c_char,
        len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_output_activate() -> ::core::ffi::c_int;
    fn php_output_deactivate();
    fn php_output_write_unbuffered(
        str: *const ::core::ffi::c_char,
        len: size_t,
    ) -> size_t;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_output_end_all();
    fn php_fopen_primary_script(
        file_handle: *mut zend_file_handle,
    ) -> ::core::ffi::c_int;
    fn config_zval_dtor(zvalue: *mut zval);
    fn php_parse_user_ini_file(
        dirname: *const ::core::ffi::c_char,
        ini_filename: *const ::core::ffi::c_char,
        target_hash: *mut HashTable,
    ) -> zend_result;
    fn php_ini_activate_config(
        source_hash: *const HashTable,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
    );
    fn php_ini_has_per_dir_config() -> bool;
    fn php_ini_has_per_host_config() -> bool;
    fn php_ini_activate_per_dir_config(path: *mut ::core::ffi::c_char, path_len: size_t);
    fn php_ini_activate_per_host_config(
        host: *const ::core::ffi::c_char,
        host_len: size_t,
    );
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_startup(sf: *mut sapi_module_struct);
    fn sapi_shutdown();
    fn sapi_add_request_header(
        var: *const ::core::ffi::c_char,
        var_len: ::core::ffi::c_uint,
        val: *mut ::core::ffi::c_char,
        val_len: ::core::ffi::c_uint,
        arg: *mut ::core::ffi::c_void,
    );
    fn sapi_header_op(
        op: sapi_header_op_enum,
        arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sapi_send_headers() -> ::core::ffi::c_int;
    fn sapi_get_request_time() -> ::core::ffi::c_double;
    fn php_ini_builder_define(b: *mut php_ini_builder, arg: *const ::core::ffi::c_char);
    static mut core_globals: _php_core_globals;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    static mut zend_extensions: zend_llist;
    fn php_print_version(sapi_module_0: *mut sapi_module_struct);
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
    fn php_execute_script(primary_file: *mut zend_file_handle) -> bool;
    fn php_handle_aborted_connection();
    fn php_handle_auth_data(auth: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_raw_url_decode(str: *mut ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_print_info(flag: ::core::ffi::c_int);
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_header() -> bool;
    static mut php_import_environment_variables: Option<
        unsafe extern "C" fn(*mut zval) -> (),
    >;
    static mut php_load_environment_variables: Option<
        unsafe extern "C" fn(*mut zval) -> (),
    >;
    fn php_register_variable_safe(
        var: *const ::core::ffi::c_char,
        val: *const ::core::ffi::c_char,
        val_len: size_t,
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
    fn fcgi_init() -> ::core::ffi::c_int;
    fn fcgi_shutdown();
    fn fcgi_is_closed(req: *mut fcgi_request) -> ::core::ffi::c_int;
    fn fcgi_close(
        req: *mut fcgi_request,
        force: ::core::ffi::c_int,
        destroy: ::core::ffi::c_int,
    );
    fn fcgi_init_request(
        listen_socket: ::core::ffi::c_int,
        on_accept: Option<unsafe extern "C" fn() -> ()>,
        on_read: Option<unsafe extern "C" fn() -> ()>,
        on_close: Option<unsafe extern "C" fn() -> ()>,
    ) -> *mut fcgi_request;
    fn fcgi_destroy_request(req: *mut fcgi_request);
    fn fcgi_accept_request(req: *mut fcgi_request) -> ::core::ffi::c_int;
    fn fcgi_finish_request(
        req: *mut fcgi_request,
        force_close: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fcgi_request_set_keep(req: *mut fcgi_request, new_value: ::core::ffi::c_int);
    fn fcgi_getenv(
        req: *mut fcgi_request,
        var: *const ::core::ffi::c_char,
        var_len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn fcgi_quick_getenv(
        req: *mut fcgi_request,
        var: *const ::core::ffi::c_char,
        var_len: ::core::ffi::c_int,
        hash_value: ::core::ffi::c_uint,
    ) -> *mut ::core::ffi::c_char;
    fn fcgi_quick_putenv(
        req: *mut fcgi_request,
        var: *mut ::core::ffi::c_char,
        var_len: ::core::ffi::c_int,
        hash_value: ::core::ffi::c_uint,
        val: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn fcgi_loadenv(
        req: *mut fcgi_request,
        load_func: fcgi_apply_func,
        array: *mut zval,
    );
    fn fcgi_read(
        req: *mut fcgi_request,
        str: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fcgi_write(
        req: *mut fcgi_request,
        type_0: fcgi_request_type,
        str: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fcgi_flush(req: *mut fcgi_request, end: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fcgi_end(req: *mut fcgi_request) -> ::core::ffi::c_int;
    fn fpm_run(max_requests: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fpm_init(
        argc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
        config: *mut ::core::ffi::c_char,
        prefix: *mut ::core::ffi::c_char,
        pid: *mut ::core::ffi::c_char,
        test_conf: ::core::ffi::c_int,
        run_as_root: ::core::ffi::c_int,
        force_daemon: ::core::ffi::c_int,
        force_stderr: ::core::ffi::c_int,
    ) -> fpm_init_return_status;
    static mut fpm_globals: fpm_globals_s;
    fn fpm_request_accepting();
    fn fpm_request_reading_headers();
    fn fpm_request_info();
    fn fpm_request_executing();
    fn fpm_request_end();
    fn fpm_request_finished();
    fn fpm_status_export_to_zval(status: *mut zval) -> ::core::ffi::c_int;
    fn fpm_status_handle_request() -> ::core::ffi::c_int;
    fn fpm_signals_init_mask() -> ::core::ffi::c_int;
    fn fpm_signals_block() -> ::core::ffi::c_int;
    fn fpm_stdio_flush_child() -> ::core::ffi::c_int;
    fn fpm_php_apply_defines_ex(
        kv: *mut key_value_s,
        mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fpm_php_limit_extensions(path: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fpm_log_write(log_format: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zlog_set_external_logger(
        logger: Option<
            unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut ::core::ffi::c_char,
                size_t,
            ) -> (),
        >,
    );
    fn vzlog(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    );
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn zlog_msg_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        prefix: *const ::core::ffi::c_char,
        msg: *const ::core::ffi::c_char,
    );
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
pub type sort_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
        compare_func_t,
        swap_func_t,
    ) -> (),
>;
pub type copy_ctor_func_t = Option<unsafe extern "C" fn(*mut zval) -> ()>;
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
pub type llist_compare_func_t = Option<
    unsafe extern "C" fn(
        *mut *const zend_llist_element,
        *mut *const zend_llist_element,
    ) -> ::core::ffi::c_int,
>;
pub type llist_apply_func_t = Option<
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
pub type zend_llist_position = *mut zend_llist_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type bucket_compare_func_t = Option<
    unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
>;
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
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_line {
    pub line: *const ::core::ffi::c_char,
    pub line_len: size_t,
    pub c2rust_unnamed: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub response_code: zend_long,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_ini_builder {
    pub value: *mut ::core::ffi::c_char,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension {
    pub name: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub author: *const ::core::ffi::c_char,
    pub URL: *const ::core::ffi::c_char,
    pub copyright: *const ::core::ffi::c_char,
    pub startup: startup_func_t,
    pub shutdown: shutdown_func_t,
    pub activate: activate_func_t,
    pub deactivate: deactivate_func_t,
    pub message_handler: message_handler_func_t,
    pub op_array_handler: op_array_handler_func_t,
    pub statement_handler: statement_handler_func_t,
    pub fcall_begin_handler: fcall_begin_handler_func_t,
    pub fcall_end_handler: fcall_end_handler_func_t,
    pub op_array_ctor: op_array_ctor_func_t,
    pub op_array_dtor: op_array_dtor_func_t,
    pub api_no_check: Option<
        unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub build_id_check: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    >,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t,
>;
pub type op_array_persist_calc_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> size_t,
>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type fcall_begin_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type statement_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> (),
>;
pub type op_array_handler_func_t = Option<
    unsafe extern "C" fn(*mut zend_op_array) -> (),
>;
pub type message_handler_func_t = Option<
    unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type zend_extension = _zend_extension;
pub type startup_func_t = Option<
    unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int,
>;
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
pub struct _http_response_status_code_pair {
    pub code: ::core::ffi::c_int,
    pub str_0: *const ::core::ffi::c_char,
}
pub type http_response_status_code_pair = _http_response_status_code_pair;
pub type _fcgi_request_type = ::core::ffi::c_uint;
pub const FCGI_GET_VALUES_RESULT: _fcgi_request_type = 10;
pub const FCGI_GET_VALUES: _fcgi_request_type = 9;
pub const FCGI_DATA: _fcgi_request_type = 8;
pub const FCGI_STDERR: _fcgi_request_type = 7;
pub const FCGI_STDOUT: _fcgi_request_type = 6;
pub const FCGI_STDIN: _fcgi_request_type = 5;
pub const FCGI_PARAMS: _fcgi_request_type = 4;
pub const FCGI_END_REQUEST: _fcgi_request_type = 3;
pub const FCGI_ABORT_REQUEST: _fcgi_request_type = 2;
pub const FCGI_BEGIN_REQUEST: _fcgi_request_type = 1;
pub type fcgi_request_type = _fcgi_request_type;
pub type fcgi_apply_func = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
pub type fcgi_request = _fcgi_request;
pub type fpm_init_return_status = ::core::ffi::c_uint;
pub const FPM_INIT_EXIT_OK: fpm_init_return_status = 2;
pub const FPM_INIT_CONTINUE: fpm_init_return_status = 1;
pub const FPM_INIT_ERROR: fpm_init_return_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_globals_s {
    pub parent_pid: pid_t,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub config: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub pid: *mut ::core::ffi::c_char,
    pub running_children: ::core::ffi::c_int,
    pub error_log_fd: ::core::ffi::c_int,
    pub log_level: ::core::ffi::c_int,
    pub listening_socket: ::core::ffi::c_int,
    pub max_requests: ::core::ffi::c_int,
    pub is_child: ::core::ffi::c_int,
    pub test_successful: ::core::ffi::c_int,
    pub heartbeat: ::core::ffi::c_int,
    pub run_as_root: ::core::ffi::c_int,
    pub force_stderr: ::core::ffi::c_int,
    pub send_config_pipe: [::core::ffi::c_int; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value_s {
    pub next: *mut key_value_s,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_18 = 5;
pub const ZLOG_ERROR: C2RustUnnamed_18 = 4;
pub const ZLOG_WARNING: C2RustUnnamed_18 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_18 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_18 = 1;
pub type php_cgi_globals_struct = _php_cgi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_cgi_globals_struct {
    pub rfc2616_headers: bool,
    pub nph: bool,
    pub fix_pathinfo: bool,
    pub discard_path: bool,
    pub fcgi_script_path_encoded: bool,
    pub fcgi_logging: bool,
    pub fcgi_logging_request_started: bool,
    pub user_config_cache: HashTable,
    pub error_header: *mut ::core::ffi::c_char,
    pub fpm_config: *mut ::core::ffi::c_char,
}
pub type user_config_cache_entry = _user_config_cache_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _user_config_cache_entry {
    pub expires: time_t,
    pub user_config: *mut HashTable,
}
pub const EX_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EX_USAGE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const EX_SOFTWARE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const EX_CONFIG: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const PHP_PREFIX: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"/usr/local\0")
};
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atol(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const ZEND_COMPILE_EXTENDED_STMT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_COMPILE_EXTENDED_FCALL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_COMPILE_EXTENDED_INFO: ::core::ffi::c_int = ZEND_COMPILE_EXTENDED_STMT
    | ZEND_COMPILE_EXTENDED_FCALL;
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INI_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_INI_PERDIR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_INI_SYSTEM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_HTACCESS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_INI_PARSER_ENTRY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STDOUT_FILENO: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_sort(
    mut ht: *mut HashTable,
    mut compare_func: bucket_compare_func_t,
    mut renumber: bool,
) {
    zend_hash_sort_ex(
        ht,
        Some(
            zend_sort
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                    compare_func_t,
                    swap_func_t,
                ) -> (),
        ),
        compare_func,
        renumber,
    );
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_ptr(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_0 };
}
pub const PHP_INI_PERDIR: ::core::ffi::c_int = ZEND_INI_PERDIR;
pub const PHP_INI_STAGE_HTACCESS: ::core::ffi::c_int = ZEND_INI_STAGE_HTACCESS;
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const SAPI_HEADER_SENT_SUCCESSFULLY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
pub const ZEND_INI_SCANNER_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PARSE_ENV: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PARSE_SERVER: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const PHP_GETOPT_INVALID_ARG: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
static mut http_status_map: [http_response_status_code_pair; 49] = [
    _http_response_status_code_pair {
        code: 100 as ::core::ffi::c_int,
        str_0: b"Continue\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 101 as ::core::ffi::c_int,
        str_0: b"Switching Protocols\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 200 as ::core::ffi::c_int,
        str_0: b"OK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 201 as ::core::ffi::c_int,
        str_0: b"Created\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 202 as ::core::ffi::c_int,
        str_0: b"Accepted\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 203 as ::core::ffi::c_int,
        str_0: b"Non-Authoritative Information\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 204 as ::core::ffi::c_int,
        str_0: b"No Content\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 205 as ::core::ffi::c_int,
        str_0: b"Reset Content\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 206 as ::core::ffi::c_int,
        str_0: b"Partial Content\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 300 as ::core::ffi::c_int,
        str_0: b"Multiple Choices\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 301 as ::core::ffi::c_int,
        str_0: b"Moved Permanently\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 302 as ::core::ffi::c_int,
        str_0: b"Found\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 303 as ::core::ffi::c_int,
        str_0: b"See Other\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 304 as ::core::ffi::c_int,
        str_0: b"Not Modified\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 305 as ::core::ffi::c_int,
        str_0: b"Use Proxy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 307 as ::core::ffi::c_int,
        str_0: b"Temporary Redirect\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 308 as ::core::ffi::c_int,
        str_0: b"Permanent Redirect\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 400 as ::core::ffi::c_int,
        str_0: b"Bad Request\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 401 as ::core::ffi::c_int,
        str_0: b"Unauthorized\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 402 as ::core::ffi::c_int,
        str_0: b"Payment Required\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 403 as ::core::ffi::c_int,
        str_0: b"Forbidden\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 404 as ::core::ffi::c_int,
        str_0: b"Not Found\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 405 as ::core::ffi::c_int,
        str_0: b"Method Not Allowed\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 406 as ::core::ffi::c_int,
        str_0: b"Not Acceptable\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 407 as ::core::ffi::c_int,
        str_0: b"Proxy Authentication Required\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 408 as ::core::ffi::c_int,
        str_0: b"Request Timeout\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 409 as ::core::ffi::c_int,
        str_0: b"Conflict\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 410 as ::core::ffi::c_int,
        str_0: b"Gone\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 411 as ::core::ffi::c_int,
        str_0: b"Length Required\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 412 as ::core::ffi::c_int,
        str_0: b"Precondition Failed\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 413 as ::core::ffi::c_int,
        str_0: b"Request Entity Too Large\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 414 as ::core::ffi::c_int,
        str_0: b"Request-URI Too Long\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 415 as ::core::ffi::c_int,
        str_0: b"Unsupported Media Type\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 416 as ::core::ffi::c_int,
        str_0: b"Requested Range Not Satisfiable\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 417 as ::core::ffi::c_int,
        str_0: b"Expectation Failed\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 426 as ::core::ffi::c_int,
        str_0: b"Upgrade Required\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 428 as ::core::ffi::c_int,
        str_0: b"Precondition Required\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 429 as ::core::ffi::c_int,
        str_0: b"Too Many Requests\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 431 as ::core::ffi::c_int,
        str_0: b"Request Header Fields Too Large\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 451 as ::core::ffi::c_int,
        str_0: b"Unavailable For Legal Reasons\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 500 as ::core::ffi::c_int,
        str_0: b"Internal Server Error\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 501 as ::core::ffi::c_int,
        str_0: b"Not Implemented\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 502 as ::core::ffi::c_int,
        str_0: b"Bad Gateway\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 503 as ::core::ffi::c_int,
        str_0: b"Service Unavailable\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 504 as ::core::ffi::c_int,
        str_0: b"Gateway Timeout\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 505 as ::core::ffi::c_int,
        str_0: b"HTTP Version Not Supported\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 506 as ::core::ffi::c_int,
        str_0: b"Variant Also Negotiates\0" as *const u8 as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 511 as ::core::ffi::c_int,
        str_0: b"Network Authentication Required\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    _http_response_status_code_pair {
        code: 0 as ::core::ffi::c_int,
        str_0: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
pub const FPM_EXIT_OK: ::core::ffi::c_int = EX_OK;
pub const FPM_EXIT_USAGE: ::core::ffi::c_int = EX_USAGE;
pub const FPM_EXIT_SOFTWARE: ::core::ffi::c_int = EX_SOFTWARE;
pub const FPM_EXIT_CONFIG: ::core::ffi::c_int = EX_CONFIG;
static mut arginfo_fastcgi_finish_request: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_apache_request_headers: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut arginfo_fpm_get_status: [zend_internal_arg_info; 1] = [_zend_internal_arg_info {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    type_0: zend_type {
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        type_mask: 0,
    },
    default_value: ::core::ptr::null::<::core::ffi::c_char>(),
}; 1];
static mut ext_functions: [zend_function_entry; 5] = [_zend_function_entry {
    fname: ::core::ptr::null::<::core::ffi::c_char>(),
    handler: None,
    arg_info: ::core::ptr::null::<_zend_internal_arg_info>(),
    num_args: 0,
    flags: 0,
    frameless_function_infos: ::core::ptr::null::<zend_frameless_function_info>(),
    doc_comment: ::core::ptr::null::<::core::ffi::c_char>(),
}; 5];
static mut php_php_import_environment_variables: Option<
    unsafe extern "C" fn(*mut zval) -> (),
> = None;
static mut parent: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut request_body_fd: ::core::ffi::c_int = 0;
static mut fpm_is_running: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut php_optarg: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut php_optind: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut OPTIONS: [opt_struct; 18] = [
    _opt_struct {
        opt_char: 'c' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"php-ini\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'd' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"define\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'e' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"profile-info\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'h' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"help\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'i' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"info\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'm' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"modules\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'n' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"no-php-ini\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: '?' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"usage\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'v' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"version\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'y' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"fpm-config\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 't' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"test\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'p' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"prefix\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'g' as i32 as ::core::ffi::c_char,
        need_param: 1 as ::core::ffi::c_int,
        opt_name: b"pid\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'R' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"allow-to-run-as-root\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'D' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"daemonize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'F' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"nodaemonize\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: 'O' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: b"force-stderr\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    _opt_struct {
        opt_char: '-' as i32 as ::core::ffi::c_char,
        need_param: 0 as ::core::ffi::c_int,
        opt_name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    },
];
unsafe extern "C" fn user_config_cache_entry_dtor(mut el: *mut zval) {
    let mut entry: *mut user_config_cache_entry = (*el).value.ptr
        as *mut user_config_cache_entry;
    zend_hash_destroy((*entry).user_config);
    free((*entry).user_config as *mut ::core::ffi::c_void);
    free(entry as *mut ::core::ffi::c_void);
}
static mut php_cgi_globals: php_cgi_globals_struct = _php_cgi_globals_struct {
    rfc2616_headers: false,
    nph: false,
    fix_pathinfo: false,
    discard_path: false,
    fcgi_script_path_encoded: false,
    fcgi_logging: false,
    fcgi_logging_request_started: false,
    user_config_cache: _zend_array {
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
    error_header: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    fpm_config: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
};
unsafe extern "C" fn module_name_cmp(
    mut f: *mut Bucket,
    mut s: *mut Bucket,
) -> ::core::ffi::c_int {
    return strcasecmp(
        (*((*f).val.value.ptr as *mut zend_module_entry)).name,
        (*((*s).val.value.ptr as *mut zend_module_entry)).name,
    );
}
unsafe extern "C" fn print_modules() {
    let mut sorted_registry: HashTable = _zend_array {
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
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<
        zend_module_entry,
    >();
    _zend_hash_init(
        &raw mut sorted_registry,
        50 as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    zend_hash_copy(&raw mut sorted_registry, &raw mut module_registry, None);
    zend_hash_sort(
        &raw mut sorted_registry,
        Some(
            module_name_cmp
                as unsafe extern "C" fn(*mut Bucket, *mut Bucket) -> ::core::ffi::c_int,
        ),
        0 as ::core::ffi::c_int != 0,
    );
    let mut __ht: *const HashTable = &raw mut sorted_registry;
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
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            module = (*_z).value.ptr as *mut zend_module_entry;
            php_printf(
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*module).name,
            );
        }
        _p = _p.offset(1);
    }
    zend_hash_destroy(&raw mut sorted_registry);
}
unsafe extern "C" fn print_extension_info(mut ext: *mut zend_extension) {
    php_printf(b"%s\n\0" as *const u8 as *const ::core::ffi::c_char, (*ext).name);
}
unsafe extern "C" fn extension_name_cmp(
    mut f: *mut *const zend_llist_element,
    mut s: *mut *const zend_llist_element,
) -> ::core::ffi::c_int {
    let mut fe: *mut zend_extension = &raw const (**f).data as *const ::core::ffi::c_char
        as *mut zend_extension;
    let mut se: *mut zend_extension = &raw const (**s).data as *const ::core::ffi::c_char
        as *mut zend_extension;
    return strcmp((*fe).name, (*se).name);
}
unsafe extern "C" fn print_extensions() {
    let mut sorted_exts: zend_llist = _zend_llist {
        head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        count: 0,
        size: 0,
        dtor: None,
        persistent: 0,
        traverse_ptr: ::core::ptr::null::<zend_llist_element>()
            as *mut zend_llist_element,
    };
    zend_llist_copy(&raw mut sorted_exts, &raw mut zend_extensions);
    sorted_exts.dtor = None;
    zend_llist_sort(
        &raw mut sorted_exts,
        Some(
            extension_name_cmp
                as unsafe extern "C" fn(
                    *mut *const zend_llist_element,
                    *mut *const zend_llist_element,
                ) -> ::core::ffi::c_int,
        ),
    );
    zend_llist_apply(
        &raw mut sorted_exts,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_extension) -> ()>,
            llist_apply_func_t,
        >(Some(print_extension_info as unsafe extern "C" fn(*mut zend_extension) -> ())),
    );
    zend_llist_destroy(&raw mut sorted_exts);
}
#[inline]
unsafe extern "C" fn sapi_cgibin_single_write(
    mut str: *const ::core::ffi::c_char,
    mut str_length: uint32_t,
) -> size_t {
    let mut ret: ssize_t = 0;
    if php_zend_type_core::value_is_nonzero(fpm_is_running) {
        let mut request: *mut fcgi_request = sapi_globals.server_context
            as *mut fcgi_request;
        ret = fcgi_write(request, FCGI_STDOUT, str, str_length as ::core::ffi::c_int)
            as ssize_t;
        if php_zend_type_core::value_is_nonpositive(ret) {
            return 0 as size_t;
        }
        return ret as size_t;
    }
    ret = write(STDOUT_FILENO, str as *const ::core::ffi::c_void, str_length as size_t);
    if php_zend_type_core::value_is_nonpositive(ret) {
        return 0 as size_t;
    }
    return ret as size_t;
}
unsafe extern "C" fn sapi_cgibin_ub_write(
    mut str: *const ::core::ffi::c_char,
    mut str_length: size_t,
) -> size_t {
    let mut ptr: *const ::core::ffi::c_char = str;
    let mut remaining: uint32_t = str_length as uint32_t;
    let mut ret: size_t = 0;
    while php_zend_type_core::value_is_positive(remaining) {
        ret = sapi_cgibin_single_write(ptr, remaining);
        if php_zend_type_core::value_is_zero(ret) {
            php_handle_aborted_connection();
            return str_length.wrapping_sub(remaining as size_t);
        }
        ptr = ptr.offset(ret as isize);
        remaining = (remaining as size_t).wrapping_sub(ret) as uint32_t as uint32_t;
    }
    return str_length;
}
unsafe extern "C" fn sapi_cgibin_flush(mut server_context: *mut ::core::ffi::c_void) {
    if php_zend_type_core::value_is_nonzero(fpm_is_running) {
        let mut request: *mut fcgi_request = server_context as *mut fcgi_request;
        if php_zend_type_core::value_is_zero(parent) && php_zend_type_core::ptr_is_present(request.is_null()) {
            sapi_send_headers();
            if fcgi_flush(request, 0 as ::core::ffi::c_int) == 0 {
                php_handle_aborted_connection();
            }
        }
        return;
    }
    if fflush(stdout) == EOF {
        php_handle_aborted_connection();
    }
}
pub const SAPI_CGI_MAX_HEADER_LENGTH: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
unsafe extern "C" fn sapi_cgi_send_headers(
    mut sapi_headers: *mut sapi_headers_struct,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut h: *mut sapi_header_struct = ::core::ptr::null_mut::<sapi_header_struct>();
    let mut pos: zend_llist_position = ::core::ptr::null_mut::<zend_llist_element>();
    let mut ignore_status: bool = 0 as ::core::ffi::c_int != 0;
    let mut response_status: ::core::ffi::c_int = sapi_globals
        .sapi_headers
        .http_response_code;
    if sapi_globals.request_info.no_headers as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int
    {
        return SAPI_HEADER_SENT_SUCCESSFULLY;
    }
    if php_zend_type_core::value_is_nonzero(php_cgi_globals.nph as ::core::ffi::c_int)
        || sapi_globals.sapi_headers.http_response_code != 200 as ::core::ffi::c_int
    {
        let mut len: ::core::ffi::c_int = 0;
        let mut has_status: bool = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::value_is_nonzero(php_cgi_globals.rfc2616_headers as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present(sapi_globals.sapi_headers.http_status_line.is_null())
        {
            let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            len = ap_php_slprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                SAPI_CGI_MAX_HEADER_LENGTH as size_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                sapi_globals.sapi_headers.http_status_line,
            );
            s = strchr(sapi_globals.sapi_headers.http_status_line, ' ' as i32);
            if php_zend_type_core::ptr_is_present(s.is_null()) {
                response_status = atoi(s.offset(1 as ::core::ffi::c_int as isize));
            }
            if len > SAPI_CGI_MAX_HEADER_LENGTH {
                len = SAPI_CGI_MAX_HEADER_LENGTH;
            }
        } else {
            let mut s_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if php_zend_type_core::ptr_is_present(sapi_globals.sapi_headers.http_status_line.is_null())
                && {
                    s_0 = strchr(sapi_globals.sapi_headers.http_status_line, ' ' as i32);
                    php_zend_type_core::ptr_is_present(s_0.is_null())
                }
                && s_0.offset_from(sapi_globals.sapi_headers.http_status_line)
                    as ::core::ffi::c_long >= 5 as ::core::ffi::c_long
                && strncasecmp(
                    sapi_globals.sapi_headers.http_status_line,
                    b"HTTP/\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                len = ap_php_slprintf(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                    b"Status:%s\0" as *const u8 as *const ::core::ffi::c_char,
                    s_0,
                );
                response_status = atoi(s_0.offset(1 as ::core::ffi::c_int as isize));
            } else {
                h = zend_llist_get_first_ex(
                    &raw mut (*sapi_headers).headers,
                    &raw mut pos,
                ) as *mut sapi_header_struct;
                while php_zend_type_core::ptr_is_present(h.is_null()) {
                    if (*h).header_len
                        > (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize)
                        && strncasecmp(
                            (*h).header,
                            b"Status:\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0 as ::core::ffi::c_int
                    {
                        has_status = 1 as ::core::ffi::c_int != 0;
                        break;
                    } else {
                        h = zend_llist_get_next_ex(
                            &raw mut (*sapi_headers).headers,
                            &raw mut pos,
                        ) as *mut sapi_header_struct;
                    }
                }
                if !has_status {
                    let mut err: *mut http_response_status_code_pair = &raw const http_status_map
                        as *const http_response_status_code_pair
                        as *mut http_response_status_code_pair;
                    while (*err).code != 0 as ::core::ffi::c_int {
                        if (*err).code == sapi_globals.sapi_headers.http_response_code {
                            break;
                        }
                        err = err.offset(1);
                    }
                    if php_zend_type_core::ptr_is_present((*err).str_0.is_null()) {
                        len = ap_php_slprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                as size_t,
                            b"Status: %d %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            sapi_globals.sapi_headers.http_response_code,
                            (*err).str_0,
                        );
                    } else {
                        len = ap_php_slprintf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                                as size_t,
                            b"Status: %d\0" as *const u8 as *const ::core::ffi::c_char,
                            sapi_globals.sapi_headers.http_response_code,
                        );
                    }
                }
            }
        }
        if !has_status {
            php_output_write_unbuffered(
                &raw mut buf as *mut ::core::ffi::c_char,
                len as size_t,
            );
            php_output_write_unbuffered(
                b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as size_t,
            );
            ignore_status = 1 as ::core::ffi::c_int != 0;
        }
    }
    h = zend_llist_get_first_ex(&raw mut (*sapi_headers).headers, &raw mut pos)
        as *mut sapi_header_struct;
    while php_zend_type_core::ptr_is_present(h.is_null()) {
        if php_zend_type_core::value_is_nonzero((*h).header_len) {
            if (*h).header_len
                > (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize)
                && strncasecmp(
                    (*h).header,
                    b"Status:\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int
            {
                if !ignore_status {
                    ignore_status = 1 as ::core::ffi::c_int != 0;
                    php_output_write_unbuffered((*h).header, (*h).header_len);
                    php_output_write_unbuffered(
                        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                        2 as size_t,
                    );
                }
            } else if response_status == 304 as ::core::ffi::c_int
                && (*h).header_len
                    > (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                        .wrapping_sub(1 as usize)
                && strncasecmp(
                    (*h).header,
                    b"Content-Type:\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) == 0 as ::core::ffi::c_int
            {
                h = zend_llist_get_next_ex(
                    &raw mut (*sapi_headers).headers,
                    &raw mut pos,
                ) as *mut sapi_header_struct;
                continue;
            } else {
                php_output_write_unbuffered((*h).header, (*h).header_len);
                php_output_write_unbuffered(
                    b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
                    2 as size_t,
                );
            }
        }
        h = zend_llist_get_next_ex(&raw mut (*sapi_headers).headers, &raw mut pos)
            as *mut sapi_header_struct;
    }
    php_output_write_unbuffered(
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        2 as size_t,
    );
    return SAPI_HEADER_SENT_SUCCESSFULLY;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_log(
    mut type_0: ::core::ffi::c_int,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: crate::valist::VaListImpl;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    vzlog(
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        type_0,
        fmt,
        args_0.as_va_list(),
    );
}
unsafe extern "C" fn sapi_cgi_read_post(
    mut buffer: *mut ::core::ffi::c_char,
    mut count_bytes: size_t,
) -> size_t {
    let mut read_bytes: uint32_t = 0 as uint32_t;
    let mut tmp_read_bytes: ::core::ffi::c_int = 0;
    let mut remaining: size_t = (sapi_globals.request_info.content_length
        - sapi_globals.read_post_bytes as zend_long) as size_t;
    if remaining < count_bytes {
        count_bytes = remaining;
    }
    while (read_bytes as size_t) < count_bytes {
        let mut request: *mut fcgi_request = sapi_globals.server_context
            as *mut fcgi_request;
        if request_body_fd == -(1 as ::core::ffi::c_int) {
            let mut request_body_filename: *mut ::core::ffi::c_char = fcgi_quick_getenv(
                request,
                b"REQUEST_BODY_FILE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 18],
                        [::core::ffi::c_char; 18],
                    >(*b"REQUEST_BODY_FILE\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 18],
                                [::core::ffi::c_char; 18],
                            >(
                                *b"REQUEST_BODY_FILE\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 18],
                                [::core::ffi::c_char; 18],
                            >(
                                *b"REQUEST_BODY_FILE\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 18]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
            );
            if php_zend_type_core::ptr_is_present(request_body_filename.is_null())
                && php_zend_type_core::value_is_nonzero(*request_body_filename as ::core::ffi::c_int)
            {
                request_body_fd = open(request_body_filename, O_RDONLY);
                if 0 as ::core::ffi::c_int > request_body_fd {
                    zend_error(
                        E_WARNING,
                        b"REQUEST_BODY_FILE: open('%s') failed: %s (%d)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        request_body_filename,
                        strerror(*__errno_location()),
                        *__errno_location(),
                    );
                    return 0 as size_t;
                }
            }
        }
        if request_body_fd < 0 as ::core::ffi::c_int {
            tmp_read_bytes = fcgi_read(
                request,
                buffer.offset(read_bytes as isize),
                count_bytes.wrapping_sub(read_bytes as size_t) as ::core::ffi::c_int,
            );
        } else {
            tmp_read_bytes = read(
                request_body_fd,
                buffer.offset(read_bytes as isize) as *mut ::core::ffi::c_void,
                count_bytes.wrapping_sub(read_bytes as size_t),
            ) as ::core::ffi::c_int;
        }
        if tmp_read_bytes <= 0 as ::core::ffi::c_int {
            break;
        }
        read_bytes = read_bytes.wrapping_add(tmp_read_bytes as uint32_t);
    }
    return read_bytes as size_t;
}
unsafe extern "C" fn sapi_cgibin_getenv(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::value_is_nonzero(fpm_is_running) {
        let mut request: *mut fcgi_request = sapi_globals.server_context
            as *mut fcgi_request;
        return fcgi_getenv(request, name, name_len as ::core::ffi::c_int);
    }
    return getenv(name);
}
unsafe extern "C" fn sapi_cgi_read_cookies() -> *mut ::core::ffi::c_char {
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
    return fcgi_quick_getenv(
        request,
        b"HTTP_COOKIE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 12],
                [::core::ffi::c_char; 12],
            >(*b"HTTP_COOKIE\0")[3 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 12],
                        [::core::ffi::c_char; 12],
                    >(
                        *b"HTTP_COOKIE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 12],
                        [::core::ffi::c_char; 12],
                    >(
                        *b"HTTP_COOKIE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
}
unsafe extern "C" fn cgi_php_load_env_var(
    mut var: *const ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_uint,
    mut val: *mut ::core::ffi::c_char,
    mut val_len: ::core::ffi::c_uint,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut array_ptr: *mut zval = arg as *mut zval;
    let mut filter_arg: ::core::ffi::c_int = if (*array_ptr).value.arr
        == core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr
    {
        PARSE_ENV
    } else {
        PARSE_SERVER
    };
    let mut new_val_len: size_t = 0;
    if sapi_module
        .input_filter
        .expect(
            "non-null function pointer",
        )(filter_arg, var, &raw mut val, strlen(val), &raw mut new_val_len) != 0
    {
        php_register_variable_safe(var, val, new_val_len, array_ptr);
    }
}
unsafe extern "C" fn cgi_php_load_env_var_unfilterd(
    mut var: *const ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_uint,
    mut val: *mut ::core::ffi::c_char,
    mut val_len: ::core::ffi::c_uint,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut array_ptr: *mut zval = arg as *mut zval;
    php_register_variable_safe(var, val, val_len as size_t, array_ptr);
}
unsafe extern "C" fn cgi_php_load_environment_variables(mut array_ptr: *mut zval) {
    php_php_import_environment_variables.expect("non-null function pointer")(array_ptr);
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
    fcgi_loadenv(
        request,
        Some(
            cgi_php_load_env_var_unfilterd
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        array_ptr,
    );
}
unsafe extern "C" fn cgi_php_import_environment_variables(mut array_ptr: *mut zval) {
    let mut request: *mut fcgi_request = ::core::ptr::null_mut::<fcgi_request>();
    if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval)
            .offset(4 as ::core::ffi::c_int as isize) as *mut zval,
    ) as ::core::ffi::c_int == IS_ARRAY
        && (*array_ptr).value.arr
            != core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr
        && zend_hash_num_elements(
            core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr,
        ) > 0 as uint32_t
    {
        zend_array_destroy((*array_ptr).value.arr as *mut HashTable);
        (*array_ptr).value.arr = zend_array_dup(
            core_globals.http_globals[4 as ::core::ffi::c_int as usize].value.arr,
        ) as *mut zend_array;
        return;
    } else if zval_get_type(
        (&raw mut core_globals.http_globals as *mut zval)
            .offset(3 as ::core::ffi::c_int as isize) as *mut zval,
    ) as ::core::ffi::c_int == IS_ARRAY
        && (*array_ptr).value.arr
            != core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr
        && zend_hash_num_elements(
            core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr,
        ) > 0 as uint32_t
    {
        zend_array_destroy((*array_ptr).value.arr as *mut HashTable);
        (*array_ptr).value.arr = zend_array_dup(
            core_globals.http_globals[3 as ::core::ffi::c_int as usize].value.arr,
        ) as *mut zend_array;
        return;
    }
    php_php_import_environment_variables.expect("non-null function pointer")(array_ptr);
    request = sapi_globals.server_context as *mut fcgi_request;
    fcgi_loadenv(
        request,
        Some(
            cgi_php_load_env_var
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        array_ptr,
    );
}
unsafe extern "C" fn sapi_cgi_register_variables(mut track_vars_array: *mut zval) {
    let mut php_self_len: size_t = 0;
    let mut php_self: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    php_import_environment_variables
        .expect("non-null function pointer")(track_vars_array);
    if php_cgi_globals.fix_pathinfo {
        let mut script_name: *mut ::core::ffi::c_char = sapi_globals
            .request_info
            .request_uri;
        let mut script_name_len: ::core::ffi::c_uint = (if php_zend_type_core::ptr_is_present(script_name.is_null()) {
            strlen(script_name)
        } else {
            0 as size_t
        }) as ::core::ffi::c_uint;
        let mut path_info: *mut ::core::ffi::c_char = sapi_cgibin_getenv(
            b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        let mut path_info_len: ::core::ffi::c_uint = (if php_zend_type_core::ptr_is_present(path_info.is_null()) {
            strlen(path_info)
        } else {
            0 as size_t
        }) as ::core::ffi::c_uint;
        php_self_len = script_name_len.wrapping_add(path_info_len) as size_t;
        php_self = (if 0 != 0 {
            if php_self_len.wrapping_add(1 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if php_self_len.wrapping_add(1 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if php_self_len.wrapping_add(1 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if php_self_len.wrapping_add(1 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if php_self_len.wrapping_add(1 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if php_self_len.wrapping_add(1 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if php_self_len.wrapping_add(1 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if php_self_len.wrapping_add(1 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if php_self_len.wrapping_add(1 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if php_self_len.wrapping_add(1 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if php_self_len.wrapping_add(1 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if php_self_len.wrapping_add(1 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if php_self_len.wrapping_add(1 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if php_self_len.wrapping_add(1 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if php_self_len.wrapping_add(1 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if php_self_len.wrapping_add(1 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if php_self_len.wrapping_add(1 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if php_self_len.wrapping_add(1 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if php_self_len.wrapping_add(1 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if php_self_len.wrapping_add(1 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if php_self_len.wrapping_add(1 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if php_self_len.wrapping_add(1 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if php_self_len.wrapping_add(1 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if php_self_len.wrapping_add(1 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if php_self_len.wrapping_add(1 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if php_self_len.wrapping_add(1 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if php_self_len.wrapping_add(1 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if php_self_len.wrapping_add(1 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if php_self_len.wrapping_add(1 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if php_self_len.wrapping_add(1 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if php_self_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(php_self_len.wrapping_add(1 as size_t))
            } else {
                _emalloc_huge(php_self_len.wrapping_add(1 as size_t))
            }
        } else {
            _emalloc(php_self_len.wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(script_name.is_null()) {
            memcpy(
                php_self as *mut ::core::ffi::c_void,
                script_name as *const ::core::ffi::c_void,
                script_name_len.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
            );
        }
        if php_zend_type_core::ptr_is_present(path_info.is_null()) {
            memcpy(
                php_self.offset(script_name_len as isize) as *mut ::core::ffi::c_void,
                path_info as *const ::core::ffi::c_void,
                path_info_len.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
            );
        }
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut php_self,
            php_self_len,
            &raw mut php_self_len,
        ) != 0
        {
            php_register_variable_safe(
                b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
                php_self,
                php_self_len,
                track_vars_array,
            );
        }
        _efree(php_self as *mut ::core::ffi::c_void);
    } else {
        php_self = (if php_zend_type_core::ptr_is_present(sapi_globals.request_info.request_uri.is_null()) {
            sapi_globals.request_info.request_uri as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        }) as *mut ::core::ffi::c_char;
        php_self_len = strlen(php_self);
        if sapi_module
            .input_filter
            .expect(
                "non-null function pointer",
            )(
            PARSE_SERVER,
            b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut php_self,
            php_self_len,
            &raw mut php_self_len,
        ) != 0
        {
            php_register_variable_safe(
                b"PHP_SELF\0" as *const u8 as *const ::core::ffi::c_char,
                php_self,
                php_self_len,
                track_vars_array,
            );
        }
    };
}
unsafe extern "C" fn sapi_cgi_log_fastcgi(
    mut level: ::core::ffi::c_int,
    mut message: *mut ::core::ffi::c_char,
    mut len: size_t,
) {
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
    if php_zend_type_core::value_is_nonzero(php_cgi_globals.fcgi_logging as ::core::ffi::c_int) && php_zend_type_core::ptr_is_present(request.is_null())
        && php_zend_type_core::ptr_is_present(message.is_null()) && php_zend_type_core::value_is_positive(len)
    {
        if php_cgi_globals.fcgi_logging_request_started {
            fcgi_write(
                request,
                FCGI_STDERR,
                b"; \0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
            );
        } else {
            php_cgi_globals.fcgi_logging_request_started = true_0 != 0;
        }
        if fcgi_write(request, FCGI_STDERR, message, len as ::core::ffi::c_int)
            < 0 as ::core::ffi::c_int
        {
            php_handle_aborted_connection();
        }
    }
}
unsafe extern "C" fn sapi_cgi_log_message(
    mut message: *const ::core::ffi::c_char,
    mut syslog_type_int: ::core::ffi::c_int,
) {
    zlog_msg_ex(
        b"sapi_cgi_log_message\0" as *const u8 as *const ::core::ffi::c_char,
        631 as ::core::ffi::c_int,
        ZLOG_NOTICE as ::core::ffi::c_int,
        b"PHP message: \0" as *const u8 as *const ::core::ffi::c_char,
        message,
    );
}
unsafe extern "C" fn php_cgi_ini_activate_user_config(
    mut path: *mut ::core::ffi::c_char,
    mut path_len: ::core::ffi::c_int,
    mut doc_root: *const ::core::ffi::c_char,
    mut doc_root_len: ::core::ffi::c_int,
) {
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut request_time: time_t = sapi_get_request_time() as time_t;
    let mut entry: *mut user_config_cache_entry = zend_hash_str_find_ptr(
        &raw mut php_cgi_globals.user_config_cache,
        path,
        path_len as size_t,
    ) as *mut user_config_cache_entry;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        entry = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<user_config_cache_entry>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<user_config_cache_entry>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 16 as usize
            {
                _emalloc_16()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 24 as usize
            {
                _emalloc_24()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 32 as usize
            {
                _emalloc_32()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 40 as usize
            {
                _emalloc_40()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 48 as usize
            {
                _emalloc_48()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 56 as usize
            {
                _emalloc_56()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 64 as usize
            {
                _emalloc_64()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 80 as usize
            {
                _emalloc_80()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 96 as usize
            {
                _emalloc_96()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 112 as usize
            {
                _emalloc_112()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 128 as usize
            {
                _emalloc_128()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 160 as usize
            {
                _emalloc_160()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 192 as usize
            {
                _emalloc_192()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 224 as usize
            {
                _emalloc_224()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 256 as usize
            {
                _emalloc_256()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 320 as usize
            {
                _emalloc_320()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 384 as usize
            {
                _emalloc_384()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 448 as usize
            {
                _emalloc_448()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 512 as usize
            {
                _emalloc_512()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 640 as usize
            {
                _emalloc_640()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 768 as usize
            {
                _emalloc_768()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 896 as usize
            {
                _emalloc_896()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<user_config_cache_entry>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ::core::mem::size_of::<user_config_cache_entry>() as size_t,
                )
            } else {
                _emalloc_huge(
                    ::core::mem::size_of::<user_config_cache_entry>() as size_t,
                )
            }
        } else {
            _emalloc(::core::mem::size_of::<user_config_cache_entry>() as size_t)
        }) as *mut user_config_cache_entry;
        (*entry).expires = 0 as time_t;
        (*entry).user_config = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(::core::mem::size_of::<HashTable>() as size_t)
        } else if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _emalloc_1024()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _emalloc_1280()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _emalloc_1536()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _emalloc_1792()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _emalloc_2048()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _emalloc_2560()
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _emalloc_3072()
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<HashTable>() as size_t)
        }) as *mut HashTable;
        _zend_hash_init(
            (*entry).user_config,
            0 as uint32_t,
            Some(config_zval_dtor as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        zend_hash_str_update_ptr(
            &raw mut php_cgi_globals.user_config_cache,
            path,
            path_len as size_t,
            entry as *mut ::core::ffi::c_void,
        );
    }
    if request_time > (*entry).expires {
        let mut real_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut real_path_len: ::core::ffi::c_int = 0;
        let mut s1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut s2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut s_len: ::core::ffi::c_int = 0;
        zend_hash_clean((*entry).user_config);
        if !(*path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32)
        {
            real_path = tsrm_realpath(
                path,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            if php_zend_type_core::ptr_is_absent(real_path.is_null()) {
                return;
            }
            real_path_len = strlen(real_path) as ::core::ffi::c_int;
            path = real_path;
            path_len = real_path_len;
        }
        if path_len > doc_root_len {
            s1 = doc_root as *mut ::core::ffi::c_char;
            s2 = path;
            s_len = doc_root_len;
        } else {
            s1 = path;
            s2 = doc_root as *mut ::core::ffi::c_char;
            s_len = path_len;
        }
        if strncmp(s1, s2, s_len as size_t) == 0 as ::core::ffi::c_int {
            ptr = s2.offset(doc_root_len as isize);
            loop {
                ptr = strchr(ptr, DEFAULT_SLASH);
                if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                    break;
                }
                *ptr = 0 as ::core::ffi::c_char;
                php_parse_user_ini_file(
                    path,
                    core_globals.user_ini_filename,
                    (*entry).user_config,
                );
                *ptr = '/' as i32 as ::core::ffi::c_char;
                ptr = ptr.offset(1);
            }
        } else {
            php_parse_user_ini_file(
                path,
                core_globals.user_ini_filename,
                (*entry).user_config,
            );
        }
        (*entry).expires = (request_time as zend_long + core_globals.user_ini_cache_ttl)
            as time_t;
    }
    php_ini_activate_config(
        (*entry).user_config,
        PHP_INI_PERDIR,
        PHP_INI_STAGE_HTACCESS,
    );
}
unsafe extern "C" fn sapi_cgi_pre_request_init() -> ::core::ffi::c_int {
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut doc_root: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut server_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut path_len: uint32_t = 0;
    let mut doc_root_len: uint32_t = 0;
    let mut server_name_len: uint32_t = 0;
    if php_zend_type_core::ptr_is_absent(sapi_globals.request_info.path_translated.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if php_ini_has_per_host_config() {
        server_name = fcgi_quick_getenv(
            request,
            b"SERVER_NAME\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 12],
                    [::core::ffi::c_char; 12],
                >(*b"SERVER_NAME\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 12],
                            [::core::ffi::c_char; 12],
                        >(
                            *b"SERVER_NAME\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 12],
                            [::core::ffi::c_char; 12],
                        >(
                            *b"SERVER_NAME\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        if php_zend_type_core::ptr_is_present(server_name.is_null()) {
            server_name_len = strlen(server_name) as uint32_t;
            server_name = _estrndup(server_name, server_name_len as size_t);
            zend_str_tolower(server_name, server_name_len as size_t);
            php_ini_activate_per_host_config(server_name, server_name_len as size_t);
            _efree(server_name as *mut ::core::ffi::c_void);
        }
    }
    if php_zend_type_core::value_is_nonzero(php_ini_has_per_dir_config() as ::core::ffi::c_int)
        || php_zend_type_core::ptr_is_present(core_globals.user_ini_filename.is_null())
            && php_zend_type_core::value_is_nonzero(*core_globals.user_ini_filename as ::core::ffi::c_int)
    {
        path_len = strlen(sapi_globals.request_info.path_translated) as uint32_t;
        if !(*sapi_globals.request_info.path_translated.offset(path_len as isize)
            as ::core::ffi::c_int == '/' as i32)
        {
            path = (if 0 != 0 {
                if path_len.wrapping_add(2 as uint32_t) <= 8 as uint32_t {
                    _emalloc_8()
                } else if path_len.wrapping_add(2 as uint32_t) <= 16 as uint32_t {
                    _emalloc_16()
                } else if path_len.wrapping_add(2 as uint32_t) <= 24 as uint32_t {
                    _emalloc_24()
                } else if path_len.wrapping_add(2 as uint32_t) <= 32 as uint32_t {
                    _emalloc_32()
                } else if path_len.wrapping_add(2 as uint32_t) <= 40 as uint32_t {
                    _emalloc_40()
                } else if path_len.wrapping_add(2 as uint32_t) <= 48 as uint32_t {
                    _emalloc_48()
                } else if path_len.wrapping_add(2 as uint32_t) <= 56 as uint32_t {
                    _emalloc_56()
                } else if path_len.wrapping_add(2 as uint32_t) <= 64 as uint32_t {
                    _emalloc_64()
                } else if path_len.wrapping_add(2 as uint32_t) <= 80 as uint32_t {
                    _emalloc_80()
                } else if path_len.wrapping_add(2 as uint32_t) <= 96 as uint32_t {
                    _emalloc_96()
                } else if path_len.wrapping_add(2 as uint32_t) <= 112 as uint32_t {
                    _emalloc_112()
                } else if path_len.wrapping_add(2 as uint32_t) <= 128 as uint32_t {
                    _emalloc_128()
                } else if path_len.wrapping_add(2 as uint32_t) <= 160 as uint32_t {
                    _emalloc_160()
                } else if path_len.wrapping_add(2 as uint32_t) <= 192 as uint32_t {
                    _emalloc_192()
                } else if path_len.wrapping_add(2 as uint32_t) <= 224 as uint32_t {
                    _emalloc_224()
                } else if path_len.wrapping_add(2 as uint32_t) <= 256 as uint32_t {
                    _emalloc_256()
                } else if path_len.wrapping_add(2 as uint32_t) <= 320 as uint32_t {
                    _emalloc_320()
                } else if path_len.wrapping_add(2 as uint32_t) <= 384 as uint32_t {
                    _emalloc_384()
                } else if path_len.wrapping_add(2 as uint32_t) <= 448 as uint32_t {
                    _emalloc_448()
                } else if path_len.wrapping_add(2 as uint32_t) <= 512 as uint32_t {
                    _emalloc_512()
                } else if path_len.wrapping_add(2 as uint32_t) <= 640 as uint32_t {
                    _emalloc_640()
                } else if path_len.wrapping_add(2 as uint32_t) <= 768 as uint32_t {
                    _emalloc_768()
                } else if path_len.wrapping_add(2 as uint32_t) <= 896 as uint32_t {
                    _emalloc_896()
                } else if path_len.wrapping_add(2 as uint32_t) <= 1024 as uint32_t {
                    _emalloc_1024()
                } else if path_len.wrapping_add(2 as uint32_t) <= 1280 as uint32_t {
                    _emalloc_1280()
                } else if path_len.wrapping_add(2 as uint32_t) <= 1536 as uint32_t {
                    _emalloc_1536()
                } else if path_len.wrapping_add(2 as uint32_t) <= 1792 as uint32_t {
                    _emalloc_1792()
                } else if path_len.wrapping_add(2 as uint32_t) <= 2048 as uint32_t {
                    _emalloc_2048()
                } else if path_len.wrapping_add(2 as uint32_t) <= 2560 as uint32_t {
                    _emalloc_2560()
                } else if path_len.wrapping_add(2 as uint32_t) <= 3072 as uint32_t {
                    _emalloc_3072()
                } else if path_len.wrapping_add(2 as uint32_t) as size_t
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(path_len.wrapping_add(2 as uint32_t) as size_t)
                } else {
                    _emalloc_huge(path_len.wrapping_add(2 as uint32_t) as size_t)
                }
            } else {
                _emalloc(path_len.wrapping_add(2 as uint32_t) as size_t)
            }) as *mut ::core::ffi::c_char;
            memcpy(
                path as *mut ::core::ffi::c_void,
                sapi_globals.request_info.path_translated as *const ::core::ffi::c_void,
                path_len.wrapping_add(1 as uint32_t) as size_t,
            );
            path_len = zend_dirname(path, path_len as size_t) as uint32_t;
            let fresh0 = path_len;
            path_len = path_len.wrapping_add(1);
            *path.offset(fresh0 as isize) = DEFAULT_SLASH as ::core::ffi::c_char;
        } else {
            path = _estrndup(
                sapi_globals.request_info.path_translated,
                path_len as size_t,
            );
            path_len = zend_dirname(path, path_len as size_t) as uint32_t;
        }
        *path.offset(path_len as isize) = 0 as ::core::ffi::c_char;
        php_ini_activate_per_dir_config(path, path_len as size_t);
        if php_zend_type_core::ptr_is_present(core_globals.user_ini_filename.is_null())
            && php_zend_type_core::value_is_nonzero(*core_globals.user_ini_filename as ::core::ffi::c_int)
        {
            doc_root = fcgi_quick_getenv(
                request,
                b"DOCUMENT_ROOT\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 14],
                        [::core::ffi::c_char; 14],
                    >(*b"DOCUMENT_ROOT\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 14],
                                [::core::ffi::c_char; 14],
                            >(
                                *b"DOCUMENT_ROOT\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 14],
                                [::core::ffi::c_char; 14],
                            >(
                                *b"DOCUMENT_ROOT\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
            );
            if php_zend_type_core::ptr_is_present(doc_root.is_null()) {
                doc_root_len = strlen(doc_root) as uint32_t;
                if php_zend_type_core::value_is_positive(doc_root_len)
                    && *doc_root
                        .offset(doc_root_len.wrapping_sub(1 as uint32_t) as isize)
                        as ::core::ffi::c_int == '/' as i32
                {
                    doc_root_len = doc_root_len.wrapping_sub(1);
                }
                php_cgi_ini_activate_user_config(
                    path,
                    path_len as ::core::ffi::c_int,
                    doc_root,
                    doc_root_len as ::core::ffi::c_int,
                );
            }
        }
        _efree(path as *mut ::core::ffi::c_void);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn sapi_cgi_activate() -> ::core::ffi::c_int {
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn sapi_cgi_deactivate() -> ::core::ffi::c_int {
    if sapi_globals.sapi_started {
        if php_zend_type_core::value_is_zero(parent)
            && fcgi_finish_request(
                sapi_globals.server_context as *mut fcgi_request,
                0 as ::core::ffi::c_int,
            ) == 0
        {
            php_handle_aborted_connection();
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_cgi_startup(
    mut sapi_module_0: *mut sapi_module_struct,
) -> ::core::ffi::c_int {
    return php_module_startup(sapi_module_0, &raw mut cgi_module_entry)
        as ::core::ffi::c_int;
}
static mut cgi_sapi_module: sapi_module_struct = unsafe {
    _sapi_module_struct {
        name: b"fpm-fcgi\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        pretty_name: b"FPM/FastCGI\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        startup: Some(
            php_cgi_startup
                as unsafe extern "C" fn(*mut sapi_module_struct) -> ::core::ffi::c_int,
        ),
        shutdown: Some(
            php_module_shutdown_wrapper
                as unsafe extern "C" fn(*mut sapi_module_struct) -> ::core::ffi::c_int,
        ),
        activate: Some(
            sapi_cgi_activate as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        deactivate: Some(
            sapi_cgi_deactivate as unsafe extern "C" fn() -> ::core::ffi::c_int,
        ),
        ub_write: Some(
            sapi_cgibin_ub_write
                as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
        ),
        flush: Some(
            sapi_cgibin_flush as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
        ),
        get_stat: None,
        getenv: Some(
            sapi_cgibin_getenv
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> *mut ::core::ffi::c_char,
        ),
        sapi_error: Some(
            zend_error
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    *const ::core::ffi::c_char,
                    ...
                ) -> (),
        ),
        header_handler: None,
        send_headers: Some(
            sapi_cgi_send_headers
                as unsafe extern "C" fn(*mut sapi_headers_struct) -> ::core::ffi::c_int,
        ),
        send_header: None,
        read_post: Some(
            sapi_cgi_read_post
                as unsafe extern "C" fn(*mut ::core::ffi::c_char, size_t) -> size_t,
        ),
        read_cookies: Some(
            sapi_cgi_read_cookies as unsafe extern "C" fn() -> *mut ::core::ffi::c_char,
        ),
        register_server_variables: Some(
            sapi_cgi_register_variables as unsafe extern "C" fn(*mut zval) -> (),
        ),
        log_message: Some(
            sapi_cgi_log_message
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
unsafe extern "C" fn php_cgi_usage(mut argv0: *mut ::core::ffi::c_char) {
    let mut prog: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    prog = strrchr(argv0, '/' as i32);
    if php_zend_type_core::ptr_is_present(prog.is_null()) {
        prog = prog.offset(1);
    } else {
        prog = b"php\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    php_printf(
        b"Usage: %s [-n] [-e] [-h] [-i] [-m] [-v] [-t] [-p <prefix>] [-g <pid>] [-c <file>] [-d foo[=bar]] [-y <file>] [-D] [-F [-O]]\n  -c <path>|<file> Look for php.ini file in this directory\n  -n               No php.ini file will be used\n  -d foo[=bar]     Define INI entry foo with value 'bar'\n  -e               Generate extended information for debugger/profiler\n  -h               This help\n  -i               PHP information\n  -m               Show compiled in modules\n  -v               Version number\n  -p, --prefix <dir>\n                   Specify alternative prefix path to FastCGI process manager (default: %s).\n  -g, --pid <file>\n                   Specify the PID file location.\n  -y, --fpm-config <file>\n                   Specify alternative path to FastCGI process manager config file.\n  -t, --test       Test FPM configuration and exit\n  -D, --daemonize  force to run in background, and ignore daemonize option from config file\n  -F, --nodaemonize\n                   force to stay in foreground, and ignore daemonize option from config file\n  -O, --force-stderr\n                   force output to stderr in nodaemonize even if stderr is not a TTY\n  -R, --allow-to-run-as-root\n                   Allow pool to run as root (disabled by default)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        prog,
        PHP_PREFIX.as_ptr(),
    );
}
unsafe extern "C" fn is_valid_path(
    mut path: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(path.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    p = strstr(path, b"..\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        if (p == path
            || *p.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '/' as i32)
            && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
                || *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '/' as i32)
        {
            return 0 as ::core::ffi::c_int;
        }
        loop {
            p = strstr(
                p.offset(1 as ::core::ffi::c_int as isize),
                b"..\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                break;
            }
            if *p.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '/' as i32
                && (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                    || *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '/' as i32)
            {
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn init_request_info() {
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
    let mut env_script_filename: *mut ::core::ffi::c_char = fcgi_quick_getenv(
        request,
        b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 16],
                [::core::ffi::c_char; 16],
            >(*b"SCRIPT_FILENAME\0")[3 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"SCRIPT_FILENAME\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"SCRIPT_FILENAME\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
    let mut env_path_translated: *mut ::core::ffi::c_char = fcgi_quick_getenv(
        request,
        b"PATH_TRANSLATED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 16],
                [::core::ffi::c_char; 16],
            >(*b"PATH_TRANSLATED\0")[3 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"PATH_TRANSLATED\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"PATH_TRANSLATED\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
    let mut script_path_translated: *mut ::core::ffi::c_char = env_script_filename;
    let mut ini: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut apache_was_here: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(script_path_translated.is_null()) && php_zend_type_core::ptr_is_present(env_path_translated.is_null()) {
        script_path_translated = env_path_translated;
    }
    sapi_globals.request_info.path_translated = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sapi_globals.request_info.request_method = fcgi_quick_getenv(
        request,
        b"REQUEST_METHOD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 15],
                [::core::ffi::c_char; 15],
            >(*b"REQUEST_METHOD\0")[3 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 15],
                        [::core::ffi::c_char; 15],
                    >(
                        *b"REQUEST_METHOD\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 15],
                        [::core::ffi::c_char; 15],
                    >(
                        *b"REQUEST_METHOD\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
    sapi_globals.request_info.proto_num = 1000 as ::core::ffi::c_int;
    sapi_globals.request_info.query_string = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sapi_globals.request_info.request_uri = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sapi_globals.request_info.content_type = ::core::ptr::null::<::core::ffi::c_char>();
    sapi_globals.request_info.content_length = 0 as zend_long;
    sapi_globals.sapi_headers.http_response_code = 200 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(script_path_translated.is_null()) {
        let mut auth: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut content_length: *mut ::core::ffi::c_char = fcgi_quick_getenv(
            request,
            b"CONTENT_LENGTH\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 15],
                    [::core::ffi::c_char; 15],
                >(*b"CONTENT_LENGTH\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 15],
                            [::core::ffi::c_char; 15],
                        >(
                            *b"CONTENT_LENGTH\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 15],
                            [::core::ffi::c_char; 15],
                        >(
                            *b"CONTENT_LENGTH\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        let mut content_type: *mut ::core::ffi::c_char = fcgi_quick_getenv(
            request,
            b"CONTENT_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 13],
                    [::core::ffi::c_char; 13],
                >(*b"CONTENT_TYPE\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 13],
                            [::core::ffi::c_char; 13],
                        >(
                            *b"CONTENT_TYPE\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 13],
                            [::core::ffi::c_char; 13],
                        >(
                            *b"CONTENT_TYPE\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        let mut env_path_info: *mut ::core::ffi::c_char = fcgi_quick_getenv(
            request,
            b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 10],
                    [::core::ffi::c_char; 10],
                >(*b"PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 10],
                            [::core::ffi::c_char; 10],
                        >(
                            *b"PATH_INFO\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 10],
                            [::core::ffi::c_char; 10],
                        >(
                            *b"PATH_INFO\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        let mut env_script_name: *mut ::core::ffi::c_char = fcgi_quick_getenv(
            request,
            b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 12],
                    [::core::ffi::c_char; 12],
                >(*b"SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 12],
                            [::core::ffi::c_char; 12],
                        >(
                            *b"SCRIPT_NAME\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 12],
                            [::core::ffi::c_char; 12],
                        >(
                            *b"SCRIPT_NAME\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        let mut env_server_software: *mut ::core::ffi::c_char = fcgi_quick_getenv(
            request,
            b"SERVER_SOFTWARE\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 16],
                    [::core::ffi::c_char; 16],
                >(*b"SERVER_SOFTWARE\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 16],
                            [::core::ffi::c_char; 16],
                        >(
                            *b"SERVER_SOFTWARE\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 16],
                            [::core::ffi::c_char; 16],
                        >(
                            *b"SERVER_SOFTWARE\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        if php_zend_type_core::ptr_is_present(env_server_software.is_null()) && php_zend_type_core::ptr_is_present(env_script_name.is_null())
            && php_zend_type_core::ptr_is_present(env_path_info.is_null())
            && strncmp(
                env_server_software,
                b"Microsoft-IIS\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
            && strncmp(env_path_info, env_script_name, strlen(env_script_name))
                == 0 as ::core::ffi::c_int
        {
            env_path_info = fcgi_quick_putenv(
                request,
                b"ORIG_PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 15],
                        [::core::ffi::c_char; 15],
                    >(*b"ORIG_PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 15],
                                [::core::ffi::c_char; 15],
                            >(
                                *b"ORIG_PATH_INFO\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 15],
                                [::core::ffi::c_char; 15],
                            >(
                                *b"ORIG_PATH_INFO\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
                env_path_info,
            );
            env_path_info = env_path_info.offset(strlen(env_script_name) as isize);
            if php_zend_type_core::value_is_zero(*env_path_info as ::core::ffi::c_int) {
                env_path_info = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            env_path_info = fcgi_quick_putenv(
                request,
                b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 10],
                        [::core::ffi::c_char; 10],
                    >(*b"PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 10],
                                [::core::ffi::c_char; 10],
                            >(
                                *b"PATH_INFO\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 10],
                                [::core::ffi::c_char; 10],
                            >(
                                *b"PATH_INFO\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
                env_path_info,
            );
        }
        if php_zend_type_core::ptr_is_present(env_script_filename.is_null())
            && strncasecmp(
                env_script_filename,
                APACHE_PROXY_FCGI_PREFIX.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
        {
            let mut p: *mut ::core::ffi::c_char = env_script_filename
                .offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
            while *p as ::core::ffi::c_int != '\0' as i32
                && *p as ::core::ffi::c_int != '/' as i32
            {
                p = p.offset(1);
            }
            if *p as ::core::ffi::c_int != '\0' as i32 {
                memmove(
                    env_script_filename as *mut ::core::ffi::c_void,
                    p as *const ::core::ffi::c_void,
                    strlen(p).wrapping_add(1 as size_t),
                );
                apache_was_here = 1 as ::core::ffi::c_int;
            }
            p = strchr(env_script_filename, '?' as i32);
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                *p = 0 as ::core::ffi::c_char;
            }
        }
        if php_zend_type_core::ptr_is_present(env_script_filename.is_null())
            && strncasecmp(
                env_script_filename,
                APACHE_PROXY_BALANCER_PREFIX.as_ptr(),
                (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0 as ::core::ffi::c_int
        {
            let mut p_0: *mut ::core::ffi::c_char = env_script_filename
                .offset(
                    (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                        .wrapping_sub(1 as usize) as isize,
                );
            while *p_0 as ::core::ffi::c_int != '\0' as i32
                && *p_0 as ::core::ffi::c_int != '/' as i32
            {
                p_0 = p_0.offset(1);
            }
            if *p_0 as ::core::ffi::c_int != '\0' as i32 {
                memmove(
                    env_script_filename as *mut ::core::ffi::c_void,
                    p_0 as *const ::core::ffi::c_void,
                    strlen(p_0).wrapping_add(1 as size_t),
                );
                apache_was_here = 1 as ::core::ffi::c_int;
            }
            p_0 = strchr(env_script_filename, '?' as i32);
            if php_zend_type_core::ptr_is_present(p_0.is_null()) {
                *p_0 = 0 as ::core::ffi::c_char;
            }
        }
        if php_zend_type_core::value_is_nonzero(apache_was_here) && !php_cgi_globals.fcgi_script_path_encoded {
            php_raw_url_decode(env_script_filename, strlen(env_script_filename));
        }
        if php_cgi_globals.fix_pathinfo {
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
            let mut real_path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut env_redirect_url: *mut ::core::ffi::c_char = fcgi_quick_getenv(
                request,
                b"REDIRECT_URL\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 13],
                        [::core::ffi::c_char; 13],
                    >(*b"REDIRECT_URL\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 13],
                                [::core::ffi::c_char; 13],
                            >(
                                *b"REDIRECT_URL\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 13],
                                [::core::ffi::c_char; 13],
                            >(
                                *b"REDIRECT_URL\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
            );
            let mut env_document_root: *mut ::core::ffi::c_char = fcgi_quick_getenv(
                request,
                b"DOCUMENT_ROOT\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                (if ((::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                    .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                        as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                } else {
                    (((::core::mem::transmute::<
                        [u8; 14],
                        [::core::ffi::c_char; 14],
                    >(*b"DOCUMENT_ROOT\0")[3 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 14],
                                [::core::ffi::c_char; 14],
                            >(
                                *b"DOCUMENT_ROOT\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                << 4 as ::core::ffi::c_int,
                        )
                        .wrapping_add(
                            (::core::mem::transmute::<
                                [u8; 14],
                                [::core::ffi::c_char; 14],
                            >(
                                *b"DOCUMENT_ROOT\0",
                            )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                as usize)
                                .wrapping_sub(1 as usize)
                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                << 2 as ::core::ffi::c_int,
                        ) as usize)
                        .wrapping_add(
                            ::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize,
                        )
                        .wrapping_sub(1 as usize)
                }) as ::core::ffi::c_uint,
            );
            let mut orig_path_translated: *mut ::core::ffi::c_char = env_path_translated;
            let mut orig_path_info: *mut ::core::ffi::c_char = env_path_info;
            let mut orig_script_name: *mut ::core::ffi::c_char = env_script_name;
            let mut orig_script_filename: *mut ::core::ffi::c_char = env_script_filename;
            let mut script_path_translated_len: ::core::ffi::c_int = 0;
            if php_zend_type_core::ptr_is_absent(env_document_root.is_null()) && php_zend_type_core::ptr_is_present(core_globals.doc_root.is_null()) {
                env_document_root = fcgi_quick_putenv(
                    request,
                    b"DOCUMENT_ROOT\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                        .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                            as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                    } else {
                        (((::core::mem::transmute::<
                            [u8; 14],
                            [::core::ffi::c_char; 14],
                        >(*b"DOCUMENT_ROOT\0")[3 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 14],
                                    [::core::ffi::c_char; 14],
                                >(
                                    *b"DOCUMENT_ROOT\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                    << 4 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 14],
                                    [::core::ffi::c_char; 14],
                                >(
                                    *b"DOCUMENT_ROOT\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 14]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int,
                            ) as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize,
                            )
                            .wrapping_sub(1 as usize)
                    }) as ::core::ffi::c_uint,
                    core_globals.doc_root,
                );
            }
            if php_zend_type_core::value_is_zero(apache_was_here) && php_zend_type_core::ptr_is_present(env_path_translated.is_null())
                && php_zend_type_core::ptr_is_present(env_redirect_url.is_null())
                && env_path_translated != script_path_translated
                && strcmp(env_path_translated, script_path_translated)
                    != 0 as ::core::ffi::c_int
            {
                script_path_translated = env_path_translated;
                env_script_name = env_redirect_url;
            }
            if php_zend_type_core::ptr_is_present(script_path_translated.is_null())
                && {
                    script_path_translated_len = strlen(script_path_translated)
                        as ::core::ffi::c_int;
                    script_path_translated_len > 0 as ::core::ffi::c_int
                }
                && (*script_path_translated
                    .offset(
                        (script_path_translated_len - 1 as ::core::ffi::c_int) as isize,
                    ) as ::core::ffi::c_int == '/' as i32
                    || {
                        real_path = tsrm_realpath(
                            script_path_translated,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        );
                        php_zend_type_core::ptr_is_absent(real_path.is_null())
                    })
            {
                let mut pt: *mut ::core::ffi::c_char = _estrndup(
                    script_path_translated,
                    script_path_translated_len as size_t,
                );
                let mut len: ::core::ffi::c_int = script_path_translated_len;
                let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                if php_zend_type_core::ptr_is_present(pt.is_null()) {
                    loop {
                        ptr = strrchr(pt, '/' as i32);
                        if !(php_zend_type_core::ptr_is_present(ptr.is_null())
                            || {
                                ptr = strrchr(pt, '\\' as i32);
                                php_zend_type_core::ptr_is_present(ptr.is_null())
                            })
                        {
                            break;
                        }
                        *ptr = 0 as ::core::ffi::c_char;
                        if !(stat(pt, &raw mut st) == 0 as ::core::ffi::c_int
                            && st.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t)
                        {
                            continue;
                        }
                        let mut ptlen: ::core::ffi::c_int = strlen(pt)
                            as ::core::ffi::c_int;
                        let mut slen: ::core::ffi::c_int = len - ptlen;
                        let mut pilen: ::core::ffi::c_int = (if php_zend_type_core::ptr_is_present(env_path_info.is_null())
                        {
                            strlen(env_path_info)
                        } else {
                            0 as size_t
                        }) as ::core::ffi::c_int;
                        let mut tflag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        let mut path_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                            ::core::ffi::c_char,
                        >();
                        if php_zend_type_core::value_is_nonzero(apache_was_here) {
                            path_info = script_path_translated.offset(ptlen as isize);
                            tflag = (slen != 0 as ::core::ffi::c_int
                                && (php_zend_type_core::ptr_is_absent(orig_path_info.is_null())
                                    || strcmp(orig_path_info, path_info)
                                        != 0 as ::core::ffi::c_int)) as ::core::ffi::c_int;
                        } else {
                            path_info = if php_zend_type_core::ptr_is_present(env_path_info.is_null()) && pilen > slen {
                                env_path_info
                                    .offset(pilen as isize)
                                    .offset(-(slen as isize))
                            } else {
                                ::core::ptr::null_mut::<::core::ffi::c_char>()
                            };
                            tflag = (php_zend_type_core::ptr_is_present(path_info.is_null()) && orig_path_info != path_info)
                                as ::core::ffi::c_int;
                        }
                        if php_zend_type_core::value_is_nonzero(tflag) {
                            let mut decoded_path_info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            if php_zend_type_core::ptr_is_present(orig_path_info.is_null()) {
                                let mut old: ::core::ffi::c_char = 0;
                                fcgi_quick_putenv(
                                    request,
                                    b"ORIG_PATH_INFO\0" as *const u8
                                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 15],
                                            [::core::ffi::c_char; 15],
                                        >(*b"ORIG_PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 15],
                                                    [::core::ffi::c_char; 15],
                                                >(
                                                    *b"ORIG_PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 15],
                                                    [::core::ffi::c_char; 15],
                                                >(
                                                    *b"ORIG_PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    orig_path_info,
                                );
                                old = *path_info.offset(0 as ::core::ffi::c_int as isize);
                                *path_info.offset(0 as ::core::ffi::c_int as isize) = 0
                                    as ::core::ffi::c_char;
                                if php_zend_type_core::ptr_is_absent(orig_script_name.is_null())
                                    || strcmp(orig_script_name, env_path_info)
                                        != 0 as ::core::ffi::c_int
                                {
                                    if php_zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                                        fcgi_quick_putenv(
                                            request,
                                            b"ORIG_SCRIPT_NAME\0" as *const u8
                                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                            (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                as usize)
                                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                as usize)
                                                .wrapping_sub(1 as usize) < 4 as usize)
                                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                            {
                                                (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                    as ::core::ffi::c_uint)
                                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                            } else {
                                                (((::core::mem::transmute::<
                                                    [u8; 17],
                                                    [::core::ffi::c_char; 17],
                                                >(*b"ORIG_SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                                    .wrapping_add(
                                                        (::core::mem::transmute::<
                                                            [u8; 17],
                                                            [::core::ffi::c_char; 17],
                                                        >(
                                                            *b"ORIG_SCRIPT_NAME\0",
                                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                            as usize)
                                                            .wrapping_sub(1 as usize)
                                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                            << 4 as ::core::ffi::c_int,
                                                    )
                                                    .wrapping_add(
                                                        (::core::mem::transmute::<
                                                            [u8; 17],
                                                            [::core::ffi::c_char; 17],
                                                        >(
                                                            *b"ORIG_SCRIPT_NAME\0",
                                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                            as usize)
                                                            .wrapping_sub(1 as usize)
                                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                            << 2 as ::core::ffi::c_int,
                                                    ) as usize)
                                                    .wrapping_add(
                                                        ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize,
                                                    )
                                                    .wrapping_sub(1 as usize)
                                            }) as ::core::ffi::c_uint,
                                            orig_script_name,
                                        );
                                    }
                                    sapi_globals.request_info.request_uri = fcgi_quick_putenv(
                                        request,
                                        b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) < 4 as usize)
                                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                as ::core::ffi::c_uint)
                                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                        } else {
                                            (((::core::mem::transmute::<
                                                [u8; 12],
                                                [::core::ffi::c_char; 12],
                                            >(*b"SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 12],
                                                        [::core::ffi::c_char; 12],
                                                    >(
                                                        *b"SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 4 as ::core::ffi::c_int,
                                                )
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 12],
                                                        [::core::ffi::c_char; 12],
                                                    >(
                                                        *b"SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 2 as ::core::ffi::c_int,
                                                ) as usize)
                                                .wrapping_add(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                                                )
                                                .wrapping_sub(1 as usize)
                                        }) as ::core::ffi::c_uint,
                                        env_path_info,
                                    );
                                } else {
                                    sapi_globals.request_info.request_uri = orig_script_name;
                                }
                                *path_info.offset(0 as ::core::ffi::c_int as isize) = old;
                            } else if php_zend_type_core::value_is_nonzero(apache_was_here) && php_zend_type_core::ptr_is_present(env_script_name.is_null())
                            {
                                let mut decoded_path_info_len: size_t = 0 as size_t;
                                if php_cgi_globals.fcgi_script_path_encoded
                                    as ::core::ffi::c_int != 0
                                    && !strchr(path_info, '%' as i32).is_null()
                                {
                                    decoded_path_info = _estrdup(path_info);
                                    decoded_path_info_len = php_raw_url_decode(
                                        decoded_path_info,
                                        strlen(path_info),
                                    );
                                }
                                let mut snlen: size_t = strlen(env_script_name);
                                let mut env_script_file_info_start: size_t = 0 as size_t;
                                if snlen > slen as size_t
                                    && {
                                        env_script_file_info_start = snlen
                                            .wrapping_sub(slen as size_t);
                                        strcmp(
                                            env_script_name.offset(env_script_file_info_start as isize),
                                            path_info,
                                        ) == 0
                                    }
                                    || php_zend_type_core::ptr_is_present(decoded_path_info.is_null())
                                        && snlen > decoded_path_info_len
                                        && {
                                            env_script_file_info_start = snlen
                                                .wrapping_sub(decoded_path_info_len);
                                            strcmp(
                                                env_script_name.offset(env_script_file_info_start as isize),
                                                decoded_path_info,
                                            ) == 0
                                        }
                                {
                                    fcgi_quick_putenv(
                                        request,
                                        b"ORIG_SCRIPT_NAME\0" as *const u8
                                            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) < 4 as usize)
                                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                as ::core::ffi::c_uint)
                                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                        } else {
                                            (((::core::mem::transmute::<
                                                [u8; 17],
                                                [::core::ffi::c_char; 17],
                                            >(*b"ORIG_SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 17],
                                                        [::core::ffi::c_char; 17],
                                                    >(
                                                        *b"ORIG_SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 4 as ::core::ffi::c_int,
                                                )
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 17],
                                                        [::core::ffi::c_char; 17],
                                                    >(
                                                        *b"ORIG_SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 2 as ::core::ffi::c_int,
                                                ) as usize)
                                                .wrapping_add(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize,
                                                )
                                                .wrapping_sub(1 as usize)
                                        }) as ::core::ffi::c_uint,
                                        orig_script_name,
                                    );
                                    *env_script_name
                                        .offset(env_script_file_info_start as isize) = 0
                                        as ::core::ffi::c_char;
                                    sapi_globals.request_info.request_uri = fcgi_quick_putenv(
                                        request,
                                        b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize) < 4 as usize)
                                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                        {
                                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                as ::core::ffi::c_uint)
                                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                        } else {
                                            (((::core::mem::transmute::<
                                                [u8; 12],
                                                [::core::ffi::c_char; 12],
                                            >(*b"SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 12],
                                                        [::core::ffi::c_char; 12],
                                                    >(
                                                        *b"SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 4 as ::core::ffi::c_int,
                                                )
                                                .wrapping_add(
                                                    (::core::mem::transmute::<
                                                        [u8; 12],
                                                        [::core::ffi::c_char; 12],
                                                    >(
                                                        *b"SCRIPT_NAME\0",
                                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                                        as usize)
                                                        .wrapping_sub(1 as usize)
                                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                        << 2 as ::core::ffi::c_int,
                                                ) as usize)
                                                .wrapping_add(
                                                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                                                )
                                                .wrapping_sub(1 as usize)
                                        }) as ::core::ffi::c_uint,
                                        env_script_name,
                                    );
                                }
                            }
                            if php_zend_type_core::ptr_is_present(decoded_path_info.is_null()) {
                                env_path_info = fcgi_quick_putenv(
                                    request,
                                    b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 10],
                                            [::core::ffi::c_char; 10],
                                        >(*b"PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 10],
                                                    [::core::ffi::c_char; 10],
                                                >(
                                                    *b"PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 10],
                                                    [::core::ffi::c_char; 10],
                                                >(
                                                    *b"PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    decoded_path_info,
                                );
                                _efree(decoded_path_info as *mut ::core::ffi::c_void);
                            } else {
                                env_path_info = fcgi_quick_putenv(
                                    request,
                                    b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 10],
                                            [::core::ffi::c_char; 10],
                                        >(*b"PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 10],
                                                    [::core::ffi::c_char; 10],
                                                >(
                                                    *b"PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 10],
                                                    [::core::ffi::c_char; 10],
                                                >(
                                                    *b"PATH_INFO\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    path_info,
                                );
                            }
                        }
                        if php_zend_type_core::ptr_is_absent(orig_script_filename.is_null())
                            || strcmp(orig_script_filename, pt)
                                != 0 as ::core::ffi::c_int
                        {
                            if php_zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                                fcgi_quick_putenv(
                                    request,
                                    b"ORIG_SCRIPT_FILENAME\0" as *const u8
                                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_SCRIPT_FILENAME\0",
                                        )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_SCRIPT_FILENAME\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_SCRIPT_FILENAME\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    orig_script_filename,
                                );
                            }
                            script_path_translated = fcgi_quick_putenv(
                                request,
                                b"SCRIPT_FILENAME\0" as *const u8
                                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) < 4 as usize)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                } else {
                                    (((::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(*b"SCRIPT_FILENAME\0")[3 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"SCRIPT_FILENAME\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                << 4 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"SCRIPT_FILENAME\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                << 2 as ::core::ffi::c_int,
                                        ) as usize)
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                        )
                                        .wrapping_sub(1 as usize)
                                }) as ::core::ffi::c_uint,
                                pt,
                            );
                        }
                        if php_zend_type_core::ptr_is_present(env_document_root.is_null()) {
                            let mut l: ::core::ffi::c_int = strlen(env_document_root)
                                as ::core::ffi::c_int;
                            let mut path_translated_len: ::core::ffi::c_int = 0
                                as ::core::ffi::c_int;
                            let mut path_translated: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            if php_zend_type_core::value_is_nonzero(l)
                                && *env_document_root
                                    .offset((l - 1 as ::core::ffi::c_int) as isize)
                                    as ::core::ffi::c_int == '/' as i32
                            {
                                l -= 1;
                            }
                            path_translated_len = (l as size_t)
                                .wrapping_add(
                                    (if php_zend_type_core::ptr_is_present(env_path_info.is_null()) {
                                        strlen(env_path_info)
                                    } else {
                                        0 as size_t
                                    }),
                                ) as ::core::ffi::c_int;
                            path_translated = (if 0 != 0 {
                                if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 8 as ::core::ffi::c_int
                                {
                                    _emalloc_8()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 16 as ::core::ffi::c_int
                                {
                                    _emalloc_16()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 24 as ::core::ffi::c_int
                                {
                                    _emalloc_24()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 32 as ::core::ffi::c_int
                                {
                                    _emalloc_32()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 40 as ::core::ffi::c_int
                                {
                                    _emalloc_40()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 48 as ::core::ffi::c_int
                                {
                                    _emalloc_48()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 56 as ::core::ffi::c_int
                                {
                                    _emalloc_56()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 64 as ::core::ffi::c_int
                                {
                                    _emalloc_64()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 80 as ::core::ffi::c_int
                                {
                                    _emalloc_80()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 96 as ::core::ffi::c_int
                                {
                                    _emalloc_96()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 112 as ::core::ffi::c_int
                                {
                                    _emalloc_112()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 128 as ::core::ffi::c_int
                                {
                                    _emalloc_128()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 160 as ::core::ffi::c_int
                                {
                                    _emalloc_160()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 192 as ::core::ffi::c_int
                                {
                                    _emalloc_192()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 224 as ::core::ffi::c_int
                                {
                                    _emalloc_224()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 256 as ::core::ffi::c_int
                                {
                                    _emalloc_256()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 320 as ::core::ffi::c_int
                                {
                                    _emalloc_320()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 384 as ::core::ffi::c_int
                                {
                                    _emalloc_384()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 448 as ::core::ffi::c_int
                                {
                                    _emalloc_448()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 512 as ::core::ffi::c_int
                                {
                                    _emalloc_512()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 640 as ::core::ffi::c_int
                                {
                                    _emalloc_640()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 768 as ::core::ffi::c_int
                                {
                                    _emalloc_768()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 896 as ::core::ffi::c_int
                                {
                                    _emalloc_896()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 1024 as ::core::ffi::c_int
                                {
                                    _emalloc_1024()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 1280 as ::core::ffi::c_int
                                {
                                    _emalloc_1280()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 1536 as ::core::ffi::c_int
                                {
                                    _emalloc_1536()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 1792 as ::core::ffi::c_int
                                {
                                    _emalloc_1792()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 2048 as ::core::ffi::c_int
                                {
                                    _emalloc_2048()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 2560 as ::core::ffi::c_int
                                {
                                    _emalloc_2560()
                                } else if path_translated_len + 1 as ::core::ffi::c_int
                                    <= 3072 as ::core::ffi::c_int
                                {
                                    _emalloc_3072()
                                } else if (path_translated_len + 1 as ::core::ffi::c_int)
                                    as size_t <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        (path_translated_len + 1 as ::core::ffi::c_int) as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        (path_translated_len + 1 as ::core::ffi::c_int) as size_t,
                                    )
                                }
                            } else {
                                _emalloc(
                                    (path_translated_len + 1 as ::core::ffi::c_int) as size_t,
                                )
                            }) as *mut ::core::ffi::c_char;
                            memcpy(
                                path_translated as *mut ::core::ffi::c_void,
                                env_document_root as *const ::core::ffi::c_void,
                                l as size_t,
                            );
                            if php_zend_type_core::ptr_is_present(env_path_info.is_null()) {
                                memcpy(
                                    path_translated.offset(l as isize)
                                        as *mut ::core::ffi::c_void,
                                    env_path_info as *const ::core::ffi::c_void,
                                    (path_translated_len - l) as size_t,
                                );
                            }
                            *path_translated.offset(path_translated_len as isize) = '\0'
                                as i32 as ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                                fcgi_quick_putenv(
                                    request,
                                    b"ORIG_PATH_TRANSLATED\0" as *const u8
                                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_PATH_TRANSLATED\0",
                                        )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_PATH_TRANSLATED\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_PATH_TRANSLATED\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    orig_path_translated,
                                );
                            }
                            env_path_translated = fcgi_quick_putenv(
                                request,
                                b"PATH_TRANSLATED\0" as *const u8
                                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) < 4 as usize)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                } else {
                                    (((::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(*b"PATH_TRANSLATED\0")[3 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"PATH_TRANSLATED\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                << 4 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"PATH_TRANSLATED\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                << 2 as ::core::ffi::c_int,
                                        ) as usize)
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                        )
                                        .wrapping_sub(1 as usize)
                                }) as ::core::ffi::c_uint,
                                path_translated,
                            );
                            _efree(path_translated as *mut ::core::ffi::c_void);
                        } else if php_zend_type_core::ptr_is_present(env_script_name.is_null())
                            && !strstr(pt, env_script_name).is_null()
                        {
                            let mut ptlen_0: ::core::ffi::c_int = strlen(pt)
                                .wrapping_sub(strlen(env_script_name))
                                as ::core::ffi::c_int;
                            let mut path_translated_len_0: ::core::ffi::c_int = (ptlen_0
                                as size_t)
                                .wrapping_add(
                                    (if php_zend_type_core::ptr_is_present(env_path_info.is_null()) {
                                        strlen(env_path_info)
                                    } else {
                                        0 as size_t
                                    }),
                                ) as ::core::ffi::c_int;
                            let mut path_translated_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            path_translated_0 = (if 0 != 0 {
                                if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 8 as ::core::ffi::c_int
                                {
                                    _emalloc_8()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 16 as ::core::ffi::c_int
                                {
                                    _emalloc_16()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 24 as ::core::ffi::c_int
                                {
                                    _emalloc_24()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 32 as ::core::ffi::c_int
                                {
                                    _emalloc_32()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 40 as ::core::ffi::c_int
                                {
                                    _emalloc_40()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 48 as ::core::ffi::c_int
                                {
                                    _emalloc_48()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 56 as ::core::ffi::c_int
                                {
                                    _emalloc_56()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 64 as ::core::ffi::c_int
                                {
                                    _emalloc_64()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 80 as ::core::ffi::c_int
                                {
                                    _emalloc_80()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 96 as ::core::ffi::c_int
                                {
                                    _emalloc_96()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 112 as ::core::ffi::c_int
                                {
                                    _emalloc_112()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 128 as ::core::ffi::c_int
                                {
                                    _emalloc_128()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 160 as ::core::ffi::c_int
                                {
                                    _emalloc_160()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 192 as ::core::ffi::c_int
                                {
                                    _emalloc_192()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 224 as ::core::ffi::c_int
                                {
                                    _emalloc_224()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 256 as ::core::ffi::c_int
                                {
                                    _emalloc_256()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 320 as ::core::ffi::c_int
                                {
                                    _emalloc_320()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 384 as ::core::ffi::c_int
                                {
                                    _emalloc_384()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 448 as ::core::ffi::c_int
                                {
                                    _emalloc_448()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 512 as ::core::ffi::c_int
                                {
                                    _emalloc_512()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 640 as ::core::ffi::c_int
                                {
                                    _emalloc_640()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 768 as ::core::ffi::c_int
                                {
                                    _emalloc_768()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 896 as ::core::ffi::c_int
                                {
                                    _emalloc_896()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 1024 as ::core::ffi::c_int
                                {
                                    _emalloc_1024()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 1280 as ::core::ffi::c_int
                                {
                                    _emalloc_1280()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 1536 as ::core::ffi::c_int
                                {
                                    _emalloc_1536()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 1792 as ::core::ffi::c_int
                                {
                                    _emalloc_1792()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 2048 as ::core::ffi::c_int
                                {
                                    _emalloc_2048()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 2560 as ::core::ffi::c_int
                                {
                                    _emalloc_2560()
                                } else if path_translated_len_0 + 1 as ::core::ffi::c_int
                                    <= 3072 as ::core::ffi::c_int
                                {
                                    _emalloc_3072()
                                } else if (path_translated_len_0 + 1 as ::core::ffi::c_int)
                                    as size_t <= ZEND_MM_MAX_LARGE_SIZE
                                {
                                    _emalloc_large(
                                        (path_translated_len_0 + 1 as ::core::ffi::c_int) as size_t,
                                    )
                                } else {
                                    _emalloc_huge(
                                        (path_translated_len_0 + 1 as ::core::ffi::c_int) as size_t,
                                    )
                                }
                            } else {
                                _emalloc(
                                    (path_translated_len_0 + 1 as ::core::ffi::c_int) as size_t,
                                )
                            }) as *mut ::core::ffi::c_char;
                            memcpy(
                                path_translated_0 as *mut ::core::ffi::c_void,
                                pt as *const ::core::ffi::c_void,
                                ptlen_0 as size_t,
                            );
                            if php_zend_type_core::ptr_is_present(env_path_info.is_null()) {
                                memcpy(
                                    path_translated_0.offset(ptlen_0 as isize)
                                        as *mut ::core::ffi::c_void,
                                    env_path_info as *const ::core::ffi::c_void,
                                    (path_translated_len_0 - ptlen_0) as size_t,
                                );
                            }
                            *path_translated_0.offset(path_translated_len_0 as isize) = '\0'
                                as i32 as ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                                fcgi_quick_putenv(
                                    request,
                                    b"ORIG_PATH_TRANSLATED\0" as *const u8
                                        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                        as usize)
                                        .wrapping_sub(1 as usize) < 4 as usize)
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as ::core::ffi::c_uint)
                                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                    } else {
                                        (((::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_PATH_TRANSLATED\0",
                                        )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int)
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_PATH_TRANSLATED\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 4 as ::core::ffi::c_int,
                                            )
                                            .wrapping_add(
                                                (::core::mem::transmute::<
                                                    [u8; 21],
                                                    [::core::ffi::c_char; 21],
                                                >(
                                                    *b"ORIG_PATH_TRANSLATED\0",
                                                )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                                    as usize)
                                                    .wrapping_sub(1 as usize)
                                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                    << 2 as ::core::ffi::c_int,
                                            ) as usize)
                                            .wrapping_add(
                                                ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                            )
                                            .wrapping_sub(1 as usize)
                                    }) as ::core::ffi::c_uint,
                                    orig_path_translated,
                                );
                            }
                            env_path_translated = fcgi_quick_putenv(
                                request,
                                b"PATH_TRANSLATED\0" as *const u8
                                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) < 4 as usize)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                } else {
                                    (((::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(*b"PATH_TRANSLATED\0")[3 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"PATH_TRANSLATED\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                << 4 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 16],
                                                [::core::ffi::c_char; 16],
                                            >(
                                                *b"PATH_TRANSLATED\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                << 2 as ::core::ffi::c_int,
                                        ) as usize)
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                        )
                                        .wrapping_sub(1 as usize)
                                }) as ::core::ffi::c_uint,
                                path_translated_0,
                            );
                            _efree(path_translated_0 as *mut ::core::ffi::c_void);
                        }
                        break;
                    }
                } else {
                    ptr = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
                    if php_zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                        fcgi_quick_putenv(
                            request,
                            b"ORIG_SCRIPT_FILENAME\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 21],
                                    [::core::ffi::c_char; 21],
                                >(
                                    *b"ORIG_SCRIPT_FILENAME\0",
                                )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_SCRIPT_FILENAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_SCRIPT_FILENAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            orig_script_filename,
                        );
                    }
                    script_path_translated = fcgi_quick_putenv(
                        request,
                        b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                            as usize)
                            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                as ::core::ffi::c_uint)
                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                        } else {
                            (((::core::mem::transmute::<
                                [u8; 16],
                                [::core::ffi::c_char; 16],
                            >(*b"SCRIPT_FILENAME\0")[3 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(
                                        *b"SCRIPT_FILENAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                        << 4 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(
                                        *b"SCRIPT_FILENAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                        << 2 as ::core::ffi::c_int,
                                ) as usize)
                                .wrapping_add(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                )
                                .wrapping_sub(1 as usize)
                        }) as ::core::ffi::c_uint,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    sapi_globals.sapi_headers.http_response_code = 404
                        as ::core::ffi::c_int;
                }
                if php_zend_type_core::ptr_is_absent(sapi_globals.request_info.request_uri.is_null()) {
                    if php_zend_type_core::ptr_is_absent(orig_script_name.is_null())
                        || strcmp(orig_script_name, env_script_name)
                            != 0 as ::core::ffi::c_int
                    {
                        if php_zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                            fcgi_quick_putenv(
                                request,
                                b"ORIG_SCRIPT_NAME\0" as *const u8
                                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                (if ((::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) < 4 as usize)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                                } else {
                                    (((::core::mem::transmute::<
                                        [u8; 17],
                                        [::core::ffi::c_char; 17],
                                    >(*b"ORIG_SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 17],
                                                [::core::ffi::c_char; 17],
                                            >(
                                                *b"ORIG_SCRIPT_NAME\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                                << 4 as ::core::ffi::c_int,
                                        )
                                        .wrapping_add(
                                            (::core::mem::transmute::<
                                                [u8; 17],
                                                [::core::ffi::c_char; 17],
                                            >(
                                                *b"ORIG_SCRIPT_NAME\0",
                                            )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                                as usize)
                                                .wrapping_sub(1 as usize)
                                                .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                                << 2 as ::core::ffi::c_int,
                                        ) as usize)
                                        .wrapping_add(
                                            ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize,
                                        )
                                        .wrapping_sub(1 as usize)
                                }) as ::core::ffi::c_uint,
                                orig_script_name,
                            );
                        }
                        sapi_globals.request_info.request_uri = fcgi_quick_putenv(
                            request,
                            b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 12],
                                    [::core::ffi::c_char; 12],
                                >(*b"SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 12],
                                            [::core::ffi::c_char; 12],
                                        >(
                                            *b"SCRIPT_NAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 12],
                                            [::core::ffi::c_char; 12],
                                        >(
                                            *b"SCRIPT_NAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            env_script_name,
                        );
                    } else {
                        sapi_globals.request_info.request_uri = orig_script_name;
                    }
                }
                if php_zend_type_core::ptr_is_present(pt.is_null()) {
                    _efree(pt as *mut ::core::ffi::c_void);
                }
            } else {
                if php_zend_type_core::ptr_is_absent(orig_script_filename.is_null())
                    || script_path_translated != orig_script_filename
                        && strcmp(script_path_translated, orig_script_filename)
                            != 0 as ::core::ffi::c_int
                {
                    if php_zend_type_core::ptr_is_present(orig_script_filename.is_null()) {
                        fcgi_quick_putenv(
                            request,
                            b"ORIG_SCRIPT_FILENAME\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 21],
                                    [::core::ffi::c_char; 21],
                                >(
                                    *b"ORIG_SCRIPT_FILENAME\0",
                                )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_SCRIPT_FILENAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_SCRIPT_FILENAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            orig_script_filename,
                        );
                    }
                    script_path_translated = fcgi_quick_putenv(
                        request,
                        b"SCRIPT_FILENAME\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                            as usize)
                            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                as ::core::ffi::c_uint)
                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                        } else {
                            (((::core::mem::transmute::<
                                [u8; 16],
                                [::core::ffi::c_char; 16],
                            >(*b"SCRIPT_FILENAME\0")[3 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(
                                        *b"SCRIPT_FILENAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                        << 4 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 16],
                                        [::core::ffi::c_char; 16],
                                    >(
                                        *b"SCRIPT_FILENAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                        << 2 as ::core::ffi::c_int,
                                ) as usize)
                                .wrapping_add(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                )
                                .wrapping_sub(1 as usize)
                        }) as ::core::ffi::c_uint,
                        script_path_translated,
                    );
                }
                if php_zend_type_core::value_is_zero(apache_was_here) && php_zend_type_core::ptr_is_present(env_redirect_url.is_null()) {
                    if php_zend_type_core::ptr_is_present(orig_path_info.is_null()) {
                        fcgi_quick_putenv(
                            request,
                            b"ORIG_PATH_INFO\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 15],
                                    [::core::ffi::c_char; 15],
                                >(*b"ORIG_PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 15],
                                            [::core::ffi::c_char; 15],
                                        >(
                                            *b"ORIG_PATH_INFO\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 15],
                                            [::core::ffi::c_char; 15],
                                        >(
                                            *b"ORIG_PATH_INFO\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            orig_path_info,
                        );
                        fcgi_quick_putenv(
                            request,
                            b"PATH_INFO\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(*b"PATH_INFO\0")[3 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 10],
                                            [::core::ffi::c_char; 10],
                                        >(
                                            *b"PATH_INFO\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 10],
                                            [::core::ffi::c_char; 10],
                                        >(
                                            *b"PATH_INFO\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        );
                    }
                    if php_zend_type_core::ptr_is_present(orig_path_translated.is_null()) {
                        fcgi_quick_putenv(
                            request,
                            b"ORIG_PATH_TRANSLATED\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 21],
                                    [::core::ffi::c_char; 21],
                                >(
                                    *b"ORIG_PATH_TRANSLATED\0",
                                )[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_PATH_TRANSLATED\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 21],
                                            [::core::ffi::c_char; 21],
                                        >(
                                            *b"ORIG_PATH_TRANSLATED\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 21]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            orig_path_translated,
                        );
                        fcgi_quick_putenv(
                            request,
                            b"PATH_TRANSLATED\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 16],
                                    [::core::ffi::c_char; 16],
                                >(*b"PATH_TRANSLATED\0")[3 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 16],
                                            [::core::ffi::c_char; 16],
                                        >(
                                            *b"PATH_TRANSLATED\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 16],
                                            [::core::ffi::c_char; 16],
                                        >(
                                            *b"PATH_TRANSLATED\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        );
                    }
                }
                if env_script_name != orig_script_name {
                    if php_zend_type_core::ptr_is_present(orig_script_name.is_null()) {
                        fcgi_quick_putenv(
                            request,
                            b"ORIG_SCRIPT_NAME\0" as *const u8
                                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                            (if ((::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                as usize)
                                .wrapping_sub(1 as usize) < 4 as usize)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                (::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                            } else {
                                (((::core::mem::transmute::<
                                    [u8; 17],
                                    [::core::ffi::c_char; 17],
                                >(*b"ORIG_SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 17],
                                            [::core::ffi::c_char; 17],
                                        >(
                                            *b"ORIG_SCRIPT_NAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                            << 4 as ::core::ffi::c_int,
                                    )
                                    .wrapping_add(
                                        (::core::mem::transmute::<
                                            [u8; 17],
                                            [::core::ffi::c_char; 17],
                                        >(
                                            *b"ORIG_SCRIPT_NAME\0",
                                        )[(::core::mem::size_of::<[::core::ffi::c_char; 17]>()
                                            as usize)
                                            .wrapping_sub(1 as usize)
                                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                            << 2 as ::core::ffi::c_int,
                                    ) as usize)
                                    .wrapping_add(
                                        ::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize,
                                    )
                                    .wrapping_sub(1 as usize)
                            }) as ::core::ffi::c_uint,
                            orig_script_name,
                        );
                    }
                    sapi_globals.request_info.request_uri = fcgi_quick_putenv(
                        request,
                        b"SCRIPT_NAME\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        (if ((::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                            as usize)
                            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            (::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                as ::core::ffi::c_uint)
                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                        } else {
                            (((::core::mem::transmute::<
                                [u8; 12],
                                [::core::ffi::c_char; 12],
                            >(*b"SCRIPT_NAME\0")[3 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 12],
                                        [::core::ffi::c_char; 12],
                                    >(
                                        *b"SCRIPT_NAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                        << 4 as ::core::ffi::c_int,
                                )
                                .wrapping_add(
                                    (::core::mem::transmute::<
                                        [u8; 12],
                                        [::core::ffi::c_char; 12],
                                    >(
                                        *b"SCRIPT_NAME\0",
                                    )[(::core::mem::size_of::<[::core::ffi::c_char; 12]>()
                                        as usize)
                                        .wrapping_sub(1 as usize)
                                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                        << 2 as ::core::ffi::c_int,
                                ) as usize)
                                .wrapping_add(
                                    ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize,
                                )
                                .wrapping_sub(1 as usize)
                        }) as ::core::ffi::c_uint,
                        env_script_name,
                    );
                } else {
                    sapi_globals.request_info.request_uri = env_script_name;
                }
                _efree(real_path as *mut ::core::ffi::c_void);
            }
        } else {
            if php_zend_type_core::ptr_is_present(env_path_info.is_null()) {
                sapi_globals.request_info.request_uri = env_path_info;
            } else {
                sapi_globals.request_info.request_uri = env_script_name;
            }
            if !php_cgi_globals.discard_path && php_zend_type_core::ptr_is_present(env_path_translated.is_null()) {
                script_path_translated = env_path_translated;
            }
        }
        if is_valid_path(script_path_translated) != 0 {
            sapi_globals.request_info.path_translated = _estrdup(script_path_translated);
        }
        sapi_globals.request_info.query_string = fcgi_quick_getenv(
            request,
            b"QUERY_STRING\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 13]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 13],
                    [::core::ffi::c_char; 13],
                >(*b"QUERY_STRING\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 13],
                            [::core::ffi::c_char; 13],
                        >(
                            *b"QUERY_STRING\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 13],
                            [::core::ffi::c_char; 13],
                        >(
                            *b"QUERY_STRING\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        sapi_globals.request_info.content_type = if php_zend_type_core::ptr_is_present(content_type.is_null()) {
            content_type as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        };
        sapi_globals.request_info.content_length = (if php_zend_type_core::ptr_is_present(content_length.is_null()) {
            atol(content_length)
        } else {
            0 as ::core::ffi::c_long
        }) as zend_long;
        auth = fcgi_quick_getenv(
            request,
            b"HTTP_AUTHORIZATION\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            (if ((::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                (::core::mem::size_of::<[::core::ffi::c_char; 19]>()
                    as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) as usize
            } else {
                (((::core::mem::transmute::<
                    [u8; 19],
                    [::core::ffi::c_char; 19],
                >(*b"HTTP_AUTHORIZATION\0")[3 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 19],
                            [::core::ffi::c_char; 19],
                        >(
                            *b"HTTP_AUTHORIZATION\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                            << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (::core::mem::transmute::<
                            [u8; 19],
                            [::core::ffi::c_char; 19],
                        >(
                            *b"HTTP_AUTHORIZATION\0",
                        )[(::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                            .wrapping_sub(1 as usize)
                            .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                            << 2 as ::core::ffi::c_int,
                    ) as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize,
                    )
                    .wrapping_sub(1 as usize)
            }) as ::core::ffi::c_uint,
        );
        php_handle_auth_data(auth);
    }
    ini = fcgi_quick_getenv(
        request,
        b"PHP_VALUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 10],
                [::core::ffi::c_char; 10],
            >(*b"PHP_VALUE\0")[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint)
                << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 10],
                        [::core::ffi::c_char; 10],
                    >(
                        *b"PHP_VALUE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 10],
                        [::core::ffi::c_char; 10],
                    >(
                        *b"PHP_VALUE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
    if php_zend_type_core::ptr_is_present(ini.is_null()) {
        let mut mode: ::core::ffi::c_int = ZEND_INI_USER;
        let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        zend_spprintf(
            &raw mut tmp,
            0 as size_t,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            ini,
        );
        zend_parse_ini_string(
            tmp,
            1 as ::core::ffi::c_int != 0,
            ZEND_INI_SCANNER_NORMAL,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                zend_ini_parser_cb_t,
            >(
                Some(
                    fastcgi_ini_parser
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut zval,
                            *mut zval,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            ),
            &raw mut mode as *mut ::core::ffi::c_void,
        );
        _efree(tmp as *mut ::core::ffi::c_void);
    }
    ini = fcgi_quick_getenv(
        request,
        b"PHP_ADMIN_VALUE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        (if ((::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) as usize
        } else {
            (((::core::mem::transmute::<
                [u8; 16],
                [::core::ffi::c_char; 16],
            >(*b"PHP_ADMIN_VALUE\0")[3 as ::core::ffi::c_int as usize]
                as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"PHP_ADMIN_VALUE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                        << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (::core::mem::transmute::<
                        [u8; 16],
                        [::core::ffi::c_char; 16],
                    >(
                        *b"PHP_ADMIN_VALUE\0",
                    )[(::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                        .wrapping_sub(1 as usize)
                        .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                        << 2 as ::core::ffi::c_int,
                ) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize,
                )
                .wrapping_sub(1 as usize)
        }) as ::core::ffi::c_uint,
    );
    if php_zend_type_core::ptr_is_present(ini.is_null()) {
        let mut mode_0: ::core::ffi::c_int = ZEND_INI_SYSTEM;
        let mut tmp_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        zend_spprintf(
            &raw mut tmp_0,
            0 as size_t,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            ini,
        );
        zend_parse_ini_string(
            tmp_0,
            1 as ::core::ffi::c_int != 0,
            ZEND_INI_SCANNER_NORMAL,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut zval,
                        *mut zval,
                        *mut zval,
                        ::core::ffi::c_int,
                        *mut ::core::ffi::c_void,
                    ) -> (),
                >,
                zend_ini_parser_cb_t,
            >(
                Some(
                    fastcgi_ini_parser
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut zval,
                            *mut zval,
                            ::core::ffi::c_int,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
            ),
            &raw mut mode_0 as *mut ::core::ffi::c_void,
        );
        _efree(tmp_0 as *mut ::core::ffi::c_void);
    }
}
pub const APACHE_PROXY_FCGI_PREFIX: [::core::ffi::c_char; 14] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"proxy:fcgi://\0")
};
pub const APACHE_PROXY_BALANCER_PREFIX: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<
        [u8; 18],
        [::core::ffi::c_char; 18],
    >(*b"proxy:balancer://\0")
};
unsafe extern "C" fn fpm_init_request(
    mut listen_fd: ::core::ffi::c_int,
) -> *mut fcgi_request {
    let mut req: *mut fcgi_request = fcgi_init_request(
        listen_fd,
        Some(fpm_request_accepting as unsafe extern "C" fn() -> ()),
        Some(fpm_request_reading_headers as unsafe extern "C" fn() -> ()),
        Some(fpm_request_finished as unsafe extern "C" fn() -> ()),
    );
    return req;
}
unsafe extern "C" fn fastcgi_ini_parser(
    mut arg1: *mut zval,
    mut arg2: *mut zval,
    mut arg3: *mut zval,
    mut callback_type: ::core::ffi::c_int,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut mode: *mut ::core::ffi::c_int = arg as *mut ::core::ffi::c_int;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut kv: key_value_s = key_value_s {
        next: ::core::ptr::null_mut::<key_value_s>(),
        key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    if php_zend_type_core::ptr_is_absent(mode.is_null()) || php_zend_type_core::ptr_is_absent(arg1.is_null()) {
        return;
    }
    if callback_type != ZEND_INI_PARSER_ENTRY {
        zlog_ex(
            b"fastcgi_ini_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1404 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Passing INI directive through FastCGI: only classic entries are allowed\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    key = &raw mut (*(*arg1).value.str_0).val as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(key.is_null()) || strlen(key) < 1 as size_t {
        zlog_ex(
            b"fastcgi_ini_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1411 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Passing INI directive through FastCGI: empty key\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(arg2.is_null()) {
        value = &raw mut (*(*arg2).value.str_0).val as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        zlog_ex(
            b"fastcgi_ini_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1420 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Passing INI directive through FastCGI: empty value for key '%s'\0"
                as *const u8 as *const ::core::ffi::c_char,
            key,
        );
        return;
    }
    kv.key = key;
    kv.value = value;
    kv.next = ::core::ptr::null_mut::<key_value_s>();
    if fpm_php_apply_defines_ex(&raw mut kv, *mode) == -(1 as ::core::ffi::c_int) {
        zlog_ex(
            b"fastcgi_ini_parser\0" as *const u8 as *const ::core::ffi::c_char,
            1428 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"Passing INI directive through FastCGI: unable to set '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            key,
        );
    }
}
static mut ini_entries: [zend_ini_entry_def; 9] = [_zend_ini_entry_def {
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
}; 9];
unsafe extern "C" fn php_cgi_globals_ctor(
    mut php_cgi_globals_0: *mut php_cgi_globals_struct,
) {
    (*php_cgi_globals_0).rfc2616_headers = 0 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).nph = 0 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).fix_pathinfo = 1 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).discard_path = 0 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).fcgi_script_path_encoded = 1 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).fcgi_logging = 1 as ::core::ffi::c_int != 0;
    (*php_cgi_globals_0).fcgi_logging_request_started = false_0 != 0;
    _zend_hash_init(
        &raw mut (*php_cgi_globals_0).user_config_cache,
        0 as uint32_t,
        Some(user_config_cache_entry_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    (*php_cgi_globals_0).error_header = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*php_cgi_globals_0).fpm_config = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn zm_startup_cgi(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    php_cgi_globals_ctor(&raw mut php_cgi_globals);
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        type_0,
    );
    return SUCCESS;
}
unsafe extern "C" fn zm_shutdown_cgi(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    zend_hash_destroy(&raw mut php_cgi_globals.user_config_cache);
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
unsafe extern "C" fn zm_info_cgi(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"php-fpm\0" as *const u8 as *const ::core::ffi::c_char,
        b"active\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub unsafe extern "C" fn zif_fastcgi_finish_request(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut request: *mut fcgi_request = sapi_globals.server_context
        as *mut fcgi_request;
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
    if fcgi_is_closed(request) == 0 {
        php_output_end_all();
        php_header();
        fcgi_end(request);
        fcgi_close(request, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_apache_request_headers(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut request: *mut fcgi_request = ::core::ptr::null_mut::<fcgi_request>();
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
    request = sapi_globals.server_context as *mut fcgi_request;
    if php_zend_type_core::ptr_is_present(request.is_null()) {
        fcgi_loadenv(
            request,
            Some(
                sapi_add_request_header
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_char,
                        ::core::ffi::c_uint,
                        *mut ::core::ffi::c_void,
                    ) -> (),
            ),
            return_value,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_fpm_get_status(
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
    if fpm_status_export_to_zval(return_value) != 0 {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
}
static mut cgi_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: ::core::ptr::null::<_zend_module_dep>(),
        name: b"cgi-fcgi\0" as *const u8 as *const ::core::ffi::c_char,
        functions: &raw const ext_functions as *const _zend_function_entry,
        module_startup_func: Some(
            zm_startup_cgi
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_cgi
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: None,
        info_func: Some(
            zm_info_cgi as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_VERSION.as_ptr(),
        globals_size: 0 as size_t,
        globals_ptr: NULL_2,
        globals_ctor: None,
        globals_dtor: None,
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_2,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ret: fpm_init_return_status = FPM_INIT_ERROR;
    let mut current_block: u64;
    let mut exit_status: ::core::ffi::c_int = FPM_EXIT_OK;
    let mut c: ::core::ffi::c_int = 0;
    let mut use_extended_info: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut file_handle: zend_file_handle = _zend_file_handle {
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
    let mut orig_optind: ::core::ffi::c_int = php_optind;
    let mut orig_optarg: *mut ::core::ffi::c_char = php_optarg;
    let mut ini_builder: php_ini_builder = php_ini_builder {
        value: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        length: 0,
    };
    let mut max_requests: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut requests: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fcgi_fd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut request: *mut fcgi_request = ::core::ptr::null_mut::<fcgi_request>();
    let mut fpm_config: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fpm_prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fpm_pid: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut test_conf: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut force_daemon: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut force_stderr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut php_information: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut php_allow_to_run_as_root: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    signal(
        SIGPIPE,
        ::core::mem::transmute::<
            isize,
            __sighandler_t,
        >(1 as ::core::ffi::c_int as isize),
    );
    if 0 as ::core::ffi::c_int > fpm_signals_init_mask()
        || 0 as ::core::ffi::c_int > fpm_signals_block()
    {
        zlog_ex(
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
            1594 as ::core::ffi::c_int,
            ZLOG_WARNING as ::core::ffi::c_int,
            b"Could die in the case of too early reload signal\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    zlog_ex(
        b"main\0" as *const u8 as *const ::core::ffi::c_char,
        1596 as ::core::ffi::c_int,
        ZLOG_DEBUG as ::core::ffi::c_int,
        b"Blocked some signals\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_signal_startup();
    sapi_startup(&raw mut cgi_sapi_module);
    cgi_sapi_module.php_ini_path_override = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    cgi_sapi_module.php_ini_ignore_cwd = 1 as ::core::ffi::c_int;
    cgi_sapi_module.pre_request_init = Some(
        sapi_cgi_pre_request_init as unsafe extern "C" fn() -> ::core::ffi::c_int,
    ) as Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
    fcgi_init();
    php_ini_builder_init(&raw mut ini_builder);
    loop {
        c = php_getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            &raw const OPTIONS as *const opt_struct,
            &raw mut php_optarg,
            &raw mut php_optind,
            0 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
        );
        if !(c != -(1 as ::core::ffi::c_int)) {
            current_block = 2706659501864706830;
            break;
        }
        match c {
            99 => {
                if php_zend_type_core::ptr_is_present(cgi_sapi_module.php_ini_path_override.is_null()) {
                    free(
                        cgi_sapi_module.php_ini_path_override as *mut ::core::ffi::c_void,
                    );
                }
                cgi_sapi_module.php_ini_path_override = strdup(php_optarg);
            }
            110 => {
                cgi_sapi_module.php_ini_ignore = 1 as ::core::ffi::c_int;
            }
            100 => {
                php_ini_builder_define(&raw mut ini_builder, php_optarg);
                cgi_sapi_module.ini_entries = php_ini_builder_finish(
                    &raw mut ini_builder,
                );
            }
            121 => {
                fpm_config = php_optarg;
            }
            112 => {
                fpm_prefix = php_optarg;
            }
            103 => {
                fpm_pid = php_optarg;
            }
            101 => {
                use_extended_info = 1 as ::core::ffi::c_int;
            }
            116 => {
                test_conf += 1;
            }
            109 => {
                cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module);
                php_output_activate();
                sapi_globals.headers_sent = 1 as ::core::ffi::c_uchar;
                php_printf(
                    b"[PHP Modules]\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                print_modules();
                php_printf(
                    b"\n[Zend Modules]\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                print_extensions();
                php_printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                php_output_end_all();
                php_output_deactivate();
                fcgi_shutdown();
                exit_status = FPM_EXIT_OK;
                current_block = 16735038139134117276;
                break;
            }
            105 => {
                php_information = 1 as ::core::ffi::c_int;
            }
            82 => {
                php_allow_to_run_as_root = 1 as ::core::ffi::c_int;
            }
            68 => {
                force_daemon = 1 as ::core::ffi::c_int;
            }
            70 => {
                force_daemon = 0 as ::core::ffi::c_int;
            }
            79 => {
                force_stderr = 1 as ::core::ffi::c_int;
            }
            118 => {
                cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module);
                if php_request_startup() as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    sapi_globals.server_context = NULL_2;
                    php_module_shutdown();
                    return FPM_EXIT_SOFTWARE;
                }
                sapi_globals.headers_sent = 1 as ::core::ffi::c_uchar;
                sapi_globals.request_info.no_headers = 1 as ::core::ffi::c_int != 0;
                php_print_version(&raw mut sapi_module);
                php_request_shutdown(::core::ptr::null_mut::<::core::ffi::c_void>());
                fcgi_shutdown();
                exit_status = FPM_EXIT_OK;
                current_block = 16735038139134117276;
                break;
            }
            104 | 63 | PHP_GETOPT_INVALID_ARG | _ => {
                cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module);
                php_output_activate();
                sapi_globals.headers_sent = 1 as ::core::ffi::c_uchar;
                php_cgi_usage(*argv.offset(0 as ::core::ffi::c_int as isize));
                php_output_end_all();
                php_output_deactivate();
                fcgi_shutdown();
                exit_status = if c != PHP_GETOPT_INVALID_ARG {
                    FPM_EXIT_OK
                } else {
                    FPM_EXIT_USAGE
                };
                current_block = 16735038139134117276;
                break;
            }
        }
    }
    match current_block {
        2706659501864706830 => {
            cgi_sapi_module.ini_entries = php_ini_builder_finish(&raw mut ini_builder);
            if php_zend_type_core::value_is_nonzero(php_information) {
                cgi_sapi_module.phpinfo_as_text = 1 as ::core::ffi::c_int;
                cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module);
                if php_request_startup() as ::core::ffi::c_int
                    == FAILURE as ::core::ffi::c_int
                {
                    sapi_globals.server_context = NULL_2;
                    php_module_shutdown();
                    return FPM_EXIT_SOFTWARE;
                }
                sapi_globals.headers_sent = 1 as ::core::ffi::c_uchar;
                sapi_globals.request_info.no_headers = 1 as ::core::ffi::c_int != 0;
                php_print_info(0xffffffff as ::core::ffi::c_uint as ::core::ffi::c_int);
                php_request_shutdown(::core::ptr::null_mut::<::core::ffi::c_void>());
                fcgi_shutdown();
                exit_status = FPM_EXIT_OK;
            } else if argc != php_optind {
                cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module);
                php_output_activate();
                sapi_globals.headers_sent = 1 as ::core::ffi::c_uchar;
                php_cgi_usage(*argv.offset(0 as ::core::ffi::c_int as isize));
                php_output_end_all();
                php_output_deactivate();
                fcgi_shutdown();
                exit_status = FPM_EXIT_USAGE;
            } else {
                php_optind = orig_optind;
                php_optarg = orig_optarg;
                cgi_sapi_module.additional_functions = ::core::ptr::null::<
                    zend_function_entry,
                >();
                cgi_sapi_module.executable_location = *argv
                    .offset(0 as ::core::ffi::c_int as isize);
                if cgi_sapi_module
                    .startup
                    .expect("non-null function pointer")(&raw mut cgi_sapi_module)
                    == FAILURE as ::core::ffi::c_int
                {
                    return FPM_EXIT_SOFTWARE;
                }
                if php_zend_type_core::value_is_nonzero(use_extended_info) {
                    compiler_globals.compiler_options
                        |= ZEND_COMPILE_EXTENDED_INFO as uint32_t;
                }
                ret = fpm_init(
                    argc,
                    argv as *mut *mut ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present(fpm_config.is_null()) {
                        fpm_config
                    } else {
                        php_cgi_globals.fpm_config
                    },
                    fpm_prefix,
                    fpm_pid,
                    test_conf,
                    php_allow_to_run_as_root,
                    force_daemon,
                    force_stderr,
                );
                if ret as ::core::ffi::c_uint
                    == FPM_INIT_ERROR as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    if fpm_globals.send_config_pipe[1 as ::core::ffi::c_int as usize]
                        != 0
                    {
                        let mut writeval: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        zlog_ex(
                            b"main\0" as *const u8 as *const ::core::ffi::c_char,
                            1793 as ::core::ffi::c_int,
                            ZLOG_DEBUG as ::core::ffi::c_int,
                            b"Sending \"0\" (error) to parent via fd=%d\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fpm_globals
                                .send_config_pipe[1 as ::core::ffi::c_int as usize],
                        );
                        ({
                            let mut __x: ssize_t = write(
                                fpm_globals
                                    .send_config_pipe[1 as ::core::ffi::c_int as usize],
                                &raw mut writeval as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            ) as ssize_t;
                        });
                        close(
                            fpm_globals
                                .send_config_pipe[1 as ::core::ffi::c_int as usize],
                        );
                    }
                    exit_status = FPM_EXIT_CONFIG;
                } else if ret as ::core::ffi::c_uint
                    == FPM_INIT_EXIT_OK as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    exit_status = FPM_EXIT_OK;
                } else {
                    if fpm_globals.send_config_pipe[1 as ::core::ffi::c_int as usize]
                        != 0
                    {
                        let mut writeval_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                        zlog_ex(
                            b"main\0" as *const u8 as *const ::core::ffi::c_char,
                            1806 as ::core::ffi::c_int,
                            ZLOG_DEBUG as ::core::ffi::c_int,
                            b"Sending \"1\" (OK) to parent via fd=%d\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fpm_globals
                                .send_config_pipe[1 as ::core::ffi::c_int as usize],
                        );
                        ({
                            let mut __x: ssize_t = write(
                                fpm_globals
                                    .send_config_pipe[1 as ::core::ffi::c_int as usize],
                                &raw mut writeval_0 as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            ) as ssize_t;
                        });
                        close(
                            fpm_globals
                                .send_config_pipe[1 as ::core::ffi::c_int as usize],
                        );
                    }
                    fpm_is_running = 1 as ::core::ffi::c_int;
                    fcgi_fd = fpm_run(&raw mut max_requests);
                    parent = 0 as ::core::ffi::c_int;
                    zlog_set_external_logger(
                        Some(
                            sapi_cgi_log_fastcgi
                                as unsafe extern "C" fn(
                                    ::core::ffi::c_int,
                                    *mut ::core::ffi::c_char,
                                    size_t,
                                ) -> (),
                        ),
                    );
                    php_php_import_environment_variables = php_import_environment_variables;
                    php_import_environment_variables = Some(
                        cgi_php_import_environment_variables
                            as unsafe extern "C" fn(*mut zval) -> (),
                    ) as Option<unsafe extern "C" fn(*mut zval) -> ()>;
                    php_load_environment_variables = Some(
                        cgi_php_load_environment_variables
                            as unsafe extern "C" fn(*mut zval) -> (),
                    ) as Option<unsafe extern "C" fn(*mut zval) -> ()>;
                    request = fpm_init_request(fcgi_fd);
                    executor_globals.bailout = ::core::ptr::null_mut::<sigjmp_buf>();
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
                        while (fcgi_accept_request(request) >= 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_int as ::core::ffi::c_long != 0
                        {
                            let mut primary_script: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            request_body_fd = -(1 as ::core::ffi::c_int);
                            sapi_globals.server_context = request
                                as *mut ::core::ffi::c_void;
                            php_cgi_globals.fcgi_logging_request_started = false_0 != 0;
                            init_request_info();
                            fpm_request_info();
                            if (php_request_startup() as ::core::ffi::c_int
                                == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                fcgi_finish_request(request, 1 as ::core::ffi::c_int);
                                sapi_globals.server_context = NULL_2;
                                php_module_shutdown();
                                return FPM_EXIT_SOFTWARE;
                            }
                            if !(php_zend_type_core::ptr_is_absent(sapi_globals.request_info.request_method.is_null())
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                            {
                                if !((fpm_status_handle_request() != 0)
                                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                                {
                                    if php_zend_type_core::ptr_is_absent(sapi_globals.request_info.path_translated.is_null())
                                        as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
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
                                            zlog_ex(
                                                b"main\0" as *const u8 as *const ::core::ffi::c_char,
                                                1858 as ::core::ffi::c_int,
                                                ZLOG_DEBUG as ::core::ffi::c_int,
                                                b"Primary script unknown\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            sapi_globals.sapi_headers.http_response_code = 404
                                                as ::core::ffi::c_int;
                                            let mut __str: *const ::core::ffi::c_char = b"File not found.\n\0"
                                                as *const u8 as *const ::core::ffi::c_char;
                                            php_output_write(__str, strlen(__str));
                                        } else {
                                            executor_globals.bailout = __orig_bailout_0;
                                        }
                                        executor_globals.bailout = __orig_bailout_0;
                                    } else if (fpm_php_limit_extensions(
                                        sapi_globals.request_info.path_translated,
                                    ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        sapi_globals.sapi_headers.http_response_code = 403
                                            as ::core::ffi::c_int;
                                        let mut __str_0: *const ::core::ffi::c_char = b"Access denied.\n\0"
                                            as *const u8 as *const ::core::ffi::c_char;
                                        php_output_write(__str_0, strlen(__str_0));
                                    } else {
                                        primary_script = _estrdup(
                                            sapi_globals.request_info.path_translated,
                                        );
                                        if (php_fopen_primary_script(&raw mut file_handle)
                                            == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0
                                        {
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
                                                zlog_ex(
                                                    b"main\0" as *const u8 as *const ::core::ffi::c_char,
                                                    1881 as ::core::ffi::c_int,
                                                    ZLOG_ERROR as ::core::ffi::c_int,
                                                    b"Unable to open primary script: %s (%s)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    primary_script,
                                                    strerror(*__errno_location()),
                                                );
                                                if *__errno_location() == EACCES {
                                                    sapi_globals.sapi_headers.http_response_code = 403
                                                        as ::core::ffi::c_int;
                                                    let mut __str_1: *const ::core::ffi::c_char = b"Access denied.\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char;
                                                    php_output_write(__str_1, strlen(__str_1));
                                                } else {
                                                    sapi_globals.sapi_headers.http_response_code = 404
                                                        as ::core::ffi::c_int;
                                                    let mut __str_2: *const ::core::ffi::c_char = b"No input file specified.\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char;
                                                    php_output_write(__str_2, strlen(__str_2));
                                                }
                                            } else {
                                                executor_globals.bailout = __orig_bailout_1;
                                            }
                                            executor_globals.bailout = __orig_bailout_1;
                                        } else {
                                            fpm_request_executing();
                                            executor_globals.exit_status = 0 as ::core::ffi::c_int;
                                            php_execute_script(&raw mut file_handle);
                                        }
                                        if !file_handle.in_list {
                                            zend_destroy_file_handle(&raw mut file_handle);
                                        }
                                    }
                                }
                            }
                            if php_zend_type_core::ptr_is_present(primary_script.is_null()) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                _efree(primary_script as *mut ::core::ffi::c_void);
                            }
                            if (request_body_fd != -(1 as ::core::ffi::c_int))
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0
                            {
                                close(request_body_fd);
                            }
                            request_body_fd = -(2 as ::core::ffi::c_int);
                            if (executor_globals.exit_status
                                == 255 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0
                            {
                                if php_zend_type_core::ptr_is_present(php_cgi_globals.error_header.is_null())
                                    && php_zend_type_core::value_is_nonzero(*php_cgi_globals.error_header as ::core::ffi::c_int)
                                    && php_zend_type_core::value_is_zero(sapi_globals.headers_sent)
                                {
                                    let mut ctr: sapi_header_line = sapi_header_line {
                                        line: ::core::ptr::null::<::core::ffi::c_char>(),
                                        line_len: 0,
                                        c2rust_unnamed: C2RustUnnamed_17 {
                                            response_code: 0,
                                        },
                                    };
                                    ctr.line = php_cgi_globals.error_header;
                                    ctr.line_len = strlen(php_cgi_globals.error_header);
                                    sapi_header_op(
                                        SAPI_HEADER_REPLACE,
                                        &raw mut ctr as *mut ::core::ffi::c_void,
                                    );
                                }
                            }
                            fpm_request_end();
                            fpm_log_write(
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            _efree(
                                sapi_globals.request_info.path_translated
                                    as *mut ::core::ffi::c_void,
                            );
                            sapi_globals.request_info.path_translated = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            php_request_shutdown(
                                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            );
                            fpm_stdio_flush_child();
                            requests += 1;
                            if !((php_zend_type_core::value_is_nonzero(max_requests) && requests == max_requests)
                                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                            {
                                continue;
                            }
                            fcgi_request_set_keep(request, 0 as ::core::ffi::c_int);
                            fcgi_finish_request(request, 0 as ::core::ffi::c_int);
                            break;
                        }
                        fcgi_destroy_request(request);
                        fcgi_shutdown();
                        if php_zend_type_core::ptr_is_present(cgi_sapi_module.php_ini_path_override.is_null()) {
                            free(
                                cgi_sapi_module.php_ini_path_override
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        php_ini_builder_deinit(&raw mut ini_builder);
                    } else {
                        executor_globals.bailout = __orig_bailout;
                        exit_status = FPM_EXIT_SOFTWARE;
                    }
                    executor_globals.bailout = __orig_bailout;
                }
            }
        }
        _ => {}
    }
    sapi_globals.server_context = NULL_2;
    php_module_shutdown();
    if php_zend_type_core::value_is_nonzero(parent) {
        sapi_shutdown();
    }
    return exit_status;
}
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_2: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const SIGPIPE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const EACCES: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub fn fpm_main_entry() {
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
    arginfo_fastcgi_finish_request = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_2,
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
    arginfo_apache_request_headers = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_2,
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
    ];
    arginfo_fpm_get_status = [
        _zend_internal_arg_info {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            type_0: zend_type {
                ptr: NULL_2,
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
    ];
    ext_functions = [
        _zend_function_entry {
            fname: b"fastcgi_finish_request\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_fastcgi_finish_request
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_fastcgi_finish_request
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
            fname: b"apache_request_headers\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                zif_apache_request_headers
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_apache_request_headers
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
            fname: b"getallheaders\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_apache_request_headers
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_apache_request_headers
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
            fname: b"fpm_get_status\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                zif_fpm_get_status
                    as unsafe extern "C" fn(*mut zend_execute_data, *mut zval) -> (),
            ),
            arg_info: &raw const arginfo_fpm_get_status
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
    ini_entries = [
        _zend_ini_entry_def {
            name: b"cgi.rfc2616_headers\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"cgi.nph\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 1 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"cgi.fix_pathinfo\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 2 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"cgi.discard_path\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 3 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fastcgi.script_path_encoded\0" as *const u8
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
            mh_arg1: 4 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fastcgi.logging\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 5 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        ::core::ffi::c_int,
                    ) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fastcgi.error_header\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 64 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"fpm.config\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 72 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut php_cgi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_2,
            mh_arg2: NULL_2,
            mh_arg3: NULL_2,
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
