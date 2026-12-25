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
pub struct _zend_fiber_stack {
    _private: [u8; 0],
}

// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)
// instead of a local copy; stable Rust has no VaListImpl and
// no VaList::arg / VaList::as_va_list (E0599).
use crate::zend_API::VaListImpl;

extern "C" {
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn zend_startup(utility_functions: *mut zend_utility_functions);
    fn zend_shutdown();
    fn zend_register_standard_ini_entries();
    fn zend_post_startup() -> zend_result;
    fn zend_set_utility_values(utility_values: *mut zend_utility_values);
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn zend_vspprintf(
        pbuf: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_vstrpprintf(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> *mut zend_string;
    fn zend_strpprintf_unchecked(
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_string;
    fn get_zend_version() -> *const ::core::ffi::c_char;
    fn zend_activate();
    fn zend_deactivate();
    fn zend_call_destructors();
    fn zend_activate_modules();
    fn zend_deactivate_modules();
    fn zend_post_deactivate_modules();
    static mut zend_post_shutdown_cb: Option<unsafe extern "C" fn() -> ()>;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_zstr(type_0: ::core::ffi::c_int, message: *mut zend_string);
    fn zend_throw_error(
        exception_ce: *mut zend_class_entry,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn shutdown_compiler();
    fn zend_init_compiler_data_structures();
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
    >;
    fn zend_execute_scripts(
        type_0: ::core::ffi::c_int,
        retval: *mut zval,
        file_count: ::core::ffi::c_int,
        ...
    ) -> zend_result;
    fn zend_execute_script(
        type_0: ::core::ffi::c_int,
        retval: *mut zval,
        file_handle: *mut zend_file_handle,
    ) -> zend_result;
    fn destroy_op_array(op_array: *mut zend_op_array);
    static mut module_registry: HashTable;
    fn zend_ini_shutdown();
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_unregister_ini_entries_ex(
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    );
    fn zend_alter_ini_entry_ex(
        name: *mut zend_string,
        new_value: *mut zend_string,
        modify_type: ::core::ffi::c_int,
        stage: ::core::ffi::c_int,
        force_change: bool,
    ) -> zend_result;
    fn display_ini_entries(module: *mut zend_module_entry);
    fn zend_ini_long(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> zend_long;
    fn zend_ini_string_ex(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
        exists: *mut bool,
    ) -> *mut ::core::ffi::c_char;
    fn zend_ini_parse_bool(str: *mut zend_string) -> bool;
    fn zend_ini_parse_quantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_long;
    fn zend_ini_parse_uquantity_warn(
        value: *mut zend_string,
        setting: *mut zend_string,
    ) -> zend_ulong;
    fn zend_ini_boolean_displayer_cb(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
    fn zend_ini_color_displayer_cb(ini_entry: *mut zend_ini_entry, type_0: ::core::ffi::c_int);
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
    fn OnUpdateLongGEZero(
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
    fn OnUpdateStr(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn OnUpdateStrNotEmpty(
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
    fn zend_register_functions(
        scope: *mut zend_class_entry,
        functions: *const zend_function_entry,
        function_table: *mut HashTable,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_register_internal_module(
        module_entry: *mut zend_module_entry,
    ) -> *mut zend_module_entry;
    fn zend_startup_modules();
    fn zend_collect_module_handlers();
    fn zend_disable_functions(function_list: *const ::core::ffi::c_char);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_set_memory_limit(memory_limit: size_t) -> zend_result;
    fn zend_set_memory_hard_limit_percent(percent: zend_long) -> zend_result;
    fn zend_alloc_in_memory_limit_error_reporting() -> bool;
    fn shutdown_memory_manager(silent: bool, full_shutdown: bool);
    fn refresh_memory_manager();
    fn zend_memory_usage(real_usage: bool) -> size_t;
    fn zend_mm_set_max_allocs(max_allocs: uint64_t);
    fn zend_mm_max_allocs_hit() -> bool;
    fn access(__name: *const ::core::ffi::c_char, __type: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn write(__fd: ::core::ffi::c_int, __buf: *const ::core::ffi::c_void, __n: size_t) -> ssize_t;
    fn chdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn getcwd(__buf: *mut ::core::ffi::c_char, __size: size_t) -> *mut ::core::ffi::c_char;
    fn zend_interned_strings_dtor();
    fn zend_interned_strings_activate();
    fn zend_interned_strings_deactivate();
    fn zend_interned_strings_switch_storage(request: bool);
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn zend_hash_add_empty_element(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn gc_globals_ctor();
    fn gc_globals_dtor();
    fn zend_signal_activate();
    fn zend_signal_deactivate();
    fn zend_stream_init_filename(
        handle: *mut zend_file_handle,
        filename: *const ::core::ffi::c_char,
    );
    fn zend_destroy_file_handle(file_handle: *mut zend_file_handle);
    fn zend_stream_init();
    fn zend_stream_shutdown();
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_binary_strncasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
        length: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_update_current_locale();
    fn zend_reset_lc_ctype_locale();
    fn zend_long_to_str(num: zend_long) -> *mut zend_string;
    fn __sigsetjmp(__env: *mut __jmp_buf_tag, __savemask: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn get_active_class_name(space: *mut *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn get_active_function_name() -> *const ::core::ffi::c_char;
    fn zend_set_timeout(seconds: zend_long, reset_signals: bool);
    fn zend_unset_timeout();
    fn zend_objects_store_mark_destructed(objects: *mut zend_objects_store);
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut le_index_ptr: ::core::ffi::c_int;
    fn zend_register_bool_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        bval: bool,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_register_double_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        dval: ::core::ffi::c_double,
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
    fn php_register_internal_extensions() -> ::core::ffi::c_int;
    fn getpwuid(__uid: __uid_t) -> *mut passwd;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_printf_to_smart_string(
        buf: *mut smart_string,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    );
    fn php_printf_to_smart_str(
        buf: *mut smart_str,
        format: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    );
    fn php_output_startup();
    fn php_output_shutdown();
    fn php_output_activate() -> ::core::ffi::c_int;
    fn php_output_deactivate();
    fn php_output_set_status(status: ::core::ffi::c_int);
    fn php_output_get_status() -> ::core::ffi::c_int;
    fn php_output_set_implicit_flush(flush: ::core::ffi::c_int);
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn php_printf(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_printf_unchecked(format: *const ::core::ffi::c_char, ...) -> size_t;
    fn php_output_end_all();
    fn php_output_discard_all();
    fn php_output_start_user(
        output_handler: *mut zval,
        chunk_size: size_t,
        flags: ::core::ffi::c_int,
    ) -> zend_result;
    fn OnChangeBrowscap(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_stat(
        stream: *mut php_stream,
        ssb: *mut php_stream_statbuf,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn php_init_stream_wrappers(module_number: ::core::ffi::c_int) -> zend_result;
    fn php_shutdown_stream_wrappers(module_number: ::core::ffi::c_int);
    fn php_shutdown_stream_hashes();
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_syslog(_: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_resolve_path(
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
        path: *const ::core::ffi::c_char,
    ) -> *mut zend_string;
    fn php_strip_url_passwd(path: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn OnUpdateBaseDir(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_init_config();
    fn php_shutdown_config();
    fn php_ini_register_extensions();
    fn cfg_get_entry_ex(name: *mut zend_string) -> *mut zval;
    fn cfg_get_long(varname: *const ::core::ffi::c_char, result: *mut zend_long) -> zend_result;
    fn virtual_cwd_activate();
    fn virtual_cwd_deactivate();
    fn virtual_chdir_file(
        path: *const ::core::ffi::c_char,
        p_chdir: Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>,
    ) -> ::core::ffi::c_int;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static mut cwd_globals: virtual_cwd_globals;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_startup_extensions();
    fn zend_init_internal_run_time_cache();
    static mut sapi_module: sapi_module_struct;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_activate();
    fn sapi_deactivate_module();
    fn sapi_deactivate_destroy();
    fn sapi_deactivate();
    fn sapi_initialize_empty_request();
    fn sapi_header_op(op: sapi_header_op_enum, arg: *mut ::core::ffi::c_void)
        -> ::core::ffi::c_int;
    fn sapi_add_header_ex(
        header_line: *const ::core::ffi::c_char,
        header_line_len: size_t,
        duplicate: bool,
        replace: bool,
    ) -> ::core::ffi::c_int;
    fn sapi_flush() -> ::core::ffi::c_int;
    fn sapi_get_stat() -> *mut zend_stat_t;
    fn sapi_getenv(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut ::core::ffi::c_char;
    fn time(__timer: *mut time_t) -> time_t;
    fn localtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn asctime_r(__tp: *const tm, __buf: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn tzset();
    fn php_clear_stat_cache(
        clear_realpath_cache: bool,
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn zend_html_puts(s: *const ::core::ffi::c_char, len: size_t);
    fn php_basic_early_rinit();
    fn php_call_shutdown_functions();
    fn php_free_shutdown_functions();
    fn php_random_bytes_ex(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        errstr: *mut ::core::ffi::c_char,
        errstr_size: size_t,
    ) -> zend_result;
    fn php_base64_decode_ex(_: *const ::core::ffi::c_uchar, _: size_t, _: bool)
        -> *mut zend_string;
    fn php_escape_html_entities_ex(
        old: *const ::core::ffi::c_uchar,
        oldlen: size_t,
        all: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        hint_charset: *const ::core::ffi::c_char,
        double_encode: bool,
        quiet: bool,
    ) -> *mut zend_string;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_format_date(
        format: *const ::core::ffi::c_char,
        format_len: size_t,
        ts: time_t,
        localtime: bool,
    ) -> *mut zend_string;
    fn php_random_bytes_insecure_for_zend(
        state: *mut zend_random_bytes_insecure_state,
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
    );
    fn php_startup_auto_globals();
    fn php_hash_environment() -> zend_result;
    fn zend_throw_error_exception(
        exception_ce: *mut zend_class_entry,
        message: *mut zend_string,
        code: zend_long,
        severity: ::core::ffi::c_int,
    ) -> *mut zend_object;
    fn zend_exception_error(
        exception: *mut zend_object,
        severity: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_trace_to_string(trace: *const HashTable, include_main: bool) -> *mut zend_string;
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
    fn zend_observer_startup();
    fn zend_observer_post_startup();
    fn zend_observer_shutdown();
    fn zend_observer_fcall_end_all();
    fn zend_startup_system_id();
    fn zend_finalize_system_id();
    fn smart_string_append_printf(dest: *mut smart_string, format: *const ::core::ffi::c_char, ...);
    fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    fn _smart_string_alloc(str: *mut smart_string, len: size_t);
    fn php_startup_sapi_content_types() -> ::core::ffi::c_int;
    fn php_startup_ticks();
    fn php_deactivate_ticks();
    fn php_shutdown_ticks(core_globals_0: *mut php_core_globals);
    fn php_run_ticks(count: ::core::ffi::c_int);
    fn _php_stream_open_wrapper_as_file(
        path: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
    ) -> *mut FILE;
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct max_align_t {
    pub __clang_max_align_nonce1: ::core::ffi::c_longlong,
    pub __clang_max_align_nonce2: u128, // was the 128-bit float type (no f128 crate)
}
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type zend_off_t = int64_t;
pub type zend_max_align_t = max_align_t;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub const ZEND_STR_LAST_KNOWN: _zend_known_string_id = 88;
pub const ZEND_STR_8_DOT_5: _zend_known_string_id = 87;
pub const ZEND_STR_8_DOT_4: _zend_known_string_id = 86;
pub const ZEND_STR_8_DOT_3: _zend_known_string_id = 85;
pub const ZEND_STR_8_DOT_2: _zend_known_string_id = 84;
pub const ZEND_STR_8_DOT_1: _zend_known_string_id = 83;
pub const ZEND_STR_8_DOT_0: _zend_known_string_id = 82;
pub const ZEND_STR_SET: _zend_known_string_id = 81;
pub const ZEND_STR_GET: _zend_known_string_id = 80;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_CONST_EXPR_PLACEHOLDER: _zend_known_string_id = 77;
pub const ZEND_STR_SENSITIVEPARAMETER: _zend_known_string_id = 76;
pub const ZEND_STR_COUNT: _zend_known_string_id = 75;
pub const ZEND_STR_AUTOGLOBAL_REQUEST: _zend_known_string_id = 74;
pub const ZEND_STR_AUTOGLOBAL_ENV: _zend_known_string_id = 73;
pub const ZEND_STR_AUTOGLOBAL_SERVER: _zend_known_string_id = 72;
pub const ZEND_STR_TRYFROM_LOWERCASE: _zend_known_string_id = 71;
pub const ZEND_STR_TRYFROM: _zend_known_string_id = 70;
pub const ZEND_STR_FROM: _zend_known_string_id = 69;
pub const ZEND_STR_CASES: _zend_known_string_id = 68;
pub const ZEND_STR_WAKEUP: _zend_known_string_id = 67;
pub const ZEND_STR_SLEEP: _zend_known_string_id = 66;
pub const ZEND_STR_PARENT: _zend_known_string_id = 65;
pub const ZEND_STR_SELF: _zend_known_string_id = 64;
pub const ZEND_STR_TRAVERSABLE: _zend_known_string_id = 63;
pub const ZEND_STR_MIXED: _zend_known_string_id = 62;
pub const ZEND_STR_NULL_LOWERCASE: _zend_known_string_id = 61;
pub const ZEND_STR_TRUE: _zend_known_string_id = 60;
pub const ZEND_STR_FALSE: _zend_known_string_id = 59;
pub const ZEND_STR_NEVER: _zend_known_string_id = 58;
pub const ZEND_STR_VOID: _zend_known_string_id = 57;
pub const ZEND_STR_ITERABLE: _zend_known_string_id = 56;
pub const ZEND_STR_CALLABLE: _zend_known_string_id = 55;
pub const ZEND_STR_FLOAT: _zend_known_string_id = 54;
pub const ZEND_STR_INT: _zend_known_string_id = 53;
pub const ZEND_STR_BOOL: _zend_known_string_id = 52;
pub const ZEND_STR_ARRAY_CAPITALIZED: _zend_known_string_id = 51;
pub const ZEND_STR_ARGC: _zend_known_string_id = 50;
pub const ZEND_STR_ARGV: _zend_known_string_id = 49;
pub const ZEND_STR_NAME: _zend_known_string_id = 48;
pub const ZEND_STR_CLOSED_RESOURCE: _zend_known_string_id = 47;
pub const ZEND_STR_RESOURCE: _zend_known_string_id = 46;
pub const ZEND_STR_ARRAY: _zend_known_string_id = 45;
pub const ZEND_STR_DOUBLE: _zend_known_string_id = 44;
pub const ZEND_STR_INTEGER: _zend_known_string_id = 43;
pub const ZEND_STR_BOOLEAN: _zend_known_string_id = 42;
pub const ZEND_STR_NULL: _zend_known_string_id = 41;
pub const ZEND_STR_FRAGMENT: _zend_known_string_id = 40;
pub const ZEND_STR_QUERY: _zend_known_string_id = 39;
pub const ZEND_STR_PATH: _zend_known_string_id = 38;
pub const ZEND_STR_PASSWORD: _zend_known_string_id = 37;
pub const ZEND_STR_PASS: _zend_known_string_id = 36;
pub const ZEND_STR_USERNAME: _zend_known_string_id = 35;
pub const ZEND_STR_USER: _zend_known_string_id = 34;
pub const ZEND_STR_PORT: _zend_known_string_id = 33;
pub const ZEND_STR_HOST: _zend_known_string_id = 32;
pub const ZEND_STR_SCHEME: _zend_known_string_id = 31;
pub const ZEND_STR_TRACE: _zend_known_string_id = 30;
pub const ZEND_STR_STRING: _zend_known_string_id = 29;
pub const ZEND_STR_SEVERITY: _zend_known_string_id = 28;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_CODE: _zend_known_string_id = 26;
pub const ZEND_STR_PREVIOUS: _zend_known_string_id = 25;
pub const ZEND_STR_MAGIC_INVOKE: _zend_known_string_id = 24;
pub const ZEND_STR_KEY: _zend_known_string_id = 23;
pub const ZEND_STR_VALUE: _zend_known_string_id = 22;
pub const ZEND_STR_THIS: _zend_known_string_id = 21;
pub const ZEND_STR_STATIC: _zend_known_string_id = 20;
pub const ZEND_STR_ERROR_REPORTING: _zend_known_string_id = 19;
pub const ZEND_STR_SCALAR: _zend_known_string_id = 18;
pub const ZEND_STR_REQUIRE_ONCE: _zend_known_string_id = 17;
pub const ZEND_STR_INCLUDE_ONCE: _zend_known_string_id = 16;
pub const ZEND_STR_REQUIRE: _zend_known_string_id = 15;
pub const ZEND_STR_INCLUDE: _zend_known_string_id = 14;
pub const ZEND_STR_EVAL: _zend_known_string_id = 13;
pub const ZEND_STR_CLONE: _zend_known_string_id = 12;
pub const ZEND_STR_EXIT: _zend_known_string_id = 11;
pub const ZEND_STR_UNKNOWN_CAPITALIZED: _zend_known_string_id = 10;
pub const ZEND_STR_UNKNOWN: _zend_known_string_id = 9;
pub const ZEND_STR_ARGS: _zend_known_string_id = 8;
pub const ZEND_STR_PAAMAYIM_NEKUDOTAYIM: _zend_known_string_id = 7;
pub const ZEND_STR_OBJECT_OPERATOR: _zend_known_string_id = 6;
pub const ZEND_STR_TYPE: _zend_known_string_id = 5;
pub const ZEND_STR_OBJECT: _zend_known_string_id = 4;
pub const ZEND_STR_CLASS: _zend_known_string_id = 3;
pub const ZEND_STR_FUNCTION: _zend_known_string_id = 2;
pub const ZEND_STR_LINE: _zend_known_string_id = 1;
pub const ZEND_STR_FILE: _zend_known_string_id = 0;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_HANDLE_STREAM: C2RustUnnamed_15 = 2;
pub const ZEND_HANDLE_FP: C2RustUnnamed_15 = 1;
pub const ZEND_HANDLE_FILENAME: C2RustUnnamed_15 = 0;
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
    pub handle: C2RustUnnamed_16,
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
pub union C2RustUnnamed_16 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_random_bytes_insecure_state {
    pub align: zend_max_align_t,
    pub opaque: [uint64_t; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_utility_functions {
    pub error_function: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut zend_string,
            uint32_t,
            *mut zend_string,
        ) -> (),
    >,
    pub printf_function: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>,
    pub write_function: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>,
    pub fopen_function:
        Option<unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE>,
    pub message_handler: Option<unsafe extern "C" fn(zend_long, *const ::core::ffi::c_void) -> ()>,
    pub get_configuration_directive: Option<unsafe extern "C" fn(*mut zend_string) -> *mut zval>,
    pub ticks_function: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    pub on_timeout: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    pub stream_open_function: Option<unsafe extern "C" fn(*mut zend_file_handle) -> zend_result>,
    pub printf_to_smart_string_function: Option<
        unsafe extern "C" fn(
            *mut smart_string,
            *const ::core::ffi::c_char,
            ::core::ffi::VaList,
        ) -> (),
    >,
    pub printf_to_smart_str_function: Option<
        unsafe extern "C" fn(*mut smart_str, *const ::core::ffi::c_char, ::core::ffi::VaList) -> (),
    >,
    pub getenv_function: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    >,
    pub resolve_path_function: Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>,
    pub random_bytes_function: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            size_t,
            *mut ::core::ffi::c_char,
            size_t,
        ) -> zend_result,
    >,
    pub random_bytes_insecure_function: Option<
        unsafe extern "C" fn(
            *mut zend_random_bytes_insecure_state,
            *mut ::core::ffi::c_void,
            size_t,
        ) -> (),
    >,
}
pub type zend_utility_functions = _zend_utility_functions;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_utility_values {
    pub html_errors: bool,
}
pub type zend_utility_values = _zend_utility_values;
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
pub type zend_fiber_coroutine = Option<unsafe extern "C" fn(*mut zend_fiber_transfer) -> ()>;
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
pub type rsrc_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_resource) -> ()>;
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
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
pub type php_core_globals = _php_core_globals;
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
pub type sapi_module_struct = _sapi_module_struct;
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
pub type sapi_header_op_enum = ::core::ffi::c_uint;
pub const SAPI_HEADER_SET_STATUS: sapi_header_op_enum = 5;
pub const SAPI_HEADER_DELETE_ALL: sapi_header_op_enum = 4;
pub const SAPI_HEADER_DELETE_PREFIX: sapi_header_op_enum = 3;
pub const SAPI_HEADER_DELETE: sapi_header_op_enum = 2;
pub const SAPI_HEADER_ADD: sapi_header_op_enum = 1;
pub const SAPI_HEADER_REPLACE: sapi_header_op_enum = 0;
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
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> ()>,
}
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

// Hand-written bitfield accessor (round 8): the c2rust-bitfields
// derive was dropped (the crate is not a dependency); this is the
// only accessor this TU calls. Bit layout mirrors
// main/php_streams.h: `__exposed` is bit 4 of the little-endian u16
// in the [u8; 2] storage field.
impl _php_stream {
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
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
pub type sapi_globals_struct = _sapi_globals_struct;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_17; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cwd_state {
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_length: size_t,
}
pub type cwd_state = _cwd_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _realpath_cache_bucket {
    pub key: zend_ulong,
    pub path: *mut ::core::ffi::c_char,
    pub realpath: *mut ::core::ffi::c_char,
    pub next: *mut _realpath_cache_bucket,
    pub expires: time_t,
    pub path_len: uint16_t,
    pub realpath_len: uint16_t,
    pub is_dir: [u8; 1],
    pub c2rust_padding: [u8; 3],
}
pub type realpath_cache_bucket = _realpath_cache_bucket;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _virtual_cwd_globals {
    pub cwd: cwd_state,
    pub realpath_cache_size: zend_long,
    pub realpath_cache_size_limit: zend_long,
    pub realpath_cache_ttl: zend_long,
    pub realpath_cache: [*mut realpath_cache_bucket; 1024],
}
pub type virtual_cwd_globals = _virtual_cwd_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_header_line {
    pub line: *const ::core::ffi::c_char,
    pub line_len: size_t,
    pub c2rust_unnamed: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub response_code: zend_long,
    pub header_len: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub error_level: ::core::ffi::c_long,
    pub phrase: *const ::core::ffi::c_char,
    pub directives: [*const ::core::ffi::c_char; 19],
}
#[inline]
unsafe extern "C" fn atoll(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.14-dev\0") };
pub const PHP_VERSION_ID: ::core::ffi::c_int = 80514 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
pub const ZMSG_FAILED_INCLUDE_FOPEN: ::core::ffi::c_long = 1;
pub const ZMSG_FAILED_REQUIRE_FOPEN: ::core::ffi::c_long = 2;
pub const ZMSG_FAILED_HIGHLIGHT_FOPEN: ::core::ffi::c_long = 3;
pub const ZMSG_MEMORY_LEAK_DETECTED: ::core::ffi::c_long = 4;
pub const ZMSG_MEMORY_LEAK_REPEATED: ::core::ffi::c_long = 5;
pub const ZMSG_LOG_SCRIPT_NAME: ::core::ffi::c_long = 6;
pub const ZMSG_MEMORY_LEAKS_GRAND_TOTAL: ::core::ffi::c_long = 7;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_EVAL: uint32_t = 1 as uint32_t;
pub const ZEND_INCLUDE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_INCLUDE_ONCE: uint32_t = 4 as uint32_t;
pub const ZEND_REQUIRE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_REQUIRE_ONCE: uint32_t = 16 as uint32_t;
pub const ZEND_INCLUDE_OR_EVAL: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const MODULE_PERSISTENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_DISPLAY_ORIG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_DEACTIVATE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_RUNTIME: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_HTACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const EG_FLAGS_IN_SHUTDOWN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZEND_MM_MAX_ALLOCS_EXIT_STATUS: ::core::ffi::c_int = 121 as ::core::ffi::c_int;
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
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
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
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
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
#[inline(always)]
unsafe extern "C" fn zend_arena_destroy(mut arena: *mut zend_arena) {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if php_zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    }
}
pub const PHP_EOL: [::core::ffi::c_char; 2] =
    unsafe { ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"\n\0") };
pub const PHP_CONNECTION_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_CONNECTION_ABORTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_CONNECTION_TIMEOUT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_OUTPUT_HANDLER_STDFLAGS: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
pub const PHP_OUTPUT_DISABLED: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_OUTPUT_LOCKED: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const LOG_ERR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LOG_WARNING: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LOG_NOTICE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const LOG_INFO: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const LOG_KERN: ::core::ffi::c_int = (0 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_USER: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_MAIL: ::core::ffi::c_int = (2 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_DAEMON: ::core::ffi::c_int = (3 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_AUTH: ::core::ffi::c_int = (4 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_SYSLOG: ::core::ffi::c_int = (5 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LPR: ::core::ffi::c_int = (6 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_NEWS: ::core::ffi::c_int = (7 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_UUCP: ::core::ffi::c_int = (8 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_CRON: ::core::ffi::c_int = (9 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_AUTHPRIV: ::core::ffi::c_int = (10 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_FTP: ::core::ffi::c_int = (11 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL0: ::core::ffi::c_int = (16 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL1: ::core::ffi::c_int = (17 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL2: ::core::ffi::c_int = (18 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL3: ::core::ffi::c_int = (19 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL4: ::core::ffi::c_int = (20 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL5: ::core::ffi::c_int = (21 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL6: ::core::ffi::c_int = (22 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const LOG_LOCAL7: ::core::ffi::c_int = (23 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
#[no_mangle]
pub static mut php_register_internal_extensions_func: Option<
    unsafe extern "C" fn() -> ::core::ffi::c_int,
> = unsafe {
    Some(php_register_internal_extensions as unsafe extern "C" fn() -> ::core::ffi::c_int)
};
#[no_mangle]
pub static mut core_globals: php_core_globals = _php_core_globals {
    output_buffering: 0,
    implicit_flush: false,
    enable_dl: false,
    display_errors: 0,
    display_startup_errors: false,
    log_errors: false,
    ignore_repeated_errors: false,
    ignore_repeated_source: false,
    report_memleaks: false,
    output_handler: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    unserialize_callback_func: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    serialize_precision: 0,
    memory_limit: 0,
    max_memory_limit: 0,
    max_input_time: 0,
    error_log: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    doc_root: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    user_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    include_path: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    open_basedir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    open_basedir_modified: false,
    extension_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    php_binary: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    sys_temp_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    upload_tmp_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    upload_max_filesize: 0,
    error_append_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    error_prepend_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    auto_prepend_file: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    auto_append_file: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    input_encoding: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    internal_encoding: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    output_encoding: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    arg_separator: _arg_separators {
        output: ::core::ptr::null::<zend_string>() as *mut zend_string,
        input: ::core::ptr::null::<zend_string>() as *mut zend_string,
    },
    variables_order: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    rfc1867_protected_variables: _zend_array {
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
    connection_status: 0,
    ignore_user_abort: false,
    header_is_being_sent: 0,
    tick_functions: _zend_llist {
        head: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        tail: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
        count: 0,
        size: 0,
        dtor: None,
        persistent: 0,
        traverse_ptr: ::core::ptr::null::<zend_llist_element>() as *mut zend_llist_element,
    },
    http_globals: [_zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    }; 6],
    expose_php: false,
    register_argc_argv: false,
    auto_globals_jit: false,
    html_errors: false,
    xmlrpc_errors: false,
    docref_root: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    docref_ext: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    xmlrpc_error_number: 0,
    activated_auto_globals: [false; 8],
    modules_activated: false,
    file_uploads: false,
    during_request_startup: false,
    allow_url_fopen: false,
    enable_post_data_reading: false,
    report_zend_debug: false,
    last_error_type: 0,
    last_error_lineno: 0,
    last_error_message: ::core::ptr::null::<zend_string>() as *mut zend_string,
    last_error_file: ::core::ptr::null::<zend_string>() as *mut zend_string,
    php_sys_temp_dir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    max_input_nesting_level: 0,
    max_input_vars: 0,
    user_ini_filename: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    user_ini_cache_ttl: 0,
    request_order: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    mail_log: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    mail_cr_lf_mode: ::core::ptr::null::<zend_string>() as *mut zend_string,
    mail_x_header: false,
    mail_mixed_lf_and_crlf: false,
    in_error_log: false,
    allow_url_include: false,
    in_user_include: false,
    have_called_openlog: false,
    syslog_facility: 0,
    syslog_ident: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    syslog_filter: 0,
    error_log_mode: 0,
};
#[no_mangle]
pub static mut php_build_date: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(build_date_bytes())
};

/// Round 29: C's `php_build_date` is `__DATE__ " " __TIME__` — the
/// date/time main.c was compiled (main/main.c:105). The c2rust
/// transpile froze the transpile-time date ("Dec  1 2026 18:30:25"),
/// so phpinfo() and the PHP_BUILD_DATE constant reported a stale
/// date. build.rs emits the current build time as
/// PHP_C2RUST_BUILD_DATE in exactly the __DATE__/__TIME__ shape
/// ("Mmm dd yyyy HH:MM:SS", always 20 chars, day space-padded),
/// so this binary reports its own build time like the oracle does.
/// This replaces the transpiled literal; keep it in sync via
/// fixup-main_main.py (item 13) if main.c is ever re-transpiled.
const fn build_date_bytes() -> [u8; 21] {
    let s = env!("PHP_C2RUST_BUILD_DATE").as_bytes();
    let mut out = [0u8; 21];
    let mut i = 0;
    while i < 20 {
        out[i] = s[i];
        i += 1;
    }
    out
}
#[no_mangle]
pub unsafe extern "C" fn php_version() -> *const ::core::ffi::c_char {
    return PHP_VERSION.as_ptr();
}
#[no_mangle]
pub unsafe extern "C" fn php_version_id() -> ::core::ffi::c_uint {
    return PHP_VERSION_ID as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn php_build_provider() -> *const ::core::ffi::c_char {
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn php_get_version(
    mut sapi_module_0: *mut sapi_module_struct,
) -> *mut ::core::ffi::c_char {
    let mut version_info: smart_string = smart_string {
        c: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
        a: 0,
    };
    smart_string_append_printf(
        &raw mut version_info,
        b"PHP %s (%s) (built: %s) (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_VERSION.as_ptr(),
        (*sapi_module_0).name,
        &raw const php_build_date as *const ::core::ffi::c_char,
        b"NTS\0" as *const u8 as *const ::core::ffi::c_char,
    );
    smart_string_appendl_ex(
        &raw mut version_info,
        b"Copyright (c) The PHP Group\n\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"Copyright (c) The PHP Group\n\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    );
    if !php_build_provider().is_null() {
        smart_string_append_printf(
            &raw mut version_info,
            b"Built by %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            php_build_provider(),
        );
    }
    smart_string_appendl_ex(
        &raw mut version_info,
        get_zend_version(),
        strlen(get_zend_version()),
        0 as ::core::ffi::c_int != 0,
    );
    smart_string_0(&raw mut version_info);
    return version_info.c;
}
#[no_mangle]
pub unsafe extern "C" fn php_print_version(mut sapi_module_0: *mut sapi_module_struct) {
    let mut version_info: *mut ::core::ffi::c_char = php_get_version(sapi_module_0);
    php_printf(
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        version_info,
    );
    _efree(version_info as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn OnSetFacility(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut facility: *const zend_string = new_value;
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_AUTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"auth\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"security\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_AUTH as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_AUTHPRIV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"authpriv\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_AUTHPRIV as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_CRON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"cron\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_CRON as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_DAEMON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"daemon\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_DAEMON as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_FTP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"ftp\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_FTP as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_KERN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"kern\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_KERN as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LPR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"lpr\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LPR as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_MAIL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"mail\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_MAIL as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_NEWS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"news\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_NEWS as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_SYSLOG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_SYSLOG as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals(
        facility as *const zend_string,
        *zend_known_strings.offset(ZEND_STR_USER as ::core::ffi::c_int as isize),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"LOG_USER\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_USER as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_UUCP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"uucp\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_UUCP as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL0 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local1\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL1 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local2\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL2 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local3\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL3 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL4\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local4\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL4 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL5\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local5\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL5 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local6\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL6 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        facility as *const zend_string,
        b"LOG_LOCAL7\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int
        != 0
        || zend_string_equals_cstr(
            facility as *const zend_string,
            b"local7\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int
            != 0
    {
        core_globals.syslog_facility = LOG_LOCAL7 as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn OnSetPrecision(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: zend_long =
        atoll(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if i >= -(1 as ::core::ffi::c_int) as zend_long {
        executor_globals.precision = i;
        return SUCCESS as ::core::ffi::c_int;
    } else {
        return FAILURE as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn OnSetSerializePrecision(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: zend_long =
        atoll(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if i >= -(1 as ::core::ffi::c_int) as zend_long {
        core_globals.serialize_precision = i;
        return SUCCESS as ::core::ffi::c_int;
    } else {
        return FAILURE as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn OnChangeMemoryLimit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut value: size_t = 0;
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        value = zend_ini_parse_uquantity_warn(new_value, (*entry).name) as size_t;
    } else {
        value = ((1 as ::core::ffi::c_long) << 30 as ::core::ffi::c_int) as size_t;
    }
    if value > core_globals.max_memory_limit as size_t {
        if value != -(1 as ::core::ffi::c_int) as size_t {
            zend_error(
                E_WARNING,
                b"Failed to set memory_limit to %zd bytes. Setting to max_memory_limit instead (currently: %ld bytes)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                value,
                core_globals.max_memory_limit,
            );
        }
        let mut max_mem_limit_ini: *mut zend_ini_entry = zend_hash_str_find_ptr(
            executor_globals.ini_directives,
            b"max_memory_limit\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_ini_entry;
        (*entry).value = zend_string_init(
            &raw mut (*(*max_mem_limit_ini).value).val as *mut ::core::ffi::c_char,
            (*(*max_mem_limit_ini).value).len,
            true_0 != 0,
        ) as *mut zend_string;
        core_globals.memory_limit = core_globals.max_memory_limit;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_set_memory_limit(value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        if stage != ZEND_INI_STAGE_DEACTIVATE {
            zend_error(
                E_WARNING,
                b"Failed to set memory limit to %zd bytes (Current memory usage is %zd bytes)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                value,
                zend_memory_usage(true_0 != 0),
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    core_globals.memory_limit = value as zend_long;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnChangeMaxMemoryLimit(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut value: size_t = 0;
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        value = zend_ini_parse_uquantity_warn(new_value, (*entry).name) as size_t;
    } else {
        value = ((1 as ::core::ffi::c_long) << 30 as ::core::ffi::c_int) as size_t;
    }
    if zend_set_memory_limit(value) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        zend_error(
            E_ERROR,
            b"Failed to set memory limit to %zd bytes (Current memory usage is %zd bytes)\0"
                as *const u8 as *const ::core::ffi::c_char,
            value,
            zend_memory_usage(true_0 != 0),
        );
        return FAILURE as ::core::ffi::c_int;
    }
    core_globals.memory_limit = value as zend_long;
    core_globals.max_memory_limit = value as zend_long;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnChangeMemoryHardLimitPercent(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut value: zend_long = 0;
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        value = zend_ini_parse_quantity_warn(new_value, (*entry).name);
    } else {
        value = -(1 as ::core::ffi::c_int) as zend_long;
    }
    if value < 100 as zend_long && value != -(1 as ::core::ffi::c_int) as zend_long {
        zend_error(
            E_WARNING,
            b"memory_hard_limit_percent must be >= 100, or -1\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if zend_set_memory_hard_limit_percent(value) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        if stage != ZEND_INI_STAGE_DEACTIVATE {
            zend_error(
                E_WARNING,
                b"Failed to set memory_hard_limit_percent to %ld\0" as *const u8
                    as *const ::core::ffi::c_char,
                value,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnSetLogFilter(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut filter: *const zend_string = new_value;
    if zend_string_equals_cstr(
        filter as *const zend_string,
        b"all\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        core_globals.syslog_filter = PHP_SYSLOG_FILTER_ALL as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        filter as *const zend_string,
        b"no-ctrl\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        core_globals.syslog_filter = PHP_SYSLOG_FILTER_NO_CTRL as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        filter as *const zend_string,
        b"ascii\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        core_globals.syslog_filter = PHP_SYSLOG_FILTER_ASCII as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    if zend_string_equals_cstr(
        filter as *const zend_string,
        b"raw\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        core_globals.syslog_filter = PHP_SYSLOG_FILTER_RAW as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn php_binary_init() {
    let mut binary_location: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present(sapi_module.executable_location.is_null()) {
        binary_location = (if 1 as ::core::ffi::c_int != 0 {
            __zend_malloc(4096 as size_t)
        } else if 0 != 0 {
            if 4096 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 4096 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 4096 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 4096 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 4096 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 4096 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 4096 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 4096 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 4096 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 4096 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 4096 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 4096 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 4096 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 4096 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 4096 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 4096 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 4096 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 4096 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 4096 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 4096 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 4096 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 4096 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 4096 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 4096 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 4096 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 4096 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 4096 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 4096 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 4096 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 4096 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 4096 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(4096 as size_t)
            } else {
                _emalloc_huge(4096 as size_t)
            }
        } else {
            _emalloc(4096 as size_t)
        }) as *mut ::core::ffi::c_char;
        if strchr(sapi_module.executable_location, '/' as i32).is_null() {
            let mut envpath: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut found: bool = false_0 != 0;
            envpath = getenv(b"PATH\0" as *const u8 as *const ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present(envpath.is_null()) {
                let mut search_dir: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut search_path: [::core::ffi::c_char; 4096] = [0; 4096];
                let mut last: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                let mut s: zend_stat_t = stat {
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
                    st_atim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    st_mtim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    st_ctim: timespec {
                        tv_sec: 0,
                        tv_nsec: 0,
                    },
                    __glibc_reserved: [0; 3],
                };
                path = _estrdup(envpath);
                search_dir = strtok_r(
                    path,
                    b":\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut last,
                );
                while php_zend_type_core::ptr_is_present(search_dir.is_null()) {
                    ap_php_snprintf(
                        &raw mut search_path as *mut ::core::ffi::c_char,
                        MAXPATHLEN as size_t,
                        b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                        search_dir,
                        sapi_module.executable_location,
                    );
                    if !tsrm_realpath(
                        &raw mut search_path as *mut ::core::ffi::c_char,
                        binary_location,
                    )
                    .is_null()
                        && access(binary_location, 1 as ::core::ffi::c_int) == 0
                        && stat(binary_location, &raw mut s) == 0 as ::core::ffi::c_int
                        && s.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t
                    {
                        found = true_0 != 0;
                        break;
                    } else {
                        search_dir = strtok_r(
                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            b":\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut last,
                        );
                    }
                }
                _efree(path as *mut ::core::ffi::c_void);
            }
            if !found {
                if 1 as ::core::ffi::c_int != 0 {
                    free(binary_location as *mut ::core::ffi::c_void);
                } else {
                    _efree(binary_location as *mut ::core::ffi::c_void);
                };
                binary_location = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        } else if tsrm_realpath(sapi_module.executable_location, binary_location).is_null()
            || access(binary_location, 1 as ::core::ffi::c_int) != 0
        {
            if 1 as ::core::ffi::c_int != 0 {
                free(binary_location as *mut ::core::ffi::c_void);
            } else {
                _efree(binary_location as *mut ::core::ffi::c_void);
            };
            binary_location = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    core_globals.php_binary = binary_location;
}
unsafe extern "C" fn OnUpdateTimeout(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if stage == PHP_INI_STAGE_STARTUP {
        executor_globals.timeout_seconds =
            atoll(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
        return SUCCESS as ::core::ffi::c_int;
    }
    zend_unset_timeout();
    executor_globals.timeout_seconds =
        atoll(&raw mut (*new_value).val as *mut ::core::ffi::c_char) as zend_long;
    if stage != PHP_INI_STAGE_DEACTIVATE {
        zend_set_timeout(
            executor_globals.timeout_seconds,
            0 as ::core::ffi::c_int != 0,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn php_get_display_errors_mode(mut value: *mut zend_string) -> uint8_t {
    if php_zend_type_core::ptr_is_absent(value.is_null()) {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    if (*value).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
            b"on\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    if (*value).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
            b"yes\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    if (*value).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    if (*value).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
            b"stderr\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return PHP_DISPLAY_ERRORS_STDERR as uint8_t;
    }
    if (*value).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize).wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*value).val as *mut ::core::ffi::c_char,
            (*value).len,
            b"stdout\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
    {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    let mut mode: uint8_t = atoll(&raw mut (*value).val as *mut ::core::ffi::c_char) as uint8_t;
    if php_zend_type_core::value_is_nonzero(mode as ::core::ffi::c_int)
        && mode as ::core::ffi::c_int != PHP_DISPLAY_ERRORS_STDOUT
        && mode as ::core::ffi::c_int != PHP_DISPLAY_ERRORS_STDERR
    {
        return PHP_DISPLAY_ERRORS_STDOUT as uint8_t;
    }
    return mode;
}
unsafe extern "C" fn OnUpdateDisplayErrors(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    core_globals.display_errors = php_get_display_errors_mode(new_value);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn display_errors_mode(
    mut ini_entry: *mut zend_ini_entry,
    mut type_0: ::core::ffi::c_int,
) {
    let mut mode: uint8_t = 0;
    let mut cgi_or_cli: bool = false;
    let mut temporary_value: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if type_0 == ZEND_INI_DISPLAY_ORIG && php_zend_type_core::value_is_nonzero((*ini_entry).modified as ::core::ffi::c_int) {
        temporary_value = if php_zend_type_core::ptr_is_present((*ini_entry).orig_value.is_null()) {
            (*ini_entry).orig_value
        } else {
            ::core::ptr::null_mut::<zend_string>()
        };
    } else if php_zend_type_core::ptr_is_present((*ini_entry).value.is_null()) {
        temporary_value = (*ini_entry).value;
    } else {
        temporary_value = ::core::ptr::null_mut::<zend_string>();
    }
    mode = php_get_display_errors_mode(temporary_value);
    cgi_or_cli = strcmp(
        sapi_module.name,
        b"cli\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcmp(
            sapi_module.name,
            b"cgi\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        || strcmp(
            sapi_module.name,
            b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0;
    match mode as ::core::ffi::c_int {
        PHP_DISPLAY_ERRORS_STDERR => {
            if cgi_or_cli {
                let mut __str: *const ::core::ffi::c_char =
                    b"STDERR\0" as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str, strlen(__str));
            } else {
                let mut __str_0: *const ::core::ffi::c_char =
                    b"On\0" as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_0, strlen(__str_0));
            }
        }
        PHP_DISPLAY_ERRORS_STDOUT => {
            if cgi_or_cli {
                let mut __str_1: *const ::core::ffi::c_char =
                    b"STDOUT\0" as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_1, strlen(__str_1));
            } else {
                let mut __str_2: *const ::core::ffi::c_char =
                    b"On\0" as *const u8 as *const ::core::ffi::c_char;
                php_output_write(__str_2, strlen(__str_2));
            }
        }
        _ => {
            let mut __str_3: *const ::core::ffi::c_char =
                b"Off\0" as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_3, strlen(__str_3));
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_get_internal_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(core_globals.internal_encoding.is_null())
        && *core_globals
            .internal_encoding
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return core_globals.internal_encoding;
    } else if php_zend_type_core::ptr_is_present(sapi_globals.default_charset.is_null())
        && *sapi_globals
            .default_charset
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return sapi_globals.default_charset;
    }
    return b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_get_input_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(core_globals.input_encoding.is_null())
        && *core_globals
            .input_encoding
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return core_globals.input_encoding;
    } else if php_zend_type_core::ptr_is_present(sapi_globals.default_charset.is_null())
        && *sapi_globals
            .default_charset
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return sapi_globals.default_charset;
    }
    return b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn php_get_output_encoding() -> *const ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_present(core_globals.output_encoding.is_null())
        && *core_globals
            .output_encoding
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return core_globals.output_encoding;
    } else if php_zend_type_core::ptr_is_present(sapi_globals.default_charset.is_null())
        && *sapi_globals
            .default_charset
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != 0
    {
        return sapi_globals.default_charset;
    }
    return b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub static mut php_internal_encoding_changed: Option<unsafe extern "C" fn() -> ()> = None;
unsafe extern "C" fn OnUpdateDefaultCharset(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !memchr(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        '\0' as i32,
        (*new_value).len,
    )
    .is_null()
        || !strpbrk(
            &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        return FAILURE as ::core::ffi::c_int;
    }
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_internal_encoding_changed.is_some() {
        php_internal_encoding_changed.expect("non-null function pointer")();
    }
    php_zend_type_core::ptr_is_present(new_value.is_null());
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateDefaultMimeTye(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !memchr(
        &raw mut (*new_value).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        '\0' as i32,
        (*new_value).len,
    )
    .is_null()
        || !strpbrk(
            &raw mut (*new_value).val as *mut ::core::ffi::c_char,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        return FAILURE as ::core::ffi::c_int;
    }
    return OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
unsafe extern "C" fn OnUpdateInternalEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_internal_encoding_changed.is_some() {
        php_internal_encoding_changed.expect("non-null function pointer")();
    }
    php_zend_type_core::ptr_is_present(new_value.is_null());
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateInputEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_internal_encoding_changed.is_some() {
        php_internal_encoding_changed.expect("non-null function pointer")();
    }
    php_zend_type_core::ptr_is_present(new_value.is_null());
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateReportMemleaks(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: *mut bool =
        (mh_arg2 as *mut ::core::ffi::c_char).offset(mh_arg1 as size_t as isize) as *mut bool;
    let mut new_bool_value: bool = zend_ini_parse_bool(new_value);
    if !new_bool_value {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_DEPRECATED,
            b"Directive 'report_memleaks' is deprecated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    *p = new_bool_value;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateOutputEncoding(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    OnUpdateString(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    if php_internal_encoding_changed.is_some() {
        php_internal_encoding_changed.expect("non-null function pointer")();
    }
    php_zend_type_core::ptr_is_present(new_value.is_null());
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateErrorLog(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (stage == PHP_INI_STAGE_RUNTIME || stage == PHP_INI_STAGE_HTACCESS)
        && php_zend_type_core::ptr_is_present(new_value.is_null())
        && !zend_string_equals_cstr(
            new_value,
            b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && php_zend_type_core::value_is_positive((*new_value).len)
    {
        if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null())
            && php_check_open_basedir(&raw mut (*new_value).val as *mut ::core::ffi::c_char) != 0
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    let mut p: *mut *mut ::core::ffi::c_char = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut ::core::ffi::c_char;
    *p = if php_zend_type_core::ptr_is_present(new_value.is_null()) && php_zend_type_core::value_is_positive((*new_value).len) {
        &raw mut (*new_value).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMailLog(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (stage == PHP_INI_STAGE_RUNTIME || stage == PHP_INI_STAGE_HTACCESS)
        && php_zend_type_core::ptr_is_present(new_value.is_null())
        && php_zend_type_core::value_is_positive((*new_value).len)
    {
        if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null())
            && php_check_open_basedir(&raw mut (*new_value).val as *mut ::core::ffi::c_char) != 0
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    let mut p: *mut *mut ::core::ffi::c_char = (mh_arg2 as *mut ::core::ffi::c_char)
        .offset(mh_arg1 as size_t as isize)
        as *mut *mut ::core::ffi::c_char;
    *p = if php_zend_type_core::ptr_is_present(new_value.is_null()) && php_zend_type_core::value_is_positive((*new_value).len) {
        &raw mut (*new_value).val as *mut ::core::ffi::c_char
    } else {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnUpdateMailCrLfMode(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(new_value.is_null()) {
        if php_zend_type_core::value_is_positive((*new_value).len)
            && !zend_string_equals_cstr(
                new_value,
                b"crlf\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            && !zend_string_equals_cstr(
                new_value,
                b"lf\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            && !zend_string_equals_cstr(
                new_value,
                b"mixed\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            && !zend_string_equals_cstr(
                new_value,
                b"os\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
        {
            let mut err_type: ::core::ffi::c_int = 0;
            if stage == ZEND_INI_STAGE_RUNTIME {
                err_type = E_WARNING;
            } else {
                err_type = E_ERROR;
            }
            if stage != ZEND_INI_STAGE_DEACTIVATE {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    err_type,
                    b"Invalid value \"%s\" for mail.cr_lf_mode. Must be one of: \"crlf\", \"lf\", \"mixed\", \"os\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*new_value).val as *mut ::core::ffi::c_char,
                );
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    OnUpdateStr(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn OnChangeMailForceExtra(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(new_value.is_null()) && php_zend_type_core::value_is_nonzero(zend_str_has_nul_byte(new_value) as ::core::ffi::c_int) {
        return FAILURE as ::core::ffi::c_int;
    }
    if stage == PHP_INI_STAGE_HTACCESS {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
pub static mut ini_entries: [zend_ini_entry_def; 86] = [_zend_ini_entry_def {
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
}; 86];
static mut module_initialized: bool = false_0 != 0;
static mut module_startup: bool = true_0 != 0;
static mut module_shutdown: bool = false_0 != 0;
#[no_mangle]
pub unsafe extern "C" fn php_during_module_startup() -> bool {
    return module_startup;
}
#[no_mangle]
pub unsafe extern "C" fn php_during_module_shutdown() -> bool {
    return module_shutdown;
}
#[no_mangle]
pub unsafe extern "C" fn php_get_module_initialized() -> bool {
    return module_initialized;
}

/// Round 16 (harness): mirror the end of php_module_startup, which the
/// harness never calls — flip the startup flags so php_verror reports
/// runtime errors under the active function name instead of
/// "PHP Startup".
#[no_mangle]
pub unsafe extern "C" fn php_harness_module_startup_done() {
    module_initialized = true;
    module_startup = false;
}

/// Round 557 (harness): the first half of the pair above, split
/// out — C sets `module_initialized = true` (main/main.c:2426)
/// BEFORE zend_post_startup runs the OPcache preload cycle, but
/// `module_startup` stays true until the end of
/// php_module_startup (main.c:2500), so preload errors are
/// attributed to "PHP Startup" while the php_error_cb fatal tail
/// already bails out (it is gated on module_initialized). The
/// harness flips both at once in php_harness_module_startup_done,
/// after the post-startup cb; without this split a missing
/// preload file reached zend_error_noreturn_unchecked's abort
/// instead of bailing to accel_preload's catch (measured).
#[no_mangle]
pub unsafe extern "C" fn php_harness_set_module_initialized() {
    module_initialized = true;
}

/// Round 17 (harness): the re-arm half of the pair above. C applies
/// `-d` values during module startup (php_init_config), so ini errors
/// raised while applying them are attributed to "PHP Startup"
/// (php_during_module_startup reads `module_startup` above). The
/// harness applies `-d` after request_startup — which already called
/// the `_done` half — so without this the same errors are attributed
/// to "Unknown" (e.g. the assert.* deprecation origin). Wrap the `-d`
/// loop in run_script_inner with begin/done.
#[no_mangle]
pub unsafe extern "C" fn php_harness_module_startup_begin() {
    module_startup = true;
    module_initialized = false;
}
#[no_mangle]
pub unsafe extern "C" fn php_log_err_with_severity(
    mut log_message: *const ::core::ffi::c_char,
    mut syslog_type_int: ::core::ffi::c_int,
) {
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut error_time: time_t = 0;
    if core_globals.in_error_log {
        return;
    }
    core_globals.in_error_log = 1 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_present(core_globals.error_log.is_null()) {
        let mut error_log_mode: ::core::ffi::c_int = 0;
        if strcmp(
            core_globals.error_log,
            b"syslog\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            php_syslog(
                syslog_type_int,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                log_message,
            );
            core_globals.in_error_log = 0 as ::core::ffi::c_int != 0;
            return;
        }
        error_log_mode = 0o644 as ::core::ffi::c_int;
        if php_zend_type_core::value_is_positive(core_globals.error_log_mode)
            && core_globals.error_log_mode <= 0o777 as zend_long
        {
            error_log_mode = core_globals.error_log_mode as ::core::ffi::c_int;
        }
        fd = open(
            core_globals.error_log,
            0o100 as ::core::ffi::c_int | 0o2000 as ::core::ffi::c_int | 0o1 as ::core::ffi::c_int,
            error_log_mode,
        );
        if fd != -(1 as ::core::ffi::c_int) {
            let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut len: size_t = 0;
            let mut error_time_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            time(&raw mut error_time);
            error_time_str = php_format_date(
                b"d-M-Y H:i:s e\0" as *const u8 as *const ::core::ffi::c_char,
                13 as size_t,
                error_time,
                php_zend_type_core::value_is_nonzero(core_globals.modules_activated as ::core::ffi::c_int)
                    && php_zend_type_core::value_is_nonzero(executor_globals.active as ::core::ffi::c_int),
            );
            len = zend_spprintf(
                &raw mut tmp,
                0 as size_t,
                b"[%s] %s%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*error_time_str).val as *mut ::core::ffi::c_char,
                log_message,
                PHP_EOL.as_ptr(),
            );
            ({
                let mut __x: ssize_t = write(fd, tmp as *const ::core::ffi::c_void, len) as ssize_t;
            });
            _efree(tmp as *mut ::core::ffi::c_void);
            zend_string_free(error_time_str as *mut zend_string);
            close(fd);
            core_globals.in_error_log = 0 as ::core::ffi::c_int != 0;
            return;
        }
    }
    if sapi_module.log_message.is_some() {
        sapi_module.log_message.expect("non-null function pointer")(log_message, syslog_type_int);
    }
    core_globals.in_error_log = 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_write(mut buf: *mut ::core::ffi::c_void, mut size: size_t) -> size_t {
    return php_output_write(buf as *const ::core::ffi::c_char, size);
}
// php_printf / php_printf_unchecked are NOT defined here (round 8):
// their c2rust bodies call php_output_write (main/output.c, not
// translated), which would write to the process's real stdout/stderr
// instead of the harness's capturing zend_write. The hand-written
// src/main_printf.rs provides both (via zend_vspprintf + zend_write).
unsafe extern "C" fn escape_html(
    mut buffer: *const ::core::ffi::c_char,
    mut buffer_len: size_t,
) -> *mut zend_string {
    let mut result: *mut zend_string = php_escape_html_entities_ex(
        buffer as *const ::core::ffi::c_uchar,
        buffer_len,
        0 as ::core::ffi::c_int,
        ENT_COMPAT,
        ::core::ptr::null::<::core::ffi::c_char>(),
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) || php_zend_type_core::value_is_zero((*result).len) {
        result = php_escape_html_entities_ex(
            buffer as *const ::core::ffi::c_uchar,
            buffer_len,
            0 as ::core::ffi::c_int,
            ENT_COMPAT | ENT_HTML_SUBSTITUTE_ERRORS,
            ::core::ptr::null::<::core::ffi::c_char>(),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_verror(
    mut docref: *const ::core::ffi::c_char,
    mut params: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut args = VaListImpl::from_va_list(args);
    let mut replace_origin: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut docref_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut docref_target: *const ::core::ffi::c_char =
        b"\0" as *const u8 as *const ::core::ffi::c_char;
    let mut docref_root: *const ::core::ffi::c_char =
        b"\0" as *const u8 as *const ::core::ffi::c_char;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut space: *const ::core::ffi::c_char = b"\0" as *const u8 as *const ::core::ffi::c_char;
    let mut class_name: *const ::core::ffi::c_char =
        b"\0" as *const u8 as *const ::core::ffi::c_char;
    let mut function: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut origin_len: size_t = 0;
    let mut origin: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut is_function: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return;
    }
    let mut buffer: *mut zend_string = zend_vstrpprintf(0 as size_t, format, args.as_va_list());
    if core_globals.html_errors {
        let mut replace_buffer: *mut zend_string = escape_html(
            &raw mut (*buffer).val as *mut ::core::ffi::c_char,
            (*buffer).len,
        );
        zend_string_free(buffer as *mut zend_string);
        if php_zend_type_core::ptr_is_present(replace_buffer.is_null()) {
            buffer = replace_buffer;
        } else {
            buffer = zend_empty_string as *mut zend_string;
        }
    }
    if php_during_module_startup() {
        function = b"PHP Startup\0" as *const u8 as *const ::core::ffi::c_char;
    } else if php_during_module_shutdown() {
        function = b"PHP Shutdown\0" as *const u8 as *const ::core::ffi::c_char;
    } else if core_globals.during_request_startup {
        function = b"PHP Request Startup\0" as *const u8 as *const ::core::ffi::c_char;
    } else if php_zend_type_core::ptr_is_present(executor_globals.current_execute_data.is_null())
        && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).func.is_null())
        && (*(*executor_globals.current_execute_data).func)
            .common
            .type_0 as ::core::ffi::c_int
            != ZEND_INTERNAL_FUNCTION
        && php_zend_type_core::ptr_is_present((*executor_globals.current_execute_data).opline.is_null())
        && (*(*executor_globals.current_execute_data).opline).opcode as ::core::ffi::c_int
            == ZEND_INCLUDE_OR_EVAL
    {
        match (*(*executor_globals.current_execute_data).opline).extended_value {
            1 => {
                function = b"eval\0" as *const u8 as *const ::core::ffi::c_char;
                is_function = 1 as ::core::ffi::c_int;
            }
            2 => {
                function = b"include\0" as *const u8 as *const ::core::ffi::c_char;
                is_function = 1 as ::core::ffi::c_int;
            }
            4 => {
                function = b"include_once\0" as *const u8 as *const ::core::ffi::c_char;
                is_function = 1 as ::core::ffi::c_int;
            }
            8 => {
                function = b"require\0" as *const u8 as *const ::core::ffi::c_char;
                is_function = 1 as ::core::ffi::c_int;
            }
            16 => {
                function = b"require_once\0" as *const u8 as *const ::core::ffi::c_char;
                is_function = 1 as ::core::ffi::c_int;
            }
            _ => {
                function = b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;
            }
        }
    } else {
        function = get_active_function_name();
        if php_zend_type_core::ptr_is_present(function.is_null()) && strlen(function) != 0 {
            is_function = 1 as ::core::ffi::c_int;
            class_name = get_active_class_name(&raw mut space);
        } else if php_zend_type_core::flags_any_set(executor_globals.flags as ::core::ffi::c_int, EG_FLAGS_IN_SHUTDOWN) {
            function = b"PHP Request Shutdown\0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            function = b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
    if php_zend_type_core::value_is_nonzero(is_function) {
        origin_len = zend_spprintf(
            &raw mut origin,
            0 as size_t,
            b"%s%s%s(%s)\0" as *const u8 as *const ::core::ffi::c_char,
            class_name,
            space,
            function,
            params,
        );
    } else {
        origin_len = strlen(function);
        origin = _estrndup(function, origin_len);
    }
    if core_globals.html_errors {
        replace_origin = escape_html(origin, origin_len);
        _efree(origin as *mut ::core::ffi::c_void);
        origin = &raw mut (*replace_origin).val as *mut ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_present(docref.is_null())
        && *docref.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32
    {
        docref_target = strchr(docref, '#' as i32);
        docref = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_absent(docref.is_null()) && php_zend_type_core::value_is_nonzero(is_function) {
        let mut doclen: size_t = 0;
        while *function as ::core::ffi::c_int == '_' as i32 {
            function = function.offset(1);
        }
        if *space.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32 {
            doclen = zend_spprintf(
                &raw mut docref_buf,
                0 as size_t,
                b"function.%s\0" as *const u8 as *const ::core::ffi::c_char,
                function,
            );
        } else {
            doclen = zend_spprintf(
                &raw mut docref_buf,
                0 as size_t,
                b"%s.%s\0" as *const u8 as *const ::core::ffi::c_char,
                class_name,
                function,
            );
        }
        loop {
            p = strchr(docref_buf, '_' as i32);
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                break;
            }
            *p = '-' as i32 as ::core::ffi::c_char;
        }
        zend_str_tolower(docref_buf, doclen);
        docref = docref_buf;
    }
    if php_zend_type_core::ptr_is_present(docref.is_null())
        && php_zend_type_core::value_is_nonzero(is_function)
        && php_zend_type_core::value_is_nonzero(core_globals.html_errors as ::core::ffi::c_int)
        && strlen(core_globals.docref_root) != 0
    {
        if strncmp(
            docref,
            b"http://\0" as *const u8 as *const ::core::ffi::c_char,
            7 as size_t,
        ) != 0
        {
            let mut ref_0: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            docref_root = core_globals.docref_root;
            ref_0 = _estrdup(docref);
            if php_zend_type_core::ptr_is_present(docref_buf.is_null()) {
                _efree(docref_buf as *mut ::core::ffi::c_void);
            }
            docref_buf = ref_0;
            p = strrchr(ref_0, '#' as i32);
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                target = _estrdup(p);
                if php_zend_type_core::ptr_is_present(target.is_null()) {
                    docref_target = target;
                    *p = '\0' as i32 as ::core::ffi::c_char;
                }
            }
            if php_zend_type_core::ptr_is_present(core_globals.docref_ext.is_null()) && strlen(core_globals.docref_ext) != 0 {
                zend_spprintf(
                    &raw mut docref_buf,
                    0 as size_t,
                    b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                    ref_0,
                    core_globals.docref_ext,
                );
                _efree(ref_0 as *mut ::core::ffi::c_void);
            }
            docref = docref_buf;
        }
        if core_globals.html_errors {
            message = zend_strpprintf_unchecked(
                0 as size_t,
                b"%s [<a href='%s%s%s'>%s</a>]: %S\0" as *const u8 as *const ::core::ffi::c_char,
                origin,
                docref_root,
                docref,
                docref_target,
                docref,
                buffer,
            );
        } else {
            message = zend_strpprintf_unchecked(
                0 as size_t,
                b"%s [%s%s%s]: %S\0" as *const u8 as *const ::core::ffi::c_char,
                origin,
                docref_root,
                docref,
                docref_target,
                buffer,
            );
        }
        if php_zend_type_core::ptr_is_present(target.is_null()) {
            _efree(target as *mut ::core::ffi::c_void);
        }
    } else {
        message = zend_strpprintf_unchecked(
            0 as size_t,
            b"%s: %S\0" as *const u8 as *const ::core::ffi::c_char,
            origin,
            buffer,
        );
    }
    if php_zend_type_core::ptr_is_present(replace_origin.is_null()) {
        zend_string_free(replace_origin as *mut zend_string);
    } else {
        _efree(origin as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(docref_buf.is_null()) {
        _efree(docref_buf as *mut ::core::ffi::c_void);
    }
    zend_string_free(buffer as *mut zend_string);
    zend_error_zstr(type_0, message);
    zend_string_release(message as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn php_error_docref(
    mut docref: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: VaListImpl;
    args_0 = VaListImpl::from_va_list(args.clone());
    php_verror(
        docref,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        type_0,
        format,
        args_0.as_va_list(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_error_docref_unchecked(
    mut docref: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: VaListImpl;
    args_0 = VaListImpl::from_va_list(args.clone());
    php_verror(
        docref,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        type_0,
        format,
        args_0.as_va_list(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_error_docref1(
    mut docref: *const ::core::ffi::c_char,
    mut param1: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: VaListImpl;
    args_0 = VaListImpl::from_va_list(args.clone());
    php_verror(docref, param1, type_0, format, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn php_error_docref2(
    mut docref: *const ::core::ffi::c_char,
    mut param1: *const ::core::ffi::c_char,
    mut param2: *const ::core::ffi::c_char,
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut params: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut args_0: VaListImpl;
    zend_spprintf(
        &raw mut params,
        0 as size_t,
        b"%s,%s\0" as *const u8 as *const ::core::ffi::c_char,
        param1,
        param2,
    );
    args_0 = VaListImpl::from_va_list(args.clone());
    php_verror(
        docref,
        if php_zend_type_core::ptr_is_present(params.is_null()) {
            params as *const ::core::ffi::c_char
        } else {
            b"...\0" as *const u8 as *const ::core::ffi::c_char
        },
        type_0,
        format,
        args_0.as_va_list(),
    );
    if php_zend_type_core::ptr_is_present(params.is_null()) {
        _efree(params as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_html_puts(mut str: *const ::core::ffi::c_char, mut size: size_t) {
    zend_html_puts(str, size);
}
unsafe extern "C" fn clear_last_error() {
    if php_zend_type_core::ptr_is_present(core_globals.last_error_message.is_null()) {
        zend_string_release(core_globals.last_error_message as *mut zend_string);
        core_globals.last_error_message = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(core_globals.last_error_file.is_null()) {
        zend_string_release(core_globals.last_error_file as *mut zend_string);
        core_globals.last_error_file = ::core::ptr::null_mut::<zend_string>();
    }
}
unsafe extern "C" fn php_error_cb(
    mut orig_type: ::core::ffi::c_int,
    mut error_filename: *mut zend_string,
    error_lineno: uint32_t,
    mut message: *mut zend_string,
) {
    let mut display: bool = false;
    let mut type_0: ::core::ffi::c_int = orig_type & E_ALL;
    let mut backtrace: *mut zend_string = zend_empty_string as *mut zend_string;
    if php_zend_type_core::value_is_nonzero(core_globals.ignore_repeated_errors as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(core_globals.last_error_message.is_null())
    {
        if !zend_string_equals(core_globals.last_error_message, message)
            || !core_globals.ignore_repeated_source
                && (core_globals.last_error_lineno != error_lineno as ::core::ffi::c_int
                    || !zend_string_equals(core_globals.last_error_file, error_filename))
        {
            display = 1 as ::core::ffi::c_int != 0;
        } else {
            display = 0 as ::core::ffi::c_int != 0;
        }
    } else {
        display = 1 as ::core::ffi::c_int != 0;
    }
    if executor_globals.error_handling as ::core::ffi::c_uint
        == EH_THROW as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match type_0 {
            E_WARNING | E_CORE_WARNING | E_COMPILE_WARNING | E_USER_WARNING => {
                if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                    zend_throw_error_exception(
                        executor_globals.exception_class,
                        message,
                        0 as zend_long,
                        type_0,
                    );
                }
                return;
            }
            _ => {}
        }
    }
    if php_zend_type_core::value_is_nonzero(executor_globals.active as ::core::ffi::c_int)
        && !(zval_get_type(&raw mut executor_globals.last_fatal_error_backtrace)
            as ::core::ffi::c_int
            == IS_UNDEF)
    {
        backtrace = zend_trace_to_string(
            executor_globals.last_fatal_error_backtrace.value.arr,
            true_0 != 0,
        );
    }
    if display {
        clear_last_error();
        if php_zend_type_core::ptr_is_absent(error_filename.is_null()) {
            error_filename = *zend_known_strings
                .offset(ZEND_STR_UNKNOWN_CAPITALIZED as ::core::ffi::c_int as isize)
                as *mut zend_string;
        }
        core_globals.last_error_type = type_0;
        core_globals.last_error_message =
            zend_string_copy(message as *mut zend_string) as *mut zend_string;
        core_globals.last_error_file =
            zend_string_copy(error_filename as *mut zend_string) as *mut zend_string;
        core_globals.last_error_lineno = error_lineno as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero(zend_alloc_in_memory_limit_error_reporting() as ::core::ffi::c_int)
        && php_zend_type_core::flags_are_clear(php_output_get_status(), PHP_OUTPUT_LOCKED)
    {
        php_output_discard_all();
    }
    if php_zend_type_core::value_is_nonzero(display as ::core::ffi::c_int)
        && (executor_globals.error_reporting & type_0 != 0 || php_zend_type_core::flags_any_set(type_0, E_CORE))
        && (php_zend_type_core::value_is_nonzero(core_globals.log_errors as ::core::ffi::c_int)
            || php_zend_type_core::value_is_nonzero(core_globals.display_errors as ::core::ffi::c_int)
            || !module_initialized)
    {
        let mut error_type_str: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut syslog_type_int: ::core::ffi::c_int = LOG_NOTICE;
        match type_0 {
            E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR => {
                error_type_str = b"Fatal error\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_ERR;
            }
            E_RECOVERABLE_ERROR => {
                error_type_str = b"Recoverable fatal error\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_ERR;
            }
            E_WARNING | E_CORE_WARNING | E_COMPILE_WARNING | E_USER_WARNING => {
                error_type_str = b"Warning\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_WARNING;
            }
            E_PARSE => {
                error_type_str = b"Parse error\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_ERR;
            }
            E_NOTICE | E_USER_NOTICE => {
                error_type_str = b"Notice\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_NOTICE;
            }
            E_DEPRECATED | E_USER_DEPRECATED => {
                error_type_str = b"Deprecated\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                syslog_type_int = LOG_INFO;
            }
            _ => {
                error_type_str = b"Unknown error\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
        if php_zend_type_core::value_is_nonzero(core_globals.log_errors as ::core::ffi::c_int)
            || !module_initialized
                && (!core_globals.display_startup_errors || php_zend_type_core::value_is_zero(core_globals.display_errors))
        {
            let mut log_buffer: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            zend_spprintf(
                &raw mut log_buffer,
                0 as size_t,
                b"PHP %s:  %s in %s on line %u%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                error_type_str,
                &raw mut (*message).val as *mut ::core::ffi::c_char,
                &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                error_lineno,
                if php_zend_type_core::value_is_nonzero((*backtrace).len) {
                    b"\nStack trace:\n\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut (*backtrace).val as *mut ::core::ffi::c_char,
            );
            php_log_err_with_severity(log_buffer, syslog_type_int);
            _efree(log_buffer as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::value_is_nonzero(core_globals.display_errors as ::core::ffi::c_int)
            && (php_zend_type_core::value_is_nonzero(module_initialized as ::core::ffi::c_int)
                && !core_globals.during_request_startup
                || php_zend_type_core::value_is_nonzero(core_globals.display_startup_errors as ::core::ffi::c_int))
        {
            if core_globals.xmlrpc_errors {
                php_printf(
                    b"<?xml version=\"1.0\"?><methodResponse><fault><value><struct><member><name>faultCode</name><value><int>%ld</int></value></member><member><name>faultString</name><value><string>%s:%s in %s on line %u%s%s</string></value></member></struct></value></fault></methodResponse>\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    core_globals.xmlrpc_error_number,
                    error_type_str,
                    &raw mut (*message).val as *mut ::core::ffi::c_char,
                    &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                    error_lineno,
                    if php_zend_type_core::value_is_nonzero((*backtrace).len) {
                        b"\nStack trace:\n\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    &raw mut (*backtrace).val as *mut ::core::ffi::c_char,
                );
            } else {
                let mut prepend_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
                    b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<bool>(),
                );
                let mut append_string: *mut ::core::ffi::c_char = zend_ini_string_ex(
                    b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<bool>(),
                );
                if core_globals.html_errors {
                    if type_0 == E_ERROR || type_0 == E_PARSE {
                        let mut buf: *mut zend_string = escape_html(
                            &raw mut (*message).val as *mut ::core::ffi::c_char,
                            (*message).len,
                        );
                        php_printf(
                            b"%s<br />\n<b>%s</b>:  %s in <b>%s</b> on line <b>%u</b><br />\n%s\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present(prepend_string.is_null()) {
                                prepend_string as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            error_type_str,
                            &raw mut (*buf).val as *mut ::core::ffi::c_char,
                            &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                            error_lineno,
                            if php_zend_type_core::ptr_is_present(append_string.is_null()) {
                                append_string as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                        zend_string_free(buf as *mut zend_string);
                    } else {
                        php_printf_unchecked(
                            b"%s<br />\n<b>%s</b>:  %S in <b>%s</b> on line <b>%u</b><br />%s%s\n%s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present(prepend_string.is_null()) {
                                prepend_string as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            error_type_str,
                            message,
                            &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                            error_lineno,
                            if php_zend_type_core::value_is_nonzero((*backtrace).len) {
                                b"\nStack trace:\n\0" as *const u8
                                    as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                            &raw mut (*backtrace).val as *mut ::core::ffi::c_char,
                            if php_zend_type_core::ptr_is_present(append_string.is_null()) {
                                append_string as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                } else if (strcmp(
                    sapi_module.name,
                    b"cli\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                    || strcmp(
                        sapi_module.name,
                        b"cgi\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    || strcmp(
                        sapi_module.name,
                        b"phpdbg\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0)
                    && core_globals.display_errors as ::core::ffi::c_int
                        == PHP_DISPLAY_ERRORS_STDERR
                {
                    fprintf(
                        stderr,
                        b"%s: \0" as *const u8 as *const ::core::ffi::c_char,
                        error_type_str,
                    );
                    fwrite(
                        &raw mut (*message).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        (*message).len,
                        stderr,
                    );
                    fprintf(
                        stderr,
                        b" in %s on line %u%s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                        error_lineno,
                        if php_zend_type_core::value_is_nonzero((*backtrace).len) {
                            b"\nStack trace:\n\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        &raw mut (*backtrace).val as *mut ::core::ffi::c_char,
                    );
                } else {
                    php_printf_unchecked(
                        b"%s\n%s: %S in %s on line %u%s%s\n%s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present(prepend_string.is_null()) {
                            prepend_string as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        error_type_str,
                        message,
                        &raw mut (*error_filename).val as *mut ::core::ffi::c_char,
                        error_lineno,
                        if php_zend_type_core::value_is_nonzero((*backtrace).len) {
                            b"\nStack trace:\n\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        &raw mut (*backtrace).val as *mut ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present(append_string.is_null()) {
                            append_string as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                    );
                }
            }
        }
    }
    zend_string_release(backtrace as *mut zend_string);
    let mut current_block_97: u64;
    match type_0 {
        E_CORE_ERROR => {
            if !module_initialized {
                exit(-(2 as ::core::ffi::c_int));
            }
            current_block_97 = 5387986398503969019;
        }
        E_ERROR | E_RECOVERABLE_ERROR | E_PARSE | E_COMPILE_ERROR | E_USER_ERROR => {
            current_block_97 = 5387986398503969019;
        }
        _ => {
            current_block_97 = 10369920510435091891;
        }
    }
    match current_block_97 {
        5387986398503969019 => {
            executor_globals.exit_status = if php_zend_type_core::value_is_nonzero(zend_mm_max_allocs_hit() as ::core::ffi::c_int) {
                ZEND_MM_MAX_ALLOCS_EXIT_STATUS
            } else {
                255 as ::core::ffi::c_int
            };
            if module_initialized {
                if php_zend_type_core::value_is_zero(core_globals.display_errors)
                    && php_zend_type_core::value_is_zero(sapi_globals.headers_sent)
                    && sapi_globals.sapi_headers.http_response_code == 200 as ::core::ffi::c_int
                {
                    let mut ctr: sapi_header_line = sapi_header_line {
                        line: ::core::ptr::null::<::core::ffi::c_char>(),
                        line_len: 0,
                        c2rust_unnamed: C2RustUnnamed_18 { response_code: 0 },
                    };
                    ctr.line = b"HTTP/1.0 500 Internal Server Error\0" as *const u8
                        as *const ::core::ffi::c_char;
                    ctr.line_len = (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as usize)
                        .wrapping_sub(1 as usize) as size_t;
                    sapi_header_op(
                        SAPI_HEADER_REPLACE,
                        &raw mut ctr as *mut ::core::ffi::c_void,
                    );
                }
                if php_zend_type_core::flags_are_clear(orig_type, E_DONT_BAIL) {
                    zend_set_memory_limit(core_globals.memory_limit as size_t);
                    zend_objects_store_mark_destructed(&raw mut executor_globals.objects_store);
                    if php_zend_type_core::value_is_nonzero(compiler_globals.in_compilation as ::core::ffi::c_int)
                        && (type_0 == E_COMPILE_ERROR || type_0 == E_PARSE)
                    {
                        shutdown_compiler();
                        zend_init_compiler_data_structures();
                    }
                    _zend_bailout(
                        b"/home/hatch/workspace/php-src/main/main.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1564 as uint32_t,
                    );
                }
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_get_current_user() -> *mut ::core::ffi::c_char {
    let mut pstat: *mut zend_stat_t = ::core::ptr::null_mut::<zend_stat_t>();
    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.current_user.is_null()) {
        return sapi_globals.request_info.current_user;
    }
    pstat = sapi_get_stat();
    if php_zend_type_core::ptr_is_absent(pstat.is_null()) {
        return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    } else {
        let mut pwd: *mut passwd = ::core::ptr::null_mut::<passwd>();
        pwd = getpwuid((*pstat).st_uid);
        if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
            return b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        sapi_globals.request_info.current_user_length =
            strlen((*pwd).pw_name) as ::core::ffi::c_int;
        sapi_globals.request_info.current_user = _estrndup(
            (*pwd).pw_name,
            sapi_globals.request_info.current_user_length as size_t,
        );
        return sapi_globals.request_info.current_user;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_set_time_limit(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut new_timeout: zend_long = 0;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut new_timeout,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    let mut time_0: *mut zend_string = zend_long_to_str(new_timeout);
    let mut key: *mut zend_string = zend_string_init(
        b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*return_value).u1.type_info = (if zend_alter_ini_entry_ex(
        key,
        time_0,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int != 0,
    ) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
    zend_string_release_ex(key as *mut zend_string, false_0 != 0);
    zend_string_release_ex(time_0 as *mut zend_string, false_0 != 0);
}
pub unsafe extern "C" fn php_fopen_wrapper_for_zend(
    mut filename: *mut zend_string,
    mut opened_path: *mut *mut zend_string,
) -> *mut FILE {
    *opened_path = filename;
    return _php_stream_open_wrapper_as_file(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        0x1 as ::core::ffi::c_int
            | 0x8 as ::core::ffi::c_int
            | 0x80 as ::core::ffi::c_int
            | 0x10000 as ::core::ffi::c_int,
        opened_path,
    );
}
unsafe extern "C" fn php_zend_stream_closer(mut handle: *mut ::core::ffi::c_void) {
    _php_stream_free(handle as *mut php_stream, PHP_STREAM_FREE_CLOSE);
}
unsafe extern "C" fn php_zend_stream_fsizer(mut handle: *mut ::core::ffi::c_void) -> size_t {
    let mut stream: *mut php_stream = handle as *mut php_stream;
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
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
            st_atim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_mtim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            st_ctim: timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            __glibc_reserved: [0; 3],
        },
    };
    if php_zend_type_core::ptr_is_present((*stream).readfilters.head.is_null()) {
        return 0 as size_t;
    }
    if _php_stream_stat(stream, &raw mut ssb) == 0 as ::core::ffi::c_int {
        return ssb.sb.st_size as size_t;
    }
    return 0 as size_t;
}
// Round 18: made pub — the harness wires this to
// zend_stream_open_function (the zend_startup equivalent,
// Zend/zend.c:967), so include/require and highlight_file open
// streams through the SAPI path instead of the zend_fopen
// fallback (which fails for fopencookie streams: fstat on a
// fileno of -1 makes zend_stream_fixup fail silently).
#[no_mangle]
pub unsafe extern "C" fn php_stream_open_for_zend(mut handle: *mut zend_file_handle) -> zend_result {
    return php_stream_open_for_zend_ex(handle, USE_PATH | REPORT_ERRORS | STREAM_OPEN_FOR_INCLUDE);
}
#[no_mangle]
pub unsafe extern "C" fn php_stream_open_for_zend_ex(
    mut handle: *mut zend_file_handle,
    mut mode: ::core::ffi::c_int,
) -> zend_result {
    let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    filename = (*handle).filename as *mut zend_string;
    opened_path = filename;
    stream = _php_stream_open_wrapper_ex(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        mode | 0x10000 as ::core::ffi::c_int,
        &raw mut opened_path,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        memset(
            handle as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_file_handle>() as size_t,
        );
        (*handle).type_0 = ZEND_HANDLE_STREAM as ::core::ffi::c_int as uint8_t;
        (*handle).filename = filename as *mut zend_string;
        (*handle).opened_path = opened_path as *mut zend_string;
        (*handle).handle.stream.handle = stream as *mut ::core::ffi::c_void;
        (*handle).handle.stream.reader = ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(*mut php_stream, *mut ::core::ffi::c_char, size_t) -> ssize_t,
            >,
            zend_stream_reader_t,
        >(Some(
            _php_stream_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ));
        (*handle).handle.stream.fsizer = Some(
            php_zend_stream_fsizer as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
        ) as zend_stream_fsizer_t;
        (*handle).handle.stream.isatty = 0 as ::core::ffi::c_int;
        (*handle).handle.stream.closer =
            Some(php_zend_stream_closer as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ())
                as zend_stream_closer_t;
        (*stream).set___exposed(1 as uint16_t as uint16_t);
        _php_stream_set_option(
            stream,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        );
        return SUCCESS;
    }
    return FAILURE;
}
pub unsafe extern "C" fn php_resolve_path_for_zend(mut filename: *mut zend_string) -> *mut zend_string {
    return php_resolve_path(
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        (*filename).len,
        core_globals.include_path,
    );
}
unsafe extern "C" fn php_get_configuration_directive_for_zend(
    mut name: *mut zend_string,
) -> *mut zval {
    return cfg_get_entry_ex(name);
}
unsafe extern "C" fn php_free_request_globals() {
    clear_last_error();
    if php_zend_type_core::ptr_is_present(core_globals.php_sys_temp_dir.is_null()) {
        _efree(core_globals.php_sys_temp_dir as *mut ::core::ffi::c_void);
        core_globals.php_sys_temp_dir = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    executor_globals.filename_override = ::core::ptr::null_mut::<zend_string>();
    executor_globals.lineno_override = -(1 as ::core::ffi::c_int) as zend_long;
}
// Round 18: made pub — the harness wires this to
// zend_message_dispatcher_p (the zend_startup equivalent,
// Zend/zend.c:968).
#[no_mangle]
pub unsafe extern "C" fn php_message_handler_for_zend(
    mut message: zend_long,
    mut data: *const ::core::ffi::c_void,
) {
    match message {
        ZMSG_FAILED_INCLUDE_FOPEN => {
            let mut tmp: *mut ::core::ffi::c_char = _estrdup(data as *mut ::core::ffi::c_char);
            php_error_docref(
                b"function.include\0" as *const u8 as *const ::core::ffi::c_char,
                E_WARNING,
                b"Failed opening '%s' for inclusion (include_path='%s')\0" as *const u8
                    as *const ::core::ffi::c_char,
                php_strip_url_passwd(tmp),
                if php_zend_type_core::ptr_is_present(core_globals.include_path.is_null()) {
                    core_globals.include_path as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            _efree(tmp as *mut ::core::ffi::c_void);
        }
        ZMSG_FAILED_REQUIRE_FOPEN => {
            let mut tmp_0: *mut ::core::ffi::c_char = _estrdup(data as *mut ::core::ffi::c_char);
            zend_throw_error(
                ::core::ptr::null_mut::<zend_class_entry>(),
                b"Failed opening required '%s' (include_path='%s')\0" as *const u8
                    as *const ::core::ffi::c_char,
                php_strip_url_passwd(tmp_0),
                if php_zend_type_core::ptr_is_present(core_globals.include_path.is_null()) {
                    core_globals.include_path as *const ::core::ffi::c_char
                } else {
                    b"\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            _efree(tmp_0 as *mut ::core::ffi::c_void);
        }
        ZMSG_FAILED_HIGHLIGHT_FOPEN => {
            let mut tmp_1: *mut ::core::ffi::c_char = _estrdup(data as *mut ::core::ffi::c_char);
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed opening '%s' for highlighting\0" as *const u8
                    as *const ::core::ffi::c_char,
                php_strip_url_passwd(tmp_1),
            );
            _efree(tmp_1 as *mut ::core::ffi::c_void);
        }
        ZMSG_LOG_SCRIPT_NAME => {
            let mut ta: *mut tm = ::core::ptr::null_mut::<tm>();
            let mut tmbuf: tm = tm {
                tm_sec: 0,
                tm_min: 0,
                tm_hour: 0,
                tm_mday: 0,
                tm_mon: 0,
                tm_year: 0,
                tm_wday: 0,
                tm_yday: 0,
                tm_isdst: 0,
                tm_gmtoff: 0,
                tm_zone: ::core::ptr::null::<::core::ffi::c_char>(),
            };
            let mut curtime: time_t = 0;
            let mut datetime_str: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut asctimebuf: [::core::ffi::c_char; 52] = [0; 52];
            let mut memory_leak_buf: [::core::ffi::c_char; 4096] = [0; 4096];
            time(&raw mut curtime);
            ta = localtime_r(&raw mut curtime, &raw mut tmbuf);
            datetime_str = asctime_r(ta, &raw mut asctimebuf as *mut ::core::ffi::c_char);
            if php_zend_type_core::ptr_is_present(datetime_str.is_null()) {
                *datetime_str.offset(strlen(datetime_str).wrapping_sub(1 as size_t) as isize) =
                    0 as ::core::ffi::c_char;
                ap_php_snprintf(
                    &raw mut memory_leak_buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                    b"[%s]  Script:  '%s'\n\0" as *const u8 as *const ::core::ffi::c_char,
                    datetime_str,
                    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
                        sapi_globals.request_info.path_translated as *const ::core::ffi::c_char
                    } else {
                        b"-\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            } else {
                ap_php_snprintf(
                    &raw mut memory_leak_buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                    b"[null]  Script:  '%s'\n\0" as *const u8 as *const ::core::ffi::c_char,
                    if php_zend_type_core::ptr_is_present(sapi_globals.request_info.path_translated.is_null()) {
                        sapi_globals.request_info.path_translated as *const ::core::ffi::c_char
                    } else {
                        b"-\0" as *const u8 as *const ::core::ffi::c_char
                    },
                );
            }
            fprintf(
                stderr,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut memory_leak_buf as *mut ::core::ffi::c_char,
            );
        }
        ZMSG_MEMORY_LEAK_DETECTED
        | ZMSG_MEMORY_LEAK_REPEATED
        | ZMSG_MEMORY_LEAKS_GRAND_TOTAL
        | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_on_timeout(mut seconds: ::core::ffi::c_int) {
    core_globals.connection_status = (core_globals.connection_status as ::core::ffi::c_int
        | PHP_CONNECTION_TIMEOUT) as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn php_child_init() {
    refresh_memory_manager();
    php_clear_stat_cache(
        true_0 != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_request_startup() -> zend_result {
    let mut retval: zend_result = SUCCESS;
    zend_interned_strings_activate();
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
        core_globals.in_error_log = 0 as ::core::ffi::c_int != 0;
        core_globals.during_request_startup = 1 as ::core::ffi::c_int != 0;
        php_output_activate();
        core_globals.modules_activated = 0 as ::core::ffi::c_int != 0;
        core_globals.header_is_being_sent = 0 as ::core::ffi::c_uchar;
        core_globals.connection_status = PHP_CONNECTION_NORMAL as ::core::ffi::c_short;
        core_globals.in_user_include = 0 as ::core::ffi::c_int != 0;
        zend_activate();
        php_basic_early_rinit();
        sapi_activate();
        zend_signal_activate();
        if core_globals.max_input_time == -(1 as ::core::ffi::c_int) as zend_long {
            zend_set_timeout(
                executor_globals.timeout_seconds,
                1 as ::core::ffi::c_int != 0,
            );
        } else {
            zend_set_timeout(core_globals.max_input_time, 1 as ::core::ffi::c_int != 0);
        }
        if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null())
            && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
        {
            cwd_globals.realpath_cache_size_limit = 0 as zend_long;
        }
        if php_zend_type_core::value_is_nonzero(core_globals.expose_php as ::core::ffi::c_int) && php_zend_type_core::value_is_zero(sapi_globals.headers_sent) {
            sapi_add_header_ex(
                b"X-Powered-By: PHP/8.5.14-dev\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
        }
        if php_zend_type_core::ptr_is_present(core_globals.output_handler.is_null())
            && *core_globals
                .output_handler
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
        {
            let mut oh: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut _s: *const ::core::ffi::c_char = core_globals.output_handler;
            let mut __z: *mut zval = &raw mut oh;
            let mut __s: *mut zend_string =
                zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            php_output_start_user(&raw mut oh, 0 as size_t, PHP_OUTPUT_HANDLER_STDFLAGS);
            zval_ptr_dtor(&raw mut oh);
        } else if php_zend_type_core::value_is_nonzero(core_globals.output_buffering) {
            php_output_start_user(
                ::core::ptr::null_mut::<zval>(),
                (if core_globals.output_buffering > 1 as zend_long {
                    core_globals.output_buffering
                } else {
                    0 as zend_long
                }) as size_t,
                PHP_OUTPUT_HANDLER_STDFLAGS,
            );
        } else if core_globals.implicit_flush {
            php_output_set_implicit_flush(1 as ::core::ffi::c_int);
        }
        php_hash_environment();
        zend_activate_modules();
        core_globals.modules_activated = 1 as ::core::ffi::c_int != 0;
    } else {
        executor_globals.bailout = __orig_bailout;
        retval = FAILURE;
    }
    executor_globals.bailout = __orig_bailout;
    sapi_globals.sapi_started = 1 as ::core::ffi::c_int != 0;
    let mut max: *mut ::core::ffi::c_char =
        getenv(b"ZEND_MM_MAX_ALLOCS\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(max.is_null()) {
        zend_mm_set_max_allocs(atoll(max) as uint64_t);
    }
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_request_shutdown(mut dummy: *mut ::core::ffi::c_void) {
    let mut report_memleaks: bool = false;
    executor_globals.flags =
        (executor_globals.flags as ::core::ffi::c_int | EG_FLAGS_IN_SHUTDOWN) as uint8_t;
    executor_globals.delayed_oom.state = ZEND_OOM_STATE_NONE;
    report_memleaks = core_globals.report_memleaks;
    executor_globals.current_execute_data = ::core::ptr::null_mut::<_zend_execute_data>();
    if zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int) {
        zend_observer_fcall_end_all();
    }
    if core_globals.modules_activated {
        php_call_shutdown_functions();
    }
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
        zend_call_destructors();
    }
    executor_globals.bailout = __orig_bailout;
    let mut __orig_bailout_0: *mut sigjmp_buf = executor_globals.bailout;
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
        php_output_end_all();
    }
    executor_globals.bailout = __orig_bailout_0;
    php_deactivate_ticks();
    let mut __orig_bailout_1: *mut sigjmp_buf = executor_globals.bailout;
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
        zend_unset_timeout();
    }
    executor_globals.bailout = __orig_bailout_1;
    if core_globals.modules_activated {
        zend_deactivate_modules();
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
        php_output_deactivate();
    }
    executor_globals.bailout = __orig_bailout_2;
    if core_globals.modules_activated {
        php_free_shutdown_functions();
    }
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
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < NUM_TRACK_VARS {
            zval_ptr_dtor(
                (&raw mut core_globals.http_globals as *mut zval).offset(i as isize) as *mut zval,
            );
            core_globals.http_globals[i as usize].u1.type_info = IS_UNDEF as uint32_t;
            i += 1;
        }
    }
    executor_globals.bailout = __orig_bailout_3;
    zend_deactivate();
    php_free_request_globals();
    let mut __orig_bailout_4: *mut sigjmp_buf = executor_globals.bailout;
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
        zend_post_deactivate_modules();
    }
    executor_globals.bailout = __orig_bailout_4;
    let mut __orig_bailout_5: *mut sigjmp_buf = executor_globals.bailout;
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
        sapi_deactivate_module();
    }
    executor_globals.bailout = __orig_bailout_5;
    sapi_deactivate_destroy();
    virtual_cwd_deactivate();
    let mut __orig_bailout_6: *mut sigjmp_buf = executor_globals.bailout;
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
        php_shutdown_stream_hashes();
    }
    executor_globals.bailout = __orig_bailout_6;
    zend_arena_destroy(compiler_globals.arena);
    zend_interned_strings_deactivate();
    clear_last_error();
    let mut __orig_bailout_7: *mut sigjmp_buf = executor_globals.bailout;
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
        shutdown_memory_manager(
            compiler_globals.unclean_shutdown as ::core::ffi::c_int != 0 || !report_memleaks,
            0 as ::core::ffi::c_int != 0,
        );
    }
    executor_globals.bailout = __orig_bailout_7;
    executor_globals.delayed_oom.state = ZEND_OOM_STATE_NONE;
    zend_set_memory_limit(core_globals.memory_limit as size_t);
    zend_signal_deactivate();
    core_globals.modules_activated = 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_com_initialize() {}
unsafe extern "C" fn core_globals_dtor(mut core_globals_0: *mut php_core_globals) {
    if php_zend_type_core::ptr_is_present((*core_globals_0).php_binary.is_null()) {
        free((*core_globals_0).php_binary as *mut ::core::ffi::c_void);
    }
    php_shutdown_ticks(core_globals_0);
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_php_core(mut zend_module: *mut zend_module_entry) {
    php_info_print_table_start();
    // Round 606: php-rust display branding (see
    // ext_standard_info.rs); this row also serves --ri core.
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"PHP Version\0" as *const u8 as *const ::core::ffi::c_char,
        b"8.5.14-dev (php-rust)\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    display_ini_entries(zend_module);
}
#[no_mangle]
pub unsafe extern "C" fn php_register_extensions(
    mut ptr: *const *mut zend_module_entry,
    mut count: ::core::ffi::c_int,
) -> zend_result {
    let mut end: *const *mut zend_module_entry = ptr.offset(count as isize);
    while ptr < end {
        if php_zend_type_core::ptr_is_present((*ptr).is_null()) {
            if zend_register_internal_module(*ptr).is_null() {
                return FAILURE;
            }
        }
        ptr = ptr.offset(1);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_module_startup(
    mut sf: *mut sapi_module_struct,
    mut additional_module: *mut zend_module_entry,
) -> zend_result {
    let mut zuf: zend_utility_functions = _zend_utility_functions {
        error_function: None,
        printf_function: None,
        write_function: None,
        fopen_function: None,
        message_handler: None,
        get_configuration_directive: None,
        ticks_function: None,
        on_timeout: None,
        stream_open_function: None,
        printf_to_smart_string_function: None,
        printf_to_smart_str_function: None,
        getenv_function: None,
        resolve_path_function: None,
        random_bytes_function: None,
        random_bytes_insecure_function: None,
    };
    let mut zuv: zend_utility_values = _zend_utility_values { html_errors: false };
    let mut retval: zend_result = SUCCESS;
    let mut module_number: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut module: *mut zend_module_entry = ::core::ptr::null_mut::<zend_module_entry>();
    module_shutdown = false_0 != 0;
    module_startup = true_0 != 0;
    sapi_initialize_empty_request();
    sapi_activate();
    if module_initialized {
        return SUCCESS;
    }
    sapi_module = *sf;
    php_output_startup();
    memset(
        &raw mut core_globals as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_core_globals>() as size_t,
    );
    php_startup_ticks();
    gc_globals_ctor();
    zend_observer_startup();
    zuf.error_function = Some(
        php_error_cb
            as unsafe extern "C" fn(
                ::core::ffi::c_int,
                *mut zend_string,
                uint32_t,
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
    zuf.printf_function =
        Some(php_printf as unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t)
            as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>;
    zuf.write_function = Some(
        php_output_write as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t,
    )
        as Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
    zuf.fopen_function = Some(
        php_fopen_wrapper_for_zend
            as unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE,
    )
        as Option<unsafe extern "C" fn(*mut zend_string, *mut *mut zend_string) -> *mut FILE>;
    zuf.message_handler = Some(
        php_message_handler_for_zend
            as unsafe extern "C" fn(zend_long, *const ::core::ffi::c_void) -> (),
    )
        as Option<unsafe extern "C" fn(zend_long, *const ::core::ffi::c_void) -> ()>;
    zuf.get_configuration_directive = Some(
        php_get_configuration_directive_for_zend
            as unsafe extern "C" fn(*mut zend_string) -> *mut zval,
    )
        as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zval>;
    zuf.ticks_function = Some(php_run_ticks as unsafe extern "C" fn(::core::ffi::c_int) -> ())
        as Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
    zuf.on_timeout = Some(php_on_timeout as unsafe extern "C" fn(::core::ffi::c_int) -> ())
        as Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
    zuf.stream_open_function = Some(
        php_stream_open_for_zend as unsafe extern "C" fn(*mut zend_file_handle) -> zend_result,
    )
        as Option<unsafe extern "C" fn(*mut zend_file_handle) -> zend_result>;
    zuf.printf_to_smart_string_function = Some(
        php_printf_to_smart_string
            as unsafe extern "C" fn(
                *mut smart_string,
                *const ::core::ffi::c_char,
                ::core::ffi::VaList,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                *mut smart_string,
                *const ::core::ffi::c_char,
                ::core::ffi::VaList,
            ) -> (),
        >;
    zuf.printf_to_smart_str_function = Some(
        php_printf_to_smart_str
            as unsafe extern "C" fn(
                *mut smart_str,
                *const ::core::ffi::c_char,
                ::core::ffi::VaList,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                *mut smart_str,
                *const ::core::ffi::c_char,
                ::core::ffi::VaList,
            ) -> (),
        >;
    zuf.getenv_function = Some(
        sapi_getenv
            as unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
    )
        as Option<
            unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> *mut ::core::ffi::c_char,
        >;
    zuf.resolve_path_function = Some(
        php_resolve_path_for_zend as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    )
        as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    zuf.random_bytes_function = Some(
        php_random_bytes_ex
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
                *mut ::core::ffi::c_char,
                size_t,
            ) -> zend_result,
    )
        as Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
                *mut ::core::ffi::c_char,
                size_t,
            ) -> zend_result,
        >;
    zuf.random_bytes_insecure_function = Some(
        php_random_bytes_insecure_for_zend
            as unsafe extern "C" fn(
                *mut zend_random_bytes_insecure_state,
                *mut ::core::ffi::c_void,
                size_t,
            ) -> (),
    )
        as Option<
            unsafe extern "C" fn(
                *mut zend_random_bytes_insecure_state,
                *mut ::core::ffi::c_void,
                size_t,
            ) -> (),
        >;
    zend_startup(&raw mut zuf);
    zend_reset_lc_ctype_locale();
    zend_update_current_locale();
    tzset();
    le_index_ptr = zend_register_list_destructors_ex(
        None,
        None,
        b"index pointer\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    php_binary_init();
    register_main_symbols(module_number);
    zend_stream_init();
    php_init_config();
    zend_stream_shutdown();
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        MODULE_PERSISTENT,
    );
    zend_register_standard_ini_entries();
    if php_zend_type_core::ptr_is_present(core_globals.open_basedir.is_null()) && php_zend_type_core::value_is_nonzero(*core_globals.open_basedir as ::core::ffi::c_int)
    {
        cwd_globals.realpath_cache_size_limit = 0 as zend_long;
    }
    core_globals.have_called_openlog = 0 as ::core::ffi::c_int != 0;
    if php_init_stream_wrappers(module_number) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        fprintf(
            stderr,
            b"PHP:  Unable to initialize stream url wrappers.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    zuv.html_errors = 1 as ::core::ffi::c_int != 0;
    php_startup_auto_globals();
    zend_set_utility_values(&raw mut zuv);
    php_startup_sapi_content_types();
    zend_startup_system_id();
    if php_register_internal_extensions_func.expect("non-null function pointer")()
        == FAILURE as ::core::ffi::c_int
    {
        fprintf(
            stderr,
            b"Unable to start builtin modules\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(additional_module.is_null()) && zend_register_internal_module(additional_module).is_null() {
        return FAILURE;
    }
    php_ini_register_extensions();
    zend_startup_modules();
    zend_startup_extensions();
    zend_collect_module_handlers();
    if php_zend_type_core::ptr_is_present(sapi_module.additional_functions.is_null()) {
        module = zend_hash_str_find_ptr(
            &raw mut module_registry,
            b"standard\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zend_module_entry;
        if php_zend_type_core::ptr_is_present(module.is_null()) {
            executor_globals.current_module = module as *mut _zend_module_entry;
            zend_register_functions(
                ::core::ptr::null_mut::<zend_class_entry>(),
                sapi_module.additional_functions,
                ::core::ptr::null_mut::<HashTable>(),
                MODULE_PERSISTENT,
            );
            executor_globals.current_module = ::core::ptr::null_mut::<_zend_module_entry>();
        }
    }
    zend_disable_functions(zend_ini_string_ex(
        b"disable_functions\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"disable_functions\0" as *const u8 as *const ::core::ffi::c_char),
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<bool>(),
    ));
    module = zend_hash_str_find_ptr(
        &raw mut module_registry,
        b"core\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_module_entry;
    if php_zend_type_core::ptr_is_present(module.is_null()) {
        (*module).version = PHP_VERSION.as_ptr();
        (*module).info_func =
            Some(zm_info_php_core as unsafe extern "C" fn(*mut zend_module_entry) -> ())
                as Option<unsafe extern "C" fn(*mut zend_module_entry) -> ()>;
    }
    zend_observer_post_startup();
    zend_init_internal_run_time_cache();
    zend_finalize_system_id();
    module_initialized = true_0 != 0;
    if zend_post_startup() as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int {
        return FAILURE;
    }
    let mut directives: [C2RustUnnamed_19; 2] = [
        C2RustUnnamed_19 {
            error_level: E_DEPRECATED as ::core::ffi::c_long,
            phrase: b"Directive '%s' is deprecated\0" as *const u8 as *const ::core::ffi::c_char,
            directives: [
                b"allow_url_include\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
            ],
        },
        C2RustUnnamed_19 {
            error_level: E_CORE_ERROR as ::core::ffi::c_long,
            phrase: b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const ::core::ffi::c_char,
            directives: [
                b"allow_call_time_pass_reference\0" as *const u8 as *const ::core::ffi::c_char,
                b"asp_tags\0" as *const u8 as *const ::core::ffi::c_char,
                b"define_syslog_variables\0" as *const u8 as *const ::core::ffi::c_char,
                b"highlight.bg\0" as *const u8 as *const ::core::ffi::c_char,
                b"magic_quotes_gpc\0" as *const u8 as *const ::core::ffi::c_char,
                b"magic_quotes_runtime\0" as *const u8 as *const ::core::ffi::c_char,
                b"magic_quotes_sybase\0" as *const u8 as *const ::core::ffi::c_char,
                b"register_globals\0" as *const u8 as *const ::core::ffi::c_char,
                b"register_long_arrays\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode_gid\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode_include_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode_exec_dir\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode_allowed_env_vars\0" as *const u8 as *const ::core::ffi::c_char,
                b"safe_mode_protected_env_vars\0" as *const u8 as *const ::core::ffi::c_char,
                b"zend.ze1_compatibility_mode\0" as *const u8 as *const ::core::ffi::c_char,
                b"track_errors\0" as *const u8 as *const ::core::ffi::c_char,
                b"disable_classes\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            ],
        },
    ];
    let mut i: ::core::ffi::c_uint = 0;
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
        i = 0 as ::core::ffi::c_uint;
        while i < 2 as ::core::ffi::c_uint {
            let mut p: *mut *const ::core::ffi::c_char =
                &raw mut (*(&raw mut directives as *mut C2RustUnnamed_19).offset(i as isize))
                    .directives as *mut *const ::core::ffi::c_char;
            while php_zend_type_core::ptr_is_present((*p).is_null()) {
                let mut value: zend_long = 0;
                if cfg_get_long(*p as *mut ::core::ffi::c_char, &raw mut value)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                    && php_zend_type_core::value_is_nonzero(value)
                {
                    zend_error(
                        directives[i as usize].error_level as ::core::ffi::c_int,
                        directives[i as usize].phrase,
                        *p,
                    );
                }
                p = p.offset(1);
            }
            i = i.wrapping_add(1);
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        retval = FAILURE;
    }
    executor_globals.bailout = __orig_bailout;
    virtual_cwd_deactivate();
    sapi_deactivate();
    module_startup = false_0 != 0;
    clear_last_error();
    shutdown_memory_manager(1 as ::core::ffi::c_int != 0, 0 as ::core::ffi::c_int != 0);
    virtual_cwd_activate();
    zend_interned_strings_switch_storage(1 as ::core::ffi::c_int != 0);
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn php_module_shutdown_wrapper(
    mut sapi_globals_0: *mut sapi_module_struct,
) -> ::core::ffi::c_int {
    php_module_shutdown();
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_module_shutdown() {
    let mut module_number: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    module_shutdown = true_0 != 0;
    if !module_initialized {
        return;
    }
    zend_interned_strings_switch_storage(0 as ::core::ffi::c_int != 0);
    sapi_flush();
    zend_shutdown();
    php_shutdown_stream_wrappers(module_number);
    zend_unregister_ini_entries_ex(module_number, MODULE_PERSISTENT);
    php_shutdown_config();
    clear_last_error();
    zend_ini_shutdown();
    shutdown_memory_manager(
        compiler_globals.unclean_shutdown,
        1 as ::core::ffi::c_int != 0,
    );
    php_output_shutdown();
    zend_interned_strings_dtor();
    if zend_post_shutdown_cb.is_some() {
        let mut cb: Option<unsafe extern "C" fn() -> ()> = zend_post_shutdown_cb;
        zend_post_shutdown_cb = None;
        cb.expect("non-null function pointer")();
    }
    module_initialized = false_0 != 0;
    core_globals_dtor(&raw mut core_globals);
    gc_globals_dtor();
    zend_observer_shutdown();
}
#[no_mangle]
pub unsafe extern "C" fn php_execute_script_ex(
    mut primary_file: *mut zend_file_handle,
    mut retval: *mut zval,
) -> bool {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut prepend_file_p: *mut zend_file_handle = ::core::ptr::null_mut::<zend_file_handle>();
    let mut append_file_p: *mut zend_file_handle = ::core::ptr::null_mut::<zend_file_handle>();
    let mut prepend_file: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_16 {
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
    let mut append_file: zend_file_handle = _zend_file_handle {
        handle: C2RustUnnamed_16 {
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
    let mut old_cwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut use_heap: bool = false;
    let mut result: bool = true_0 != 0;
    use_heap = (4096 as ::core::ffi::c_int > 32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    old_cwd = (if php_zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if 4096 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 4096 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 4096 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 4096 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 4096 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 4096 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 4096 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 4096 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 4096 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 4096 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 4096 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 4096 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 4096 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 4096 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 4096 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 4096 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 4096 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 4096 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 4096 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 4096 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 4096 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 4096 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 4096 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 4096 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 4096 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 4096 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 4096 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 4096 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 4096 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 4096 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 4096 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(4096 as size_t)
            } else {
                _emalloc_huge(4096 as size_t)
            }
        } else {
            _emalloc(4096 as size_t)
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            4096 as ::core::ffi::c_int as ::core::ffi::c_ulong as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_char;
    *old_cwd.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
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
        let mut realfile: [::core::ffi::c_char; 4096] = [0; 4096];
        core_globals.during_request_startup = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_present((*primary_file).filename.is_null()) && php_zend_type_core::flags_are_clear(sapi_globals.options, SAPI_OPTION_NO_CHDIR) {
            ({
                let mut __x: *mut ::core::ffi::c_char = getcwd(
                    old_cwd,
                    (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
                    as *mut ::core::ffi::c_char;
            });
            virtual_chdir_file(
                &raw mut (*(*primary_file).filename).val as *mut ::core::ffi::c_char,
                Some(
                    chdir as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
                ),
            );
        }
        if php_zend_type_core::ptr_is_present((*primary_file).filename.is_null())
            && !zend_string_equals_cstr(
                (*primary_file).filename,
                b"Standard input code\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                    .wrapping_sub(1 as size_t),
            )
            && php_zend_type_core::ptr_is_absent((*primary_file).opened_path.is_null())
            && (*primary_file).type_0 as ::core::ffi::c_int
                != ZEND_HANDLE_FILENAME as ::core::ffi::c_int
        {
            if !expand_filepath(
                &raw mut (*(*primary_file).filename).val as *mut ::core::ffi::c_char,
                &raw mut realfile as *mut ::core::ffi::c_char,
            )
            .is_null()
            {
                (*primary_file).opened_path = zend_string_init(
                    &raw mut realfile as *mut ::core::ffi::c_char,
                    strlen(&raw mut realfile as *mut ::core::ffi::c_char),
                    0 as ::core::ffi::c_int != 0,
                );
                zend_hash_add_empty_element(
                    &raw mut executor_globals.included_files,
                    (*primary_file).opened_path,
                );
            }
        }
        if php_zend_type_core::ptr_is_present(core_globals.auto_prepend_file.is_null())
            && *core_globals
                .auto_prepend_file
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
        {
            zend_stream_init_filename(&raw mut prepend_file, core_globals.auto_prepend_file);
            prepend_file_p = &raw mut prepend_file;
        }
        if php_zend_type_core::ptr_is_present(core_globals.auto_append_file.is_null())
            && *core_globals
                .auto_append_file
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
        {
            zend_stream_init_filename(&raw mut append_file, core_globals.auto_append_file);
            append_file_p = &raw mut append_file;
        }
        if core_globals.max_input_time != -(1 as ::core::ffi::c_int) as zend_long {
            zend_set_timeout(
                zend_ini_long(
                    b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char,
                    strlen(b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char),
                    0 as ::core::ffi::c_int,
                ),
                0 as ::core::ffi::c_int != 0,
            );
        }
        if php_zend_type_core::ptr_is_present(prepend_file_p.is_null()) && php_zend_type_core::value_is_nonzero(result as ::core::ffi::c_int) {
            result = zend_execute_script(
                ZEND_REQUIRE,
                ::core::ptr::null_mut::<zval>(),
                prepend_file_p,
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int;
        }
        if result {
            result = zend_execute_script(ZEND_REQUIRE, retval, primary_file) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present(append_file_p.is_null()) && php_zend_type_core::value_is_nonzero(result as ::core::ffi::c_int) {
            result =
                zend_execute_script(ZEND_REQUIRE, ::core::ptr::null_mut::<zval>(), append_file_p)
                    as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int;
        }
    } else {
        executor_globals.bailout = __orig_bailout;
        result = false_0 != 0;
    }
    executor_globals.bailout = __orig_bailout;
    if php_zend_type_core::ptr_is_present(prepend_file_p.is_null()) {
        zend_destroy_file_handle(prepend_file_p);
    }
    if php_zend_type_core::ptr_is_present(append_file_p.is_null()) {
        zend_destroy_file_handle(append_file_p);
    }
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        let mut __orig_bailout_0: *mut sigjmp_buf = executor_globals.bailout;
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
            zend_exception_error(executor_globals.exception, E_ERROR);
        }
        executor_globals.bailout = __orig_bailout_0;
    }
    if *old_cwd.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\0' as i32 {
        ({
            let mut __x: ::core::ffi::c_int = chdir(old_cwd) as ::core::ffi::c_int;
        });
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(old_cwd as *mut ::core::ffi::c_void);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn php_execute_script(mut primary_file: *mut zend_file_handle) -> bool {
    return php_execute_script_ex(primary_file, ::core::ptr::null_mut::<zval>());
}
#[no_mangle]
pub unsafe extern "C" fn php_execute_simple_script(
    mut primary_file: *mut zend_file_handle,
    mut ret: *mut zval,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut old_cwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut use_heap: bool = false;
    executor_globals.exit_status = 0 as ::core::ffi::c_int;
    use_heap = (4096 as ::core::ffi::c_int > 32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    old_cwd = (if php_zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if 4096 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                _emalloc_8()
            } else if 4096 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
                _emalloc_16()
            } else if 4096 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
                _emalloc_24()
            } else if 4096 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
                _emalloc_32()
            } else if 4096 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
                _emalloc_40()
            } else if 4096 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
                _emalloc_48()
            } else if 4096 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
                _emalloc_56()
            } else if 4096 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
                _emalloc_64()
            } else if 4096 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
                _emalloc_80()
            } else if 4096 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
                _emalloc_96()
            } else if 4096 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
                _emalloc_112()
            } else if 4096 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
                _emalloc_128()
            } else if 4096 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
                _emalloc_160()
            } else if 4096 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
                _emalloc_192()
            } else if 4096 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
                _emalloc_224()
            } else if 4096 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
                _emalloc_256()
            } else if 4096 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
                _emalloc_320()
            } else if 4096 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
                _emalloc_384()
            } else if 4096 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
                _emalloc_448()
            } else if 4096 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
                _emalloc_512()
            } else if 4096 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
                _emalloc_640()
            } else if 4096 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
                _emalloc_768()
            } else if 4096 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
                _emalloc_896()
            } else if 4096 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
                _emalloc_1024()
            } else if 4096 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
                _emalloc_1280()
            } else if 4096 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
                _emalloc_1536()
            } else if 4096 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
                _emalloc_1792()
            } else if 4096 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
                _emalloc_2048()
            } else if 4096 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
                _emalloc_2560()
            } else if 4096 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
                _emalloc_3072()
            } else if 4096 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(4096 as size_t)
            } else {
                _emalloc_huge(4096 as size_t)
            }
        } else {
            _emalloc(4096 as size_t)
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            4096 as ::core::ffi::c_int as ::core::ffi::c_ulong as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut ::core::ffi::c_char;
    *old_cwd.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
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
        core_globals.during_request_startup = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_present((*primary_file).filename.is_null()) && php_zend_type_core::flags_are_clear(sapi_globals.options, SAPI_OPTION_NO_CHDIR) {
            ({
                let mut __x: *mut ::core::ffi::c_char = getcwd(
                    old_cwd,
                    (4096 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
                )
                    as *mut ::core::ffi::c_char;
            });
            virtual_chdir_file(
                &raw mut (*(*primary_file).filename).val as *mut ::core::ffi::c_char,
                Some(
                    chdir as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
                ),
            );
        }
        zend_execute_scripts(ZEND_REQUIRE, ret, 1 as ::core::ffi::c_int, primary_file);
    }
    executor_globals.bailout = __orig_bailout;
    if *old_cwd.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\0' as i32 {
        ({
            let mut __x: ::core::ffi::c_int = chdir(old_cwd) as ::core::ffi::c_int;
        });
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(old_cwd as *mut ::core::ffi::c_void);
    }
    return executor_globals.exit_status;
}
#[no_mangle]
pub unsafe extern "C" fn php_handle_aborted_connection() {
    core_globals.connection_status = PHP_CONNECTION_ABORTED as ::core::ffi::c_short;
    php_output_set_status(PHP_OUTPUT_DISABLED);
    if !core_globals.ignore_user_abort {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/main/main.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2768 as uint32_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_handle_auth_data(
    mut auth: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut auth_len: size_t = if php_zend_type_core::ptr_is_present(auth.is_null()) {
        strlen(auth)
    } else {
        0 as size_t
    };
    if php_zend_type_core::ptr_is_present(auth.is_null())
        && php_zend_type_core::value_is_positive(auth_len)
        && zend_binary_strncasecmp(
            auth,
            auth_len,
            b"Basic \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
    {
        let mut pass: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        user = php_base64_decode(
            (auth as *const ::core::ffi::c_uchar).offset(6 as ::core::ffi::c_int as isize),
            auth_len.wrapping_sub(6 as size_t),
        );
        if php_zend_type_core::ptr_is_present(user.is_null()) {
            pass = strchr(&raw mut (*user).val as *mut ::core::ffi::c_char, ':' as i32);
            if php_zend_type_core::ptr_is_present(pass.is_null()) {
                let fresh0 = pass;
                pass = pass.offset(1);
                *fresh0 = '\0' as i32 as ::core::ffi::c_char;
                sapi_globals.request_info.auth_user = _estrndup(
                    &raw mut (*user).val as *mut ::core::ffi::c_char,
                    (*user).len,
                );
                if strlen(pass) > 0 as size_t {
                    sapi_globals.request_info.auth_password = _estrdup(pass);
                }
                ret = 0 as ::core::ffi::c_int;
            }
            zend_string_free(user as *mut zend_string);
        }
    }
    if ret == -(1 as ::core::ffi::c_int) {
        sapi_globals.request_info.auth_password = ::core::ptr::null_mut::<::core::ffi::c_char>();
        // C: SG(request_info).auth_user = SG(request_info).auth_password = NULL
        // (main/main.c:2799) — chained assignment; c2rust dropped the
        // trailing `= NULL`, leaving auth_user = the stale
        // auth_password. Set both to NULL explicitly.
        sapi_globals.request_info.auth_password =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        sapi_globals.request_info.auth_user =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else {
        sapi_globals.request_info.auth_digest = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if ret == -(1 as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_present(auth.is_null())
        && php_zend_type_core::value_is_positive(auth_len)
        && zend_binary_strncasecmp(
            auth,
            auth_len,
            b"Digest \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
    {
        sapi_globals.request_info.auth_digest =
            _estrdup(auth.offset(7 as ::core::ffi::c_int as isize));
        ret = 0 as ::core::ffi::c_int;
    }
    if ret == -(1 as ::core::ffi::c_int) {
        sapi_globals.request_info.auth_digest = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn php_lint_script(mut file: *mut zend_file_handle) -> zend_result {
    let mut op_array: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut retval: zend_result = FAILURE;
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
        op_array = zend_compile_file.expect("non-null function pointer")(file, ZEND_INCLUDE);
        if php_zend_type_core::ptr_is_present(op_array.is_null()) {
            destroy_op_array(op_array);
            _efree(op_array as *mut ::core::ffi::c_void);
            retval = SUCCESS;
        }
    }
    executor_globals.bailout = __orig_bailout;
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
        zend_exception_error(executor_globals.exception, E_ERROR);
    }
    return retval;
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const USE_PATH: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_SYSLOG_FILTER_ALL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_SYSLOG_FILTER_NO_CTRL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_SYSLOG_FILTER_ASCII: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_SYSLOG_FILTER_RAW: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_INI_STAGE_STARTUP: ::core::ffi::c_int = ZEND_INI_STAGE_STARTUP;
pub const PHP_INI_STAGE_DEACTIVATE: ::core::ffi::c_int = ZEND_INI_STAGE_DEACTIVATE;
pub const PHP_INI_STAGE_RUNTIME: ::core::ffi::c_int = ZEND_INI_STAGE_RUNTIME;
pub const PHP_INI_STAGE_HTACCESS: ::core::ffi::c_int = ZEND_INI_STAGE_HTACCESS;
pub const SAPI_OPTION_NO_CHDIR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_DISPLAY_ERRORS_STDOUT: ::core::ffi::c_int = 1;
pub const PHP_DISPLAY_ERRORS_STDERR: ::core::ffi::c_int = 2;
#[inline]
unsafe extern "C" fn php_base64_decode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    return php_base64_decode_ex(str, len, 0 as ::core::ffi::c_int != 0);
}
pub const ENT_HTML_QUOTE_DOUBLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ENT_HTML_SUBSTITUTE_ERRORS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ENT_COMPAT: ::core::ffi::c_int = ENT_HTML_QUOTE_DOUBLE;
pub const NUM_TRACK_VARS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    if php_zend_type_core::ptr_is_absent((*str).c.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (len >= (*str).a.wrapping_sub((*str).len)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if persistent {
            _smart_string_alloc_persistent(str, len);
        } else {
            _smart_string_alloc(str, len);
        }
    }
    return (*str).len.wrapping_add(len);
}
#[inline(always)]
unsafe extern "C" fn smart_string_0(mut str: *mut smart_string) {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        *(*str).c.offset((*str).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendl_ex(
    mut dest: *mut smart_string,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_string_alloc(dest, len, persistent);
    memcpy(
        (*dest).c.offset((*dest).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*dest).len = new_len;
}
pub unsafe extern "C" fn register_main_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_string_constant(
        b"PHP_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        b"8.5.14-dev\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_MAJOR_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_MINOR_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_RELEASE_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        14 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_EXTRA_VERSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        b"-dev\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_VERSION_ID\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        80514 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_BUILD_DATE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        &raw const php_build_date as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"PHP_ZTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_bool_constant(
        b"PHP_DEBUG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_OS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
        b"Linux\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_OS_FAMILY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        b"Linux\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"DEFAULT_INCLUDE_PATH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        b".:\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PEAR_INSTALL_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PEAR_EXTENSION_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/lib/php/extensions/no-debug-non-zts-20250925\0" as *const u8
            as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_EXTENSION_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/lib/php/extensions/no-debug-non-zts-20250925\0" as *const u8
            as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_PREFIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_BINDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/bin\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_SBINDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/sbin\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_MANDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/php/man\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_LIBDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/lib/php\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_DATADIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/share/php\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_SYSCONFDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/etc\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_LOCALSTATEDIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/var\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_CONFIG_FILE_PATH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        b"/usr/local/lib\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_CONFIG_FILE_SCAN_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_SHLIB_SUFFIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        b"so\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_EOL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_MAXPATHLEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        4096 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_INT_MAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        9223372036854775807 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_INT_MIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        -(9223372036854775807 as zend_long) - 1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_INT_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_FD_SETSIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1024 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_FLOAT_DIG\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        15 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_double_constant(
        b"PHP_FLOAT_EPSILON\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        2.2204460492503131e-16f64,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_double_constant(
        b"PHP_FLOAT_MAX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        1.7976931348623157e+308f64,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_double_constant(
        b"PHP_FLOAT_MIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        2.2250738585072014e-308f64,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_START\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_WRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_FLUSH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        0x4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_CLEAN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_FINAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        0x8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_CONT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_END\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        0x8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_CLEANABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t).wrapping_sub(1 as size_t),
        0x10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_FLUSHABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t).wrapping_sub(1 as size_t),
        0x20 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_REMOVABLE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t).wrapping_sub(1 as size_t),
        0x40 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_STDFLAGS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        0x70 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_STARTED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        0x1000 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_DISABLED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        0x2000 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"PHP_OUTPUT_HANDLER_PROCESSED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t).wrapping_sub(1 as size_t),
        0x4000 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_OK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_INI_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_FORM_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_PARTIAL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_NO_FILE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_NO_TMP_DIR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_CANT_WRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"UPLOAD_ERR_EXTENSION\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_SAPI\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        sapi_module.name,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_string_constant(
        b"PHP_BINARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        if php_zend_type_core::ptr_is_present(core_globals.php_binary.is_null()) {
            core_globals.php_binary as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        module_number,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_PARSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const E_CORE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_long;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const E_COMPILE_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_long;
pub const E_USER_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_long;
pub const E_USER_WARNING: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_long;
pub const E_USER_NOTICE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_long;
pub const E_RECOVERABLE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const E_USER_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_long;
pub const E_DONT_BAIL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_long;
pub const E_ALL: ::core::ffi::c_int = E_ERROR
    | E_WARNING
    | E_PARSE
    | E_NOTICE
    | E_CORE_ERROR
    | E_CORE_WARNING
    | E_COMPILE_ERROR
    | E_COMPILE_WARNING
    | E_USER_ERROR
    | E_USER_WARNING
    | E_USER_NOTICE
    | E_RECOVERABLE_ERROR
    | E_DEPRECATED
    | E_USER_DEPRECATED;
pub const E_CORE: ::core::ffi::c_int = E_CORE_ERROR | E_CORE_WARNING;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"highlight.comment\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"#FF8000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_color_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"highlight.default\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"#0000BB\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_color_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"highlight.html\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"#000000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_color_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"highlight.keyword\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"#007700\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_color_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"highlight.string\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"#DD0000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_color_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"display_errors\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDisplayErrors
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 10 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                display_errors_mode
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
            name: b"display_startup_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 11 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"enable_dl\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 9 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"expose_php\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 448 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"docref_root\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 456 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"docref_ext\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 464 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"html_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 451 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"xmlrpc_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 452 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"xmlrpc_error_number\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 472 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_input_time\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"ignore_user_abort\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 290 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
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
            name: b"implicit_flush\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 8 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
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
            name: b"log_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 12 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"ignore_repeated_errors\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 13 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"ignore_repeated_source\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 14 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"report_memleaks\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateReportMemleaks
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 15 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"report_zend_debug\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 493 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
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
            name: b"output_buffering\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"output_handler\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 16 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"register_argc_argv\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 449 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"auto_globals_jit\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 450 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"short_open_tag\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 82 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut compiler_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"unserialize_callback_func\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"serialize_precision\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnSetSerializePrecision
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"arg_separator.output\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStrNotEmpty
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 208 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"&\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"arg_separator.input\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateStrNotEmpty
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 216 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"&\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"auto_append_file\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 176 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"auto_prepend_file\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 168 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"doc_root\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 72 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"default_charset\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDefaultCharset
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 408 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut sapi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"default_mimetype\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateDefaultMimeTye
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 400 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut sapi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"text/html\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateInternalEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 192 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"input_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateInputEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 184 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"output_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateOutputEncoding
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 200 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"error_log\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateErrorLog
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"error_log_mode\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 616 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0644\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"extension_dir\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 112 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"/usr/local/lib/php/extensions/no-debug-non-zts-20250925\0" as *const u8
                as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 56]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"sys_temp_dir\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 128 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"include_path\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b".:\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateTimeout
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"30\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"open_basedir\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateBaseDir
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"file_uploads\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 489 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"upload_max_filesize\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2M\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"post_max_size\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 424 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut sapi_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"8M\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"upload_tmp_dir\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 136 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_input_nesting_level\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLongGEZero
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 528 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"64\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_input_vars\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateLongGEZero
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 536 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1000\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"user_dir\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"variables_order\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 224 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"EGPCS\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"request_order\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 560 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"error_append_string\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 152 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"error_prepend_string\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 160 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"SMTP\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"localhost\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"smtp_port\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"25\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"mail.add_x_header\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 584 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"mail.mixed_lf_and_crlf\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 585 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"mail.cr_lf_mode\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMailCrLfMode
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 576 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"crlf\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"mail.log\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateMailLog
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 568 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"browscap\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnChangeBrowscap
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_memory_limit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnChangeMaxMemoryLimit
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"memory_limit\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnChangeMemoryLimit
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"128M\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"memory_hard_limit_percent\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnChangeMemoryHardLimitPercent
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"precision\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnSetPrecision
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"14\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"sendmail_from\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"sendmail_path\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"/usr/sbin/sendmail -t -i\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"mail.force_extra_parameters\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnChangeMailForceExtra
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
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"disable_functions\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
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
            name: b"max_file_uploads\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"20\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"max_multipart_body_parts\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: None,
            mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"-1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"allow_url_fopen\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 491 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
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
            name: b"allow_url_include\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 587 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"enable_post_data_reading\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 492 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"1\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"realpath_cache_size\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 24 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut cwd_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"4096K\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"realpath_cache_ttl\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut cwd_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"120\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"user_ini.filename\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 544 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b".user.ini\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"user_ini.cache_ttl\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 552 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"300\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"hard_timeout\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 584 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut executor_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"2\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"syslog.facility\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnSetFacility
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 592 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"LOG_USER\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"syslog.ident\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 600 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"php\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"syslog.filter\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnSetLogFilter
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 608 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut core_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"no-ctrl\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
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
