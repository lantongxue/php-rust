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
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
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
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn log2(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn zend_class_init_statics(ce: *mut zend_class_entry);
    fn _zend_bailout(filename: *const ::core::ffi::c_char, lineno: uint32_t) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_get_executed_lineno() -> uint32_t;
    fn zend_fetch_class(
        class_name: *mut zend_string,
        fetch_type: uint32_t,
    ) -> *mut zend_class_entry;
    fn zend_get_constant_str(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut zval;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_stat(
        stream: *mut php_stream,
        ssb: *mut php_stream_statbuf,
    ) -> ::core::ffi::c_int;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn zend_hash_apply_with_arguments(
        ht: *mut HashTable,
        apply_func: apply_func_args_t,
        _: ::core::ffi::c_int,
        ...
    );
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn xdebug_llist_alloc(dtor: xdebug_llist_dtor) -> *mut xdebug_llist;
    fn xdebug_llist_insert_next(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        p: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_remove(
        l: *mut xdebug_llist,
        e: *mut xdebug_llist_element,
        user: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn xdebug_llist_destroy(l: *mut xdebug_llist, user: *mut ::core::ffi::c_void);
    fn xdebug_hash_alloc(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
    ) -> *mut xdebug_hash;
    fn xdebug_hash_alloc_with_sort(
        slots: ::core::ffi::c_int,
        dtor: xdebug_hash_dtor_t,
        sort_func: xdebug_hash_apply_sorter_t,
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
    fn xdebug_hash_apply_with_argument(
        h: *mut xdebug_hash,
        user: *mut ::core::ffi::c_void,
        cb: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut xdebug_hash_element,
                *mut ::core::ffi::c_void,
            ) -> (),
        >,
        argument: *mut ::core::ffi::c_void,
    );
    fn xdebug_hash_destroy(h: *mut xdebug_hash);
    fn xdebug_set_in_ex(
        set: *mut xdebug_set,
        position: ::core::ffi::c_uint,
        noisy: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_addl(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        le: ::core::ffi::c_int,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const ::core::ffi::c_char, ...);
    fn xdebug_str_addc(xs: *mut xdebug_str, letter: ::core::ffi::c_char);
    fn xdebug_str_new() -> *mut xdebug_str;
    fn xdebug_str_create_from_char(c: *mut ::core::ffi::c_char) -> *mut xdebug_str;
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_destroy(s: *mut xdebug_str);
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_sprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xdebug_base64_decode(
        data: *mut ::core::ffi::c_uchar,
        data_len: size_t,
        new_len: *mut size_t,
    ) -> *mut ::core::ffi::c_uchar;
    fn xdebug_get_pid() -> zend_ulong;
    fn xdebug_path_maps_local_to_remote(
        local_path: *const ::core::ffi::c_char,
        local_line: size_t,
        remote_path: *mut *mut xdebug_str,
        remote_line: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn xdebug_path_maps_remote_to_local(
        remote_path: *const ::core::ffi::c_char,
        remote_line: size_t,
        local_path: *mut *mut xdebug_str,
        local_line: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn xdebug_get_stack_frame(nr: ::core::ffi::c_int) -> *mut function_stack_entry;
    fn xdebug_declared_var_hash_from_llist(list: *mut xdebug_llist) -> *mut xdebug_hash;
    fn xdebug_lib_set_active_data(execute_data: *mut zend_execute_data);
    fn xdebug_lib_set_active_stack_entry(fse: *mut function_stack_entry);
    fn xdebug_lib_set_active_symbol_table(symbol_table: *mut HashTable);
    fn xdebug_lib_has_active_symbol_table() -> ::core::ffi::c_int;
    fn xdebug_lib_get_active_data() -> *mut zend_execute_data;
    fn xdebug_lib_get_active_symbol_table() -> *mut HashTable;
    fn xdebug_lib_register_compiled_variables(fse: *mut function_stack_entry);
    fn xdebug_lib_path_mapping_enabled() -> bool;
    fn xdebug_is_printable(str: *const ::core::ffi::c_char, len: size_t) -> bool;
    fn xdebug_zstr_path_to_url(string: *mut zend_string) -> *mut ::core::ffi::c_char;
    fn xdebug_xdebug_str_path_to_url(
        string: *mut xdebug_str,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_path_from_url(fileurl: *mut zend_string) -> *mut ::core::ffi::c_char;
    fn xdebug_brk_info_ctor() -> *mut xdebug_brk_info;
    fn xdebug_brk_info_dtor(brk: *mut xdebug_brk_info);
    fn xdebug_llist_brk_dtor(dummy: *mut ::core::ffi::c_void, brk: *mut xdebug_brk_info);
    fn xdebug_hash_brk_dtor(brk: *mut xdebug_brk_info);
    fn xdebug_hash_eval_info_dtor(ei: *mut xdebug_eval_info);
    fn xdebug_abort_debugger();
    fn xdebug_mark_debug_connection_active();
    fn xdebug_mark_debug_connection_not_active();
    fn xdebug_do_eval(
        eval_string: *mut ::core::ffi::c_char,
        ret_zval: *mut zval,
        return_message: *mut *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn xdebug_debugger_check_evaled_code_zstr(
        filename_in: *mut zend_string,
        filename_out: *mut *mut zend_string,
    ) -> bool;
    fn xdebug_debugger_check_evaled_code_xdebug_str(
        filename_in: *mut xdebug_str,
        filename_out: *mut *mut zend_string,
    ) -> bool;
    fn xdebug_debugger_set_has_line_breakpoints(fse: *mut function_stack_entry);
    fn xdebug_debugger_map_remote_to_local(
        remote_filename: *mut zend_string,
        remote_lineno: ::core::ffi::c_int,
        local_path: *mut *mut xdebug_str,
        local_line: *mut size_t,
        must_free: *mut bool,
    ) -> ::core::ffi::c_int;
    fn xdebug_get_profiler_filename() -> *mut ::core::ffi::c_char;
    fn xdebug_cmd_arg_dtor(arg: *mut xdebug_dbgp_arg);
    fn xdebug_cmd_parse(
        line: *const ::core::ffi::c_char,
        cmd: *mut *mut ::core::ffi::c_char,
        ret_args: *mut *mut xdebug_dbgp_arg,
    ) -> ::core::ffi::c_int;
    fn xdebug_xml_node_init_ex(
        tag: *const ::core::ffi::c_char,
        free_tag: ::core::ffi::c_int,
    ) -> *mut xdebug_xml_node;
    fn xdebug_xml_add_attribute_exl(
        xml: *mut xdebug_xml_node,
        attribute: *const ::core::ffi::c_char,
        attribute_len: size_t,
        value: *const ::core::ffi::c_char,
        value_len: size_t,
        free_name: ::core::ffi::c_int,
        free_value: ::core::ffi::c_int,
    );
    fn xdebug_xml_add_child(xml: *mut xdebug_xml_node, child: *mut xdebug_xml_node);
    fn xdebug_xml_add_text_ex(
        xml: *mut xdebug_xml_node,
        text: *mut ::core::ffi::c_char,
        length: ::core::ffi::c_int,
        free_text: ::core::ffi::c_int,
        encode: ::core::ffi::c_int,
    );
    fn xdebug_xml_add_text(xml: *mut xdebug_xml_node, text: *mut ::core::ffi::c_char);
    fn xdebug_xml_get_attribute_value(
        xml: *mut xdebug_xml_node,
        attribute: *const ::core::ffi::c_char,
    ) -> *mut xdebug_str;
    fn xdebug_xml_return_node(node: *mut xdebug_xml_node, output: *mut xdebug_str);
    fn xdebug_xml_node_dtor(xml: *mut xdebug_xml_node);
    static mut xdebug_globals: zend_xdebug_globals;
    fn xdebug_strip_php_stack_trace(
        buffer: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_arg_ctor() -> *mut xdebug_arg;
    fn xdebug_arg_dtor(arg: *mut xdebug_arg);
    fn xdebug_join(
        delim: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        begin: ::core::ffi::c_int,
        end: ::core::ffi::c_int,
    ) -> *mut xdebug_str;
    fn xdebug_explode(
        delim: *const ::core::ffi::c_char,
        str: *const ::core::ffi::c_char,
        args: *mut xdebug_arg,
        limit: ::core::ffi::c_int,
    );
    fn xdebug_log_ex(
        channel: ::core::ffi::c_int,
        log_level: ::core::ffi::c_int,
        error_code: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn xdebug_get_php_symbol(retval: *mut zval, name: *mut xdebug_str);
    fn xdebug_var_export_options_from_ini() -> *mut xdebug_var_export_options;
    fn xdebug_error_type(type_0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn xdebug_show_fname(
        t: xdebug_func,
        flags: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xdebug_var_xml_attach_static_vars(
        node: *mut xdebug_xml_node,
        options: *mut xdebug_var_export_options,
        ce: *mut zend_class_entry,
    );
    fn xdebug_var_xml_attach_uninitialized_var(
        options: *mut xdebug_var_export_options,
        node: *mut xdebug_xml_node,
        name: *mut xdebug_str,
    );
    fn xdebug_get_zval_value_xml_node_ex(
        name: *mut xdebug_str,
        val: *mut zval,
        var_type: ::core::ffi::c_int,
        options: *mut xdebug_var_export_options,
    ) -> *mut xdebug_xml_node;
    fn xdebug_var_export_xml_node(
        struc: *mut *mut zval,
        name: *mut xdebug_str,
        node: *mut xdebug_xml_node,
        options: *mut xdebug_var_export_options,
        level: ::core::ffi::c_int,
    );
    fn xdebug_strndup(
        s: *const ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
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
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type off64_t = __off64_t;
pub type ssize_t = isize;
pub type size_t = usize;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_hash_key {
    pub h: zend_ulong,
    pub key: *mut zend_string,
}
pub type zend_hash_key = _zend_hash_key;
pub type apply_func_args_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        ::core::ffi::c_int,
        ::core::ffi::VaList,
        *mut zend_hash_key,
    ) -> ::core::ffi::c_int,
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
pub type zend_stat_t = stat;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type user_opcode_handler_t = Option<
    unsafe extern "C" fn(*mut zend_execute_data) -> ::core::ffi::c_int,
>;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_constant = _zend_constant;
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
pub type zend_bool = bool;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_key {
    pub value: C2RustUnnamed_15,
    pub type_0: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub str_0: C2RustUnnamed_16,
    pub num: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub val: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_uint,
}
pub type xdebug_hash_key = _xdebug_hash_key;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_hash_element {
    pub ptr: *mut ::core::ffi::c_void,
    pub key: xdebug_hash_key,
}
pub type xdebug_hash_element = _xdebug_hash_element;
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
    pub profiler: C2RustUnnamed_17,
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
pub struct C2RustUnnamed_17 {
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
    pub branches: C2RustUnnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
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
pub struct _xdebug_function_lines_map_item {
    pub line_start: size_t,
    pub line_end: size_t,
    pub line_span: size_t,
    pub lines_breakable: *mut xdebug_set,
}
pub type xdebug_function_lines_map_item = _xdebug_function_lines_map_item;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_lines_list {
    pub count: size_t,
    pub size: size_t,
    pub functions: *mut *mut xdebug_function_lines_map_item,
}
pub type xdebug_lines_list = _xdebug_lines_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_brk_admin {
    pub id: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub key: *mut ::core::ffi::c_char,
}
pub type xdebug_brk_admin = _xdebug_brk_admin;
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
pub struct _xdebug_eval_info {
    pub id: ::core::ffi::c_int,
    pub refcount: ::core::ffi::c_int,
    pub contents: *mut zend_string,
}
pub type xdebug_eval_info = _xdebug_eval_info;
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
    pub last_exception_trace: C2RustUnnamed_19,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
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
    pub fp: C2RustUnnamed_20,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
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
    pub child: C2RustUnnamed_22,
    pub ptr: C2RustUnnamed_21,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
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
pub union C2RustUnnamed_22 {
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
    pub globals: C2RustUnnamed_24,
    pub settings: C2RustUnnamed_23,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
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
pub struct C2RustUnnamed_24 {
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
pub struct xdebug_dbgp_arg {
    pub value: [*mut xdebug_str; 27],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_attribute {
    pub name: *mut ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_int,
    pub value: *mut xdebug_str,
    pub next: *mut _xdebug_xml_attribute,
    pub free_name: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_text_node {
    pub text: *mut ::core::ffi::c_char,
    pub free_value: ::core::ffi::c_int,
    pub encode: ::core::ffi::c_int,
    pub text_len: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_xml_node {
    pub tag: *mut ::core::ffi::c_char,
    pub text: *mut _xdebug_xml_text_node,
    pub attribute: *mut _xdebug_xml_attribute,
    pub child: *mut _xdebug_xml_node,
    pub next: *mut _xdebug_xml_node,
    pub free_tag: ::core::ffi::c_int,
}
pub type xdebug_xml_node = _xdebug_xml_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_dbgp_cmd {
    pub name: *const ::core::ffi::c_char,
    pub handler: Option<
        unsafe extern "C" fn(
            *mut *mut xdebug_xml_node,
            *mut xdebug_con,
            *mut xdebug_dbgp_arg,
        ) -> (),
    >,
    pub cont: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_dbgp_resolve_context {
    pub context: *mut xdebug_con,
    pub filename: *mut zend_string,
    pub lines_list: *mut xdebug_lines_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_error_entry {
    pub code: ::core::ffi::c_int,
    pub message: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_export_options {
    pub max_children: ::core::ffi::c_int,
    pub max_data: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub show_hidden: ::core::ffi::c_int,
    pub extended_properties: ::core::ffi::c_int,
    pub encode_as_extended_property: ::core::ffi::c_int,
    pub show_location: ::core::ffi::c_int,
    pub runtime: *mut xdebug_var_runtime_page,
    pub no_decoration: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_var_runtime_page {
    pub page: ::core::ffi::c_int,
    pub current_element_nr: ::core::ffi::c_int,
    pub start_element_nr: ::core::ffi::c_int,
    pub end_element_nr: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_breakpoint_entry {
    pub value: ::core::ffi::c_int,
    pub name: *const ::core::ffi::c_char,
}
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
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_OBJECT_EX: ::core::ffi::c_int = IS_OBJECT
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
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if persistent as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if fallible as ::core::ffi::c_int != 0 {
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
        != 0 && ret.is_null()
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent as ::core::ffi::c_int != 0 {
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
#[inline(always)]
unsafe extern "C" fn zend_string_equal_content(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return (*s1).len == (*s2).len
        && zend_string_equal_val(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals(
    mut s1: *const zend_string,
    mut s2: *const zend_string,
) -> bool {
    return s1 == s2 || zend_string_equal_content(s1, s2) as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    if v.is_null() || index >= (*v).count {
        return NULL_0;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
}
pub const XDEBUG_PATH_MAP_TYPE_UNKNOWN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_PATH_MAP_RESULT_OK: ::core::ffi::c_int = 0;
pub const XDEBUG_PATH_MAP_RESULT_SKIP: ::core::ffi::c_int = 1;
pub const XFUNC_STATIC_MEMBER: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XDEBUG_JIT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_REQ: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XDEBUG_CMDLOOP_NONBAIL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_CMDLOOP_BAIL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_BREAKPOINT_TYPE_LINE: ::core::ffi::c_int = 1;
pub const XDEBUG_BREAKPOINT_TYPE_CONDITIONAL: ::core::ffi::c_int = 2;
pub const XDEBUG_BREAKPOINT_TYPE_CALL: ::core::ffi::c_int = 4;
pub const XDEBUG_BREAKPOINT_TYPE_RETURN: ::core::ffi::c_int = 8;
pub const XDEBUG_BREAKPOINT_TYPE_EXCEPTION: ::core::ffi::c_int = 16;
pub const XDEBUG_BREAKPOINT_TYPE_WATCH: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const XDEBUG_NORMAL: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const XDEBUG_CLOUD: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const XDEBUG_CLOUD_FROM_TRIGGER_VALUE: ::core::ffi::c_int = 0x3
    as ::core::ffi::c_int;
pub const XDEBUG_BRK_RESOLVED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_HIT_GREATER_EQUAL: ::core::ffi::c_int = 1;
pub const XDEBUG_HIT_EQUAL: ::core::ffi::c_int = 2;
pub const XDEBUG_HIT_MOD: ::core::ffi::c_int = 3;
pub const XDEBUG_RESOLVED_SPAN_MAX: ::core::ffi::c_int = 2147483647
    as ::core::ffi::c_int;
pub const XDEBUG_NAME: [::core::ffi::c_char; 7] = unsafe {
    ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Xdebug\0")
};
pub const XDEBUG_AUTHOR: [::core::ffi::c_char; 15] = unsafe {
    ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"Derick Rethans\0")
};
pub const XDEBUG_COPYRIGHT: [::core::ffi::c_char; 42] = unsafe {
    ::core::mem::transmute::<
        [u8; 42],
        [::core::ffi::c_char; 42],
    >(*b"Copyright (c) 2002-2026 by Derick Rethans\0")
};
pub const XDEBUG_URL: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"https://xdebug.org\0")
};
pub const DBGP_VERSION: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"1.0\0")
};
pub const XDEBUG_DBGP_POST_MORTEM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut xdebug_handler_dbgp: xdebug_remote_handler = unsafe {
    _xdebug_remote_handler {
        remote_init: Some(
            xdebug_dbgp_init
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        remote_deinit: Some(
            xdebug_dbgp_deinit
                as unsafe extern "C" fn(*mut xdebug_con) -> ::core::ffi::c_int,
        ),
        remote_error: Some(
            xdebug_dbgp_error
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_char,
                    *mut ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                    *mut xdebug_vector,
                ) -> ::core::ffi::c_int,
        ),
        break_on_line: Some(
            xdebug_dbgp_break_on_line
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    *mut xdebug_brk_info,
                    *mut zend_string,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
        remote_breakpoint: Some(
            xdebug_dbgp_breakpoint
                as unsafe extern "C" fn(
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
        ),
        resolve_breakpoints: Some(
            xdebug_dbgp_resolve_breakpoints
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    *mut zend_string,
                ) -> ::core::ffi::c_int,
        ),
        remote_stream_output: Some(
            xdebug_dbgp_stream_output
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_uint,
                ) -> ::core::ffi::c_int,
        ),
        remote_notification: Some(
            xdebug_dbgp_notification
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    *mut xdebug_str,
                    ::core::ffi::c_long,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_char,
                    *mut ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
        ),
        user_notification: Some(
            xdebug_dbgp_user_notify
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    *mut zend_string,
                    ::core::ffi::c_long,
                    *mut zval,
                ) -> ::core::ffi::c_int,
        ),
        register_eval_id: Some(
            xdebug_dbgp_register_eval_id
                as unsafe extern "C" fn(
                    *mut xdebug_con,
                    *mut function_stack_entry,
                ) -> ::core::ffi::c_int,
        ),
    }
};
pub const DBGP_STATUS_STARTING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DBGP_STATUS_STOPPING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DBGP_STATUS_STOPPED: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const DBGP_STATUS_RUNNING: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const DBGP_STATUS_BREAK: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DBGP_STATUS_DETACHED: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[no_mangle]
pub static mut xdebug_dbgp_status_strings: [*const ::core::ffi::c_char; 7] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"starting\0" as *const u8 as *const ::core::ffi::c_char,
    b"stopping\0" as *const u8 as *const ::core::ffi::c_char,
    b"stopped\0" as *const u8 as *const ::core::ffi::c_char,
    b"running\0" as *const u8 as *const ::core::ffi::c_char,
    b"break\0" as *const u8 as *const ::core::ffi::c_char,
    b"detached\0" as *const u8 as *const ::core::ffi::c_char,
];
pub const DBGP_REASON_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DBGP_REASON_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DBGP_REASON_ABORTED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DBGP_REASON_EXCEPTION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub static mut xdebug_dbgp_reason_strings: [*const ::core::ffi::c_char; 4] = [
    b"ok\0" as *const u8 as *const ::core::ffi::c_char,
    b"error\0" as *const u8 as *const ::core::ffi::c_char,
    b"aborted\0" as *const u8 as *const ::core::ffi::c_char,
    b"exception\0" as *const u8 as *const ::core::ffi::c_char,
];
pub const XDEBUG_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_ERROR_INVALID_ARGS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut xdebug_error_codes: [xdebug_error_entry; 24] = [
    xdebug_error_entry {
        code: 0 as ::core::ffi::c_int,
        message: b"no error\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 1 as ::core::ffi::c_int,
        message: b"parse error in command\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 2 as ::core::ffi::c_int,
        message: b"duplicate arguments in command\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 3 as ::core::ffi::c_int,
        message: b"invalid or missing options\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 4 as ::core::ffi::c_int,
        message: b"unimplemented command\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 5 as ::core::ffi::c_int,
        message: b"command is not available\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 100 as ::core::ffi::c_int,
        message: b"can not open file\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 101 as ::core::ffi::c_int,
        message: b"stream redirect failed\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 200 as ::core::ffi::c_int,
        message: b"breakpoint could not be set\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 201 as ::core::ffi::c_int,
        message: b"breakpoint type is not supported\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 202 as ::core::ffi::c_int,
        message: b"invalid breakpoint line\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 203 as ::core::ffi::c_int,
        message: b"no code on breakpoint line\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 204 as ::core::ffi::c_int,
        message: b"invalid breakpoint state\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 205 as ::core::ffi::c_int,
        message: b"no such breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 206 as ::core::ffi::c_int,
        message: b"error evaluating code\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 207 as ::core::ffi::c_int,
        message: b"invalid expression\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 300 as ::core::ffi::c_int,
        message: b"can not get property\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 301 as ::core::ffi::c_int,
        message: b"stack depth invalid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 302 as ::core::ffi::c_int,
        message: b"context invalid\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 800 as ::core::ffi::c_int,
        message: b"profiler not started\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 900 as ::core::ffi::c_int,
        message: b"encoding not supported\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 998 as ::core::ffi::c_int,
        message: b"an internal exception in the debugger\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: 999 as ::core::ffi::c_int,
        message: b"unknown error\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_error_entry {
        code: -(1 as ::core::ffi::c_int),
        message: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];
unsafe extern "C" fn error_message_from_code(
    mut code: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    let mut error_entry: *mut xdebug_error_entry = (&raw mut xdebug_error_codes
        as *mut xdebug_error_entry)
        .offset(0 as ::core::ffi::c_int as isize) as *mut xdebug_error_entry;
    while !(*error_entry).message.is_null() {
        if code == (*error_entry).code {
            return (*error_entry).message;
        }
        error_entry = error_entry.offset(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const XDEBUG_TYPES_COUNT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub static mut xdebug_dbgp_typemap: [[*const ::core::ffi::c_char; 3]; 8] = [
    [
        b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        b"xsd:boolean\0" as *const u8 as *const ::core::ffi::c_char,
    ],
    [
        b"int\0" as *const u8 as *const ::core::ffi::c_char,
        b"int\0" as *const u8 as *const ::core::ffi::c_char,
        b"xsd:decimal\0" as *const u8 as *const ::core::ffi::c_char,
    ],
    [
        b"float\0" as *const u8 as *const ::core::ffi::c_char,
        b"float\0" as *const u8 as *const ::core::ffi::c_char,
        b"xsd:double\0" as *const u8 as *const ::core::ffi::c_char,
    ],
    [
        b"string\0" as *const u8 as *const ::core::ffi::c_char,
        b"string\0" as *const u8 as *const ::core::ffi::c_char,
        b"xsd:string\0" as *const u8 as *const ::core::ffi::c_char,
    ],
    [
        b"null\0" as *const u8 as *const ::core::ffi::c_char,
        b"null\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ],
    [
        b"hash\0" as *const u8 as *const ::core::ffi::c_char,
        b"array\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ],
    [
        b"object\0" as *const u8 as *const ::core::ffi::c_char,
        b"object\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ],
    [
        b"resource\0" as *const u8 as *const ::core::ffi::c_char,
        b"resource\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    ],
];
pub const XDEBUG_BREAKPOINT_TYPES_COUNT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[no_mangle]
pub static mut xdebug_breakpoint_types: [xdebug_breakpoint_entry; 6] = [
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_LINE,
        name: b"line\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_CONDITIONAL,
        name: b"conditional\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_CALL,
        name: b"call\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_RETURN,
        name: b"return\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_EXCEPTION,
        name: b"exception\0" as *const u8 as *const ::core::ffi::c_char,
    },
    xdebug_breakpoint_entry {
        value: XDEBUG_BREAKPOINT_TYPE_WATCH,
        name: b"watch\0" as *const u8 as *const ::core::ffi::c_char,
    },
];
pub const XDEBUG_DBGP_SCAN_RANGE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
static mut dbgp_commands: [xdebug_dbgp_cmd; 29] = unsafe {
    [
        xdebug_dbgp_cmd {
            name: b"breakpoint_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_breakpoint_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"breakpoint_list\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_breakpoint_list
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"breakpoint_remove\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_breakpoint_remove
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"breakpoint_set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_breakpoint_set
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"breakpoint_update\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_breakpoint_update
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"context_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_context_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"context_names\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_context_names
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"eval\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_eval
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"feature_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_feature_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"feature_set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_feature_set
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"typemap_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_typemap_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"property_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_property_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"property_set\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_property_set
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"property_value\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_property_value
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"source\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_source
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"stack_depth\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_stack_depth
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"stack_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_stack_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"status\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_status
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"stderr\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_stderr
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"stdout\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_stdout
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"run\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_run
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 1 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"step_into\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_step_into
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 1 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"step_out\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_step_out
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 1 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"step_over\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_step_over
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 1 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"stop\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_stop
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 2 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"detach\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_detach
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 2 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"xcmd_profiler_name_get\0" as *const u8 as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_xcmd_profiler_name_get
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: b"xcmd_get_executable_lines\0" as *const u8
                as *const ::core::ffi::c_char,
            handler: Some(
                xdebug_dbgp_handle_xcmd_get_executable_lines
                    as unsafe extern "C" fn(
                        *mut *mut xdebug_xml_node,
                        *mut xdebug_con,
                        *mut xdebug_dbgp_arg,
                    ) -> (),
            ),
            cont: 0 as ::core::ffi::c_int,
            flags: (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        },
        xdebug_dbgp_cmd {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            handler: None,
            cont: 0 as ::core::ffi::c_int,
            flags: 0,
        },
    ]
};
unsafe extern "C" fn add_path_map_action_facet(
    mut container: *mut xdebug_xml_node,
    mut action: ::core::ffi::c_int,
) {
    match action {
        XDEBUG_PATH_MAP_RESULT_SKIP => {
            let mut orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(
                container,
                b"xdebug:facet\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !orig_value.is_null() {
                xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add(
                    orig_value,
                    b"skipped\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            } else {
                let mut ta: *const ::core::ffi::c_char = b"xdebug:facet\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv: *const ::core::ffi::c_char = b"skipped\0" as *const u8
                    as *const ::core::ffi::c_char;
                xdebug_xml_add_attribute_exl(
                    container,
                    ta,
                    strlen(ta),
                    tv,
                    strlen(tv),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        XDEBUG_PATH_MAP_RESULT_OK => {
            let mut orig_value_0: *mut xdebug_str = xdebug_xml_get_attribute_value(
                container,
                b"xdebug:facet\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !orig_value_0.is_null() {
                xdebug_str_addc(orig_value_0, ' ' as i32 as ::core::ffi::c_char);
                xdebug_str_add(
                    orig_value_0,
                    b"mapped\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
            } else {
                let mut ta_0: *const ::core::ffi::c_char = b"xdebug:facet\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_0: *const ::core::ffi::c_char = b"mapped\0" as *const u8
                    as *const ::core::ffi::c_char;
                xdebug_xml_add_attribute_exl(
                    container,
                    ta_0,
                    strlen(ta_0),
                    tv_0,
                    strlen(tv_0),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn map_local_to_remote_replace(mut brk_info: *mut xdebug_brk_info) {
    let mut remote_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut remote_line: size_t = 0;
    if !xdebug_lib_path_mapping_enabled() {
        return;
    }
    xdebug_log_ex(
        XLOG_CHAN_PATHMAP,
        XLOG_INFO,
        b"ENABLED\0" as *const u8 as *const ::core::ffi::c_char,
        b"Mapping (to replace) local location %s:%d\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
        (*brk_info).original_lineno,
    );
    if xdebug_path_maps_local_to_remote(
        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
        (*brk_info).original_lineno as size_t,
        &raw mut remote_path,
        &raw mut remote_line,
    ) != XDEBUG_PATH_MAP_TYPE_UNKNOWN
    {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"MAPPED\0" as *const u8 as *const ::core::ffi::c_char,
            b"Mapped location %s:%d to %s:%zd\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            (*brk_info).original_lineno,
            (*remote_path).d,
            remote_line,
        );
        zend_string_release((*brk_info).filename as *mut zend_string);
        (*brk_info).filename = zend_string_init(
            (*remote_path).d,
            (*remote_path).l,
            false_0 != 0,
        ) as *mut zend_string;
        (*brk_info).original_lineno = remote_line as ::core::ffi::c_int;
        (*brk_info).resolved_lineno = remote_line as ::core::ffi::c_int;
        return;
    }
    xdebug_log_ex(
        XLOG_CHAN_PATHMAP,
        XLOG_INFO,
        b"MAP-FAIL\0" as *const u8 as *const ::core::ffi::c_char,
        b"Couldn't map location %s:%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
        (*brk_info).original_lineno,
    );
}
unsafe extern "C" fn map_remote_brkinfo_to_local(
    mut brk_info: *mut xdebug_brk_info,
    mut local_path: *mut *mut xdebug_str,
    mut local_line: *mut size_t,
    mut must_free: *mut bool,
) {
    if xdebug_lib_path_mapping_enabled() {
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"ENABLED\0" as *const u8 as *const ::core::ffi::c_char,
            b"Mapping brkinfo local location %s:%d\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            (*brk_info).resolved_lineno,
        );
        if xdebug_path_maps_remote_to_local(
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            (*brk_info).resolved_lineno as size_t,
            local_path,
            local_line,
        ) != XDEBUG_PATH_MAP_TYPE_UNKNOWN
        {
            xdebug_log_ex(
                XLOG_CHAN_PATHMAP,
                XLOG_INFO,
                b"MAPPED\0" as *const u8 as *const ::core::ffi::c_char,
                b"Mapped location %s:%d to %s:%zd\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                (*brk_info).resolved_lineno,
                (**local_path).d,
                *local_line,
            );
            *must_free = false_0 != 0;
            return;
        }
        xdebug_log_ex(
            XLOG_CHAN_PATHMAP,
            XLOG_INFO,
            b"MAP-FAIL\0" as *const u8 as *const ::core::ffi::c_char,
            b"Couldn't map location %s:%d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            (*brk_info).resolved_lineno,
        );
    }
    *local_path = xdebug_str_create(
        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
        (*(*brk_info).filename).len,
    );
    *local_line = (*brk_info).resolved_lineno as size_t;
    *must_free = true_0 != 0;
}
unsafe extern "C" fn lookup_cmd(
    mut cmd: *mut ::core::ffi::c_char,
) -> *mut xdebug_dbgp_cmd {
    let mut ptr: *mut xdebug_dbgp_cmd = &raw mut dbgp_commands as *mut xdebug_dbgp_cmd;
    while !(*ptr).name.is_null() {
        if strcmp((*ptr).name, cmd) == 0 as ::core::ffi::c_int {
            return ptr;
        }
        ptr = ptr.offset(1);
    }
    return ::core::ptr::null_mut::<xdebug_dbgp_cmd>();
}
unsafe extern "C" fn make_message(
    mut context: *mut xdebug_con,
    mut message: *mut xdebug_xml_node,
) -> *mut xdebug_str {
    let mut xml_message: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0 as size_t,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0 as size_t,
        is_static: true_0 != 0,
    };
    let mut ret: *mut xdebug_str = xdebug_str_new();
    xdebug_xml_return_node(message, &raw mut xml_message);
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        5 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"-> %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        xml_message.d,
    );
    xdebug_str_add_fmt(
        ret,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        xml_message
            .l
            .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    xdebug_str_addc(ret, '\0' as i32 as ::core::ffi::c_char);
    xdebug_str_addl(
        ret,
        b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_str_add(ret, xml_message.d, 0 as ::core::ffi::c_int);
    xdebug_str_addc(ret, '\0' as i32 as ::core::ffi::c_char);
    xdebug_str_destroy(&raw mut xml_message);
    return ret;
}
unsafe extern "C" fn send_message_ex(
    mut context: *mut xdebug_con,
    mut message: *mut xdebug_xml_node,
    mut stage: ::core::ffi::c_int,
) {
    let mut tmp: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut bytes_written: size_t = 0;
    if xdebug_globals.globals.debugger.status != DBGP_STATUS_STARTING
        && !xdebug_globals.globals.debugger.remote_connection_enabled
    {
        return;
    }
    tmp = make_message(context, message);
    bytes_written = write(
        (*context).socket,
        (*tmp).d as *const ::core::ffi::c_void,
        (*tmp).l,
    ) as size_t;
    if bytes_written == -(1 as ::core::ffi::c_int) as size_t {
        let mut current_errno: ::core::ffi::c_int = *__errno_location();
        let mut sock_error: *mut ::core::ffi::c_char = php_socket_strerror(
            current_errno as ::core::ffi::c_long,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
        );
        if current_errno == EPIPE {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"REMCLOSE\0" as *const u8 as *const ::core::ffi::c_char,
                b"The debugging client closed the connection on socket %d: %s (error: %d).\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*context).socket,
                sock_error,
                current_errno,
            );
            xdebug_abort_debugger();
        } else {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"SENDERR\0" as *const u8 as *const ::core::ffi::c_char,
                b"There was a problem sending %zd bytes on socket %d: %s (error: %d).\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*tmp).l,
                (*context).socket,
                sock_error,
                current_errno,
            );
        }
        _efree(sock_error as *mut ::core::ffi::c_void);
        xdebug_str_free(tmp);
        return;
    }
    if bytes_written != (*tmp).l {
        let mut sock_error_0: *mut ::core::ffi::c_char = php_socket_strerror(
            *__errno_location() as ::core::ffi::c_long,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
        );
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"SENDERR\0" as *const u8 as *const ::core::ffi::c_char,
            b"There was a problem sending %zd bytes on socket %d: only %zd bytes were written: %s.\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*tmp).l,
            (*context).socket,
            bytes_written,
            sock_error_0,
        );
        _efree(sock_error_0 as *mut ::core::ffi::c_void);
    }
    xdebug_str_free(tmp);
}
unsafe extern "C" fn send_message(
    mut context: *mut xdebug_con,
    mut message: *mut xdebug_xml_node,
) {
    send_message_ex(context, message, 0 as ::core::ffi::c_int);
}
unsafe extern "C" fn get_symbol(
    mut name: *mut xdebug_str,
    mut options: *mut xdebug_var_export_options,
) -> *mut xdebug_xml_node {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut tmp_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    xdebug_get_php_symbol(&raw mut retval, name);
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        return ::core::ptr::null_mut::<xdebug_xml_node>();
    }
    if strcmp((*name).d, b"this\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        && zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_NULL
    {
        return ::core::ptr::null_mut::<xdebug_xml_node>();
    }
    tmp_node = xdebug_get_zval_value_xml_node_ex(
        name,
        &raw mut retval,
        XDEBUG_VAR_TYPE_NORMAL,
        options,
    );
    zval_ptr_dtor_nogc(&raw mut retval);
    return tmp_node;
}
unsafe extern "C" fn get_symbol_contents(
    mut name: *mut xdebug_str,
    mut node: *mut xdebug_xml_node,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut retval_ptr: *mut zval = ::core::ptr::null_mut::<zval>();
    xdebug_get_php_symbol(&raw mut retval, name);
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        return 0 as ::core::ffi::c_int;
    }
    retval_ptr = &raw mut retval;
    xdebug_var_export_xml_node(
        &raw mut retval_ptr,
        name,
        node,
        options,
        1 as ::core::ffi::c_int,
    );
    zval_ptr_dtor_nogc(&raw mut retval);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn return_file_source(
    mut filename: *mut zend_string,
    mut begin: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> *mut xdebug_str {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut i: ::core::ffi::c_int = begin;
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut source: *mut xdebug_str = xdebug_str_new();
    let mut tmp_filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ssb: php_stream_statbuf = _php_stream_statbuf {
        sb: stat {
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
        },
    };
    if i < 0 as ::core::ffi::c_int {
        begin = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
    }
    xdebug_str_addl(
        source,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    tmp_filename = xdebug_path_from_url(filename);
    stream = _php_stream_open_wrapper_ex(
        tmp_filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x1 as ::core::ffi::c_int | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    free(tmp_filename as *mut ::core::ffi::c_void);
    if stream.is_null() {
        return ::core::ptr::null_mut::<xdebug_str>();
    }
    if _php_stream_stat(stream, &raw mut ssb) != 0 as ::core::ffi::c_int {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        return ::core::ptr::null_mut::<xdebug_str>();
    }
    if ssb.sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        return ::core::ptr::null_mut::<xdebug_str>();
    }
    while i > 0 as ::core::ffi::c_int && !_php_stream_eof(stream) {
        if !line.is_null() {
            _efree(line as *mut ::core::ffi::c_void);
            line = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        line = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            1024 as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        i -= 1;
    }
    loop {
        if !line.is_null() {
            xdebug_str_add(source, line, 0 as ::core::ffi::c_int);
            _efree(line as *mut ::core::ffi::c_void);
            line = ::core::ptr::null_mut::<::core::ffi::c_char>();
            if _php_stream_eof(stream) {
                break;
            }
        }
        line = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            1024 as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
        i += 1;
        if !(i < end + 1 as ::core::ffi::c_int - begin) {
            break;
        }
    }
    if !line.is_null() {
        _efree(line as *mut ::core::ffi::c_void);
        line = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    return source;
}
unsafe extern "C" fn return_eval_source(
    mut id: *mut ::core::ffi::c_char,
    mut begin: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> *mut xdebug_str {
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut joined: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut ei: *mut xdebug_eval_info = ::core::ptr::null_mut::<xdebug_eval_info>();
    let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
    if begin < 0 as ::core::ffi::c_int {
        begin = 0 as ::core::ffi::c_int;
    }
    key = create_eval_key_id(atoi(id));
    if xdebug_hash_extended_find(
        xdebug_globals.globals.debugger.context.eval_id_lookup,
        key,
        strlen(key) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut ei as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) == 0
    {
        return ::core::ptr::null_mut::<xdebug_str>();
    }
    parts = xdebug_arg_ctor();
    xdebug_explode(
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*ei).contents).val as *mut ::core::ffi::c_char,
        parts,
        end + 2 as ::core::ffi::c_int,
    );
    joined = xdebug_join(
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        parts,
        begin,
        end,
    );
    xdebug_arg_dtor(parts);
    return joined;
}
unsafe extern "C" fn is_dbgp_url(
    mut filename: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return (strncmp(
        filename,
        b"dbgp://\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn return_source(
    mut filename: *mut zend_string,
    mut begin: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> *mut xdebug_str {
    if is_dbgp_url(&raw mut (*filename).val as *mut ::core::ffi::c_char) != 0 {
        return return_eval_source(
            (&raw mut (*filename).val as *mut ::core::ffi::c_char)
                .offset(7 as ::core::ffi::c_int as isize),
            begin,
            end,
        )
    } else {
        return return_file_source(filename, begin, end)
    };
}
unsafe extern "C" fn return_stackframe(
    mut nr: ::core::ffi::c_int,
) -> *mut xdebug_xml_node {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut fse_prev: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut tmp_fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut tmp: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    fse = xdebug_get_stack_frame(nr);
    fse_prev = xdebug_get_stack_frame(nr - 1 as ::core::ffi::c_int);
    tmp_fname = xdebug_show_fname((*fse).function, 0 as ::core::ffi::c_int);
    tmp = xdebug_xml_node_init_ex(
        b"stack\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"where\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = strdup(tmp_fname);
    xdebug_xml_add_attribute_exl(
        tmp,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"level\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        nr,
    );
    xdebug_xml_add_attribute_exl(
        tmp,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    if !fse_prev.is_null() {
        if xdebug_debugger_check_evaled_code_zstr(
            (*fse_prev).filename,
            &raw mut tmp_filename,
        ) {
            let mut ta_1: *const ::core::ffi::c_char = b"type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = strdup(
                b"eval\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = &raw mut (*tmp_filename).val
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*fse_prev).lineno,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_filename as *mut zend_string);
        } else {
            let mut local_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            let mut local_line: size_t = 0;
            let mut must_free_path: bool = false_0 != 0;
            add_path_map_action_facet(
                tmp,
                xdebug_debugger_map_remote_to_local(
                    (*fse_prev).filename,
                    (*fse_prev).lineno,
                    &raw mut local_path,
                    &raw mut local_line,
                    &raw mut must_free_path,
                ),
            );
            let mut ta_4: *const ::core::ffi::c_char = b"type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = strdup(
                b"file\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            if !local_path.is_null() {
                let mut ta_5: *const ::core::ffi::c_char = b"filename\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_5: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
                    local_path,
                );
                xdebug_xml_add_attribute_exl(
                    tmp,
                    ta_5,
                    strlen(ta_5),
                    tv_5,
                    strlen(tv_5),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                let mut ta_6: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_6: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    local_line,
                );
                xdebug_xml_add_attribute_exl(
                    tmp,
                    ta_6,
                    strlen(ta_6),
                    tv_6,
                    strlen(tv_6),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
            }
            if must_free_path {
                xdebug_str_free(local_path);
            }
        }
    } else {
        let mut executed_filename: *mut zend_string = zend_get_executed_filename_ex();
        let mut executed_lineno: ::core::ffi::c_int = zend_get_executed_lineno()
            as ::core::ffi::c_int;
        let mut tmp_filename_0: *mut zend_string = ::core::ptr::null_mut::<
            zend_string,
        >();
        if xdebug_debugger_check_evaled_code_zstr(
            executed_filename,
            &raw mut tmp_filename_0,
        ) {
            let mut ta_7: *const ::core::ffi::c_char = b"type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_7: *const ::core::ffi::c_char = strdup(
                b"eval\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_7,
                strlen(ta_7),
                tv_7,
                strlen(tv_7),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_8: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_8: *const ::core::ffi::c_char = &raw mut (*tmp_filename_0).val
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_8,
                strlen(ta_8),
                tv_8,
                strlen(tv_8),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_9: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_9: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                executed_lineno,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_9,
                strlen(ta_9),
                tv_9,
                strlen(tv_9),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_filename_0 as *mut zend_string);
        } else if !executed_filename.is_null() {
            let mut local_path_0: *mut xdebug_str = ::core::ptr::null_mut::<
                xdebug_str,
            >();
            let mut local_line_0: size_t = 0;
            let mut must_free_path_0: bool = false_0 != 0;
            add_path_map_action_facet(
                tmp,
                xdebug_debugger_map_remote_to_local(
                    executed_filename,
                    executed_lineno,
                    &raw mut local_path_0,
                    &raw mut local_line_0,
                    &raw mut must_free_path_0,
                ),
            );
            let mut ta_10: *const ::core::ffi::c_char = b"type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_10: *const ::core::ffi::c_char = strdup(
                b"file\0" as *const u8 as *const ::core::ffi::c_char,
            );
            xdebug_xml_add_attribute_exl(
                tmp,
                ta_10,
                strlen(ta_10),
                tv_10,
                strlen(tv_10),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            if !local_path_0.is_null() {
                let mut ta_11: *const ::core::ffi::c_char = b"filename\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_11: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
                    local_path_0,
                );
                xdebug_xml_add_attribute_exl(
                    tmp,
                    ta_11,
                    strlen(ta_11),
                    tv_11,
                    strlen(tv_11),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                let mut ta_12: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_12: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    local_line_0,
                );
                xdebug_xml_add_attribute_exl(
                    tmp,
                    ta_12,
                    strlen(ta_12),
                    tv_12,
                    strlen(tv_12),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
            }
            if must_free_path_0 {
                xdebug_str_free(local_path_0);
            }
        }
    }
    free(tmp_fname as *mut ::core::ffi::c_void);
    return tmp;
}
unsafe extern "C" fn xdebug_hash_admin_dtor(mut admin: *mut xdebug_brk_admin) {
    free((*admin).key as *mut ::core::ffi::c_void);
    free(admin as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn breakpoint_admin_add(
    mut context: *mut xdebug_con,
    mut type_0: ::core::ffi::c_int,
    mut key: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut admin: *mut xdebug_brk_admin = malloc(
        ::core::mem::size_of::<xdebug_brk_admin>() as size_t,
    ) as *mut xdebug_brk_admin;
    let mut hkey: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    xdebug_globals.globals.debugger.breakpoint_count = xdebug_globals
        .globals
        .debugger
        .breakpoint_count
        .wrapping_add(1);
    (*admin).id = (xdebug_get_pid() & 0x1ffff as zend_ulong)
        .wrapping_mul(10000 as zend_ulong)
        .wrapping_add(xdebug_globals.globals.debugger.breakpoint_count as zend_ulong)
        as ::core::ffi::c_int;
    (*admin).type_0 = type_0;
    (*admin).key = strdup(key);
    hkey = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*admin).id,
    );
    xdebug_hash_add_or_update(
        (*context).breakpoint_list,
        hkey,
        strlen(hkey) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        admin as *mut ::core::ffi::c_void,
    );
    free(hkey as *mut ::core::ffi::c_void);
    return (*admin).id;
}
unsafe extern "C" fn breakpoint_admin_fetch(
    mut context: *mut xdebug_con,
    mut hkey: *mut ::core::ffi::c_char,
    mut type_0: *mut ::core::ffi::c_int,
    mut key: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut admin: *mut xdebug_brk_admin = ::core::ptr::null_mut::<xdebug_brk_admin>();
    if xdebug_hash_extended_find(
        (*context).breakpoint_list,
        hkey,
        strlen(hkey) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        &raw mut admin as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
    ) == 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    *type_0 = (*admin).type_0;
    *key = (*admin).key;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn breakpoint_admin_remove(
    mut context: *mut xdebug_con,
    mut hkey: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if xdebug_hash_extended_delete(
        (*context).breakpoint_list,
        hkey,
        strlen(hkey) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
    ) == 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn breakpoint_brk_info_add_resolved(
    mut xml: *mut xdebug_xml_node,
    mut brk_info: *mut xdebug_brk_info,
) {
    if xdebug_globals.globals.debugger.context.resolved_breakpoints == 0 {
        return;
    }
    if (*brk_info).resolved == XDEBUG_BRK_RESOLVED {
        let mut ta: *const ::core::ffi::c_char = b"resolved\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"resolved\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            xml,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        let mut ta_0: *const ::core::ffi::c_char = b"resolved\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = b"unresolved\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            xml,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    };
}
unsafe extern "C" fn breakpoint_brk_info_add(
    mut xml: *mut xdebug_xml_node,
    mut brk_info: *mut xdebug_brk_info,
) {
    let mut ta: *const ::core::ffi::c_char = b"type\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = strdup(
        xdebug_breakpoint_types[log2((*brk_info).brk_type as ::core::ffi::c_double)
                as ::core::ffi::c_int as usize]
            .name,
    );
    xdebug_xml_add_attribute_exl(
        xml,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    breakpoint_brk_info_add_resolved(xml, brk_info);
    if !(*brk_info).filename.is_null() && (*brk_info).resolved_lineno != 0 {
        if is_dbgp_url(&raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char)
            != 0
        {
            let mut ta_0: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = &raw mut (*(*brk_info).filename)
                .val as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                xml,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_1: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*brk_info).resolved_lineno,
            );
            xdebug_xml_add_attribute_exl(
                xml,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
        } else {
            let mut local_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
            let mut local_line: size_t = 0;
            let mut must_free_path: bool = false_0 != 0;
            map_remote_brkinfo_to_local(
                brk_info,
                &raw mut local_path,
                &raw mut local_line,
                &raw mut must_free_path,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
                local_path,
            );
            xdebug_xml_add_attribute_exl(
                xml,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                local_line,
            );
            xdebug_xml_add_attribute_exl(
                xml,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            if must_free_path {
                xdebug_str_free(local_path);
            }
        }
    }
    if !(*brk_info).functionname.is_null() {
        let mut ta_4: *const ::core::ffi::c_char = b"function\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = strdup((*brk_info).functionname);
        xdebug_xml_add_attribute_exl(
            xml,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !(*brk_info).classname.is_null() {
        let mut ta_5: *const ::core::ffi::c_char = b"class\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_5: *const ::core::ffi::c_char = strdup((*brk_info).classname);
        xdebug_xml_add_attribute_exl(
            xml,
            ta_5,
            strlen(ta_5),
            tv_5,
            strlen(tv_5),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !(*brk_info).exceptionname.is_null() {
        let mut ta_6: *const ::core::ffi::c_char = b"exception\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = strdup((*brk_info).exceptionname);
        xdebug_xml_add_attribute_exl(
            xml,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if (*brk_info).disabled != 0 {
        let mut ta_7: *const ::core::ffi::c_char = b"state\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = b"disabled\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            xml,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if (*brk_info).temporary != 0 {
        let mut ta_8: *const ::core::ffi::c_char = b"state\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = b"temporary\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            xml,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        let mut ta_9: *const ::core::ffi::c_char = b"state\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_9: *const ::core::ffi::c_char = b"enabled\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            xml,
            ta_9,
            strlen(ta_9),
            tv_9,
            strlen(tv_9),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let mut ta_10: *const ::core::ffi::c_char = b"hit_count\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*brk_info).hit_count,
    );
    xdebug_xml_add_attribute_exl(
        xml,
        ta_10,
        strlen(ta_10),
        tv_10,
        strlen(tv_10),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    match (*brk_info).hit_condition {
        XDEBUG_HIT_GREATER_EQUAL => {
            let mut ta_11: *const ::core::ffi::c_char = b"hit_condition\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_11: *const ::core::ffi::c_char = b">=\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                xml,
                ta_11,
                strlen(ta_11),
                tv_11,
                strlen(tv_11),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        XDEBUG_HIT_EQUAL => {
            let mut ta_12: *const ::core::ffi::c_char = b"hit_condition\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_12: *const ::core::ffi::c_char = b"==\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                xml,
                ta_12,
                strlen(ta_12),
                tv_12,
                strlen(tv_12),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        XDEBUG_HIT_MOD => {
            let mut ta_13: *const ::core::ffi::c_char = b"hit_condition\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_13: *const ::core::ffi::c_char = b"%\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                xml,
                ta_13,
                strlen(ta_13),
                tv_13,
                strlen(tv_13),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        _ => {}
    }
    if !(*brk_info).condition.is_null() {
        let mut condition: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"expression\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text_ex(
            condition,
            (*brk_info).condition,
            strlen((*brk_info).condition) as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_child(xml, condition);
    }
    let mut ta_14: *const ::core::ffi::c_char = b"hit_value\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_14: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*brk_info).hit_value,
    );
    xdebug_xml_add_attribute_exl(
        xml,
        ta_14,
        strlen(ta_14),
        tv_14,
        strlen(tv_14),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    let mut ta_15: *const ::core::ffi::c_char = b"id\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_15: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*brk_info).id,
    );
    xdebug_xml_add_attribute_exl(
        xml,
        ta_15,
        strlen(ta_15),
        tv_15,
        strlen(tv_15),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn breakpoint_brk_info_fetch(
    mut type_0: ::core::ffi::c_int,
    mut hkey: *mut ::core::ffi::c_char,
) -> *mut xdebug_brk_info {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    match type_0 {
        XDEBUG_BREAKPOINT_TYPE_LINE | XDEBUG_BREAKPOINT_TYPE_CONDITIONAL => {
            let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
            parts = xdebug_arg_ctor();
            xdebug_explode(
                b"$\0" as *const u8 as *const ::core::ffi::c_char,
                hkey,
                parts,
                -(1 as ::core::ffi::c_int),
            );
            le = (*xdebug_globals.globals.debugger.context.line_breakpoints).head;
            while !le.is_null() {
                brk_info = (*le).ptr as *mut xdebug_brk_info;
                if atoi(*(*parts).args.offset(1 as ::core::ffi::c_int as isize))
                    == (*brk_info).original_lineno
                    && memcmp(
                        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        *(*parts).args.offset(0 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        (*(*brk_info).filename).len,
                    ) == 0 as ::core::ffi::c_int
                {
                    xdebug_arg_dtor(parts);
                    return brk_info;
                }
                le = (*le).next as *mut xdebug_llist_element;
            }
            xdebug_arg_dtor(parts);
        }
        XDEBUG_BREAKPOINT_TYPE_CALL | XDEBUG_BREAKPOINT_TYPE_RETURN => {
            if xdebug_hash_extended_find(
                xdebug_globals.globals.debugger.context.function_breakpoints,
                hkey,
                strlen(hkey) as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut brk_info as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                return brk_info;
            }
        }
        XDEBUG_BREAKPOINT_TYPE_EXCEPTION => {
            if xdebug_hash_extended_find(
                xdebug_globals.globals.debugger.context.exception_breakpoints,
                hkey,
                strlen(hkey) as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut brk_info as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                return brk_info;
            }
        }
        _ => {}
    }
    return brk_info;
}
unsafe extern "C" fn breakpoint_remove(
    mut type_0: ::core::ffi::c_int,
    mut hkey: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut le: *mut xdebug_llist_element = ::core::ptr::null_mut::<
        xdebug_llist_element,
    >();
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    let mut retval: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    match type_0 {
        XDEBUG_BREAKPOINT_TYPE_LINE | XDEBUG_BREAKPOINT_TYPE_CONDITIONAL => {
            let mut parts: *mut xdebug_arg = ::core::ptr::null_mut::<xdebug_arg>();
            parts = xdebug_arg_ctor();
            xdebug_explode(
                b"$\0" as *const u8 as *const ::core::ffi::c_char,
                hkey,
                parts,
                -(1 as ::core::ffi::c_int),
            );
            le = (*xdebug_globals.globals.debugger.context.line_breakpoints).head;
            while !le.is_null() {
                brk_info = (*le).ptr as *mut xdebug_brk_info;
                if atoi(*(*parts).args.offset(1 as ::core::ffi::c_int as isize))
                    == (*brk_info).original_lineno
                    && memcmp(
                        &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        *(*parts).args.offset(0 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        (*(*brk_info).filename).len,
                    ) == 0 as ::core::ffi::c_int
                {
                    xdebug_llist_remove(
                        xdebug_globals.globals.debugger.context.line_breakpoints,
                        le,
                        NULL_1,
                    );
                    retval = SUCCESS as ::core::ffi::c_int;
                    break;
                } else {
                    le = (*le).next as *mut xdebug_llist_element;
                }
            }
            xdebug_arg_dtor(parts);
        }
        XDEBUG_BREAKPOINT_TYPE_CALL | XDEBUG_BREAKPOINT_TYPE_RETURN => {
            if xdebug_hash_extended_delete(
                xdebug_globals.globals.debugger.context.function_breakpoints,
                hkey,
                strlen(hkey) as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
            ) != 0
            {
                retval = SUCCESS as ::core::ffi::c_int;
            }
        }
        XDEBUG_BREAKPOINT_TYPE_EXCEPTION => {
            if xdebug_hash_extended_delete(
                xdebug_globals.globals.debugger.context.exception_breakpoints,
                hkey,
                strlen(hkey) as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
            ) != 0
            {
                retval = SUCCESS as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return retval;
}
pub const BREAKPOINT_ACTION_GET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BREAKPOINT_ACTION_REMOVE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BREAKPOINT_ACTION_UPDATE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
unsafe extern "C" fn breakpoint_do_action(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
    mut action: ::core::ffi::c_int,
) {
    let mut type_0: ::core::ffi::c_int = 0;
    let mut hkey: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    let mut breakpoint_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    let mut __switch_variable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    if breakpoint_admin_fetch(
        context,
        (if 'd' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
        }),
        &raw mut type_0,
        &raw mut hkey,
    ) == FAILURE as ::core::ffi::c_int
    {
        let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            205 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_0,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            strdup(error_message_from_code(205 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_0, message_0);
        xdebug_xml_add_child(*retval, error_0);
        return;
    }
    brk_info = breakpoint_brk_info_fetch(type_0, hkey);
    if action == BREAKPOINT_ACTION_UPDATE {
        if !if 's' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('s' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            __switch_variable = if 's' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('s' as i32 - 'a' as i32) as usize]).d
            };
            if strcmp(
                __switch_variable,
                b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).disabled = 0 as ::core::ffi::c_int;
            } else if strcmp(
                __switch_variable,
                b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).disabled = 1 as ::core::ffi::c_int;
            } else {
                let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                    .globals
                    .debugger
                    .status as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_5,
                    strlen(ta_5),
                    tv_5,
                    strlen(tv_5),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                    .globals
                    .debugger
                    .reason as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_6,
                    strlen(ta_6),
                    tv_6,
                    strlen(tv_6),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                    3 as ::core::ffi::c_int,
                );
                xdebug_xml_add_attribute_exl(
                    error_1,
                    ta_7,
                    strlen(ta_7),
                    tv_7,
                    strlen(tv_7),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                xdebug_xml_add_text(
                    message_1,
                    strdup(error_message_from_code(3 as ::core::ffi::c_int)),
                );
                xdebug_xml_add_child(error_1, message_1);
                xdebug_xml_add_child(*retval, error_1);
                return;
            }
        }
        if !if 'n' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('n' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            (*brk_info).original_lineno = strtol(
                if 'n' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
                },
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
            (*brk_info).resolved_lineno = (*brk_info).original_lineno;
        }
        if !if 'h' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('h' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            (*brk_info).hit_value = strtol(
                if 'h' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('h' as i32 - 'a' as i32) as usize]).d
                },
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        }
        if !if 'o' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('o' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            __switch_variable = if 'o' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('o' as i32 - 'a' as i32) as usize]).d
            };
            if strcmp(
                __switch_variable,
                b">=\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).hit_condition = XDEBUG_HIT_GREATER_EQUAL;
            } else if strcmp(
                __switch_variable,
                b"==\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).hit_condition = XDEBUG_HIT_EQUAL;
            } else if strcmp(
                __switch_variable,
                b"%\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).hit_condition = XDEBUG_HIT_MOD;
            } else {
                let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_8: *const ::core::ffi::c_char = b"status\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_8: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                    .globals
                    .debugger
                    .status as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_8,
                    strlen(ta_8),
                    tv_8,
                    strlen(tv_8),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_9: *const ::core::ffi::c_char = b"reason\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                    .globals
                    .debugger
                    .reason as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_9,
                    strlen(ta_9),
                    tv_9,
                    strlen(tv_9),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_10: *const ::core::ffi::c_char = b"code\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                    3 as ::core::ffi::c_int,
                );
                xdebug_xml_add_attribute_exl(
                    error_2,
                    ta_10,
                    strlen(ta_10),
                    tv_10,
                    strlen(tv_10),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                xdebug_xml_add_text(
                    message_2,
                    strdup(error_message_from_code(3 as ::core::ffi::c_int)),
                );
                xdebug_xml_add_child(error_2, message_2);
                xdebug_xml_add_child(*retval, error_2);
                return;
            }
        }
    }
    breakpoint_node = xdebug_xml_node_init_ex(
        b"breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    breakpoint_brk_info_add(breakpoint_node, brk_info);
    xdebug_xml_add_child(*retval, breakpoint_node);
    if action == BREAKPOINT_ACTION_REMOVE {
        breakpoint_remove(type_0, hkey);
        breakpoint_admin_remove(
            context,
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
        );
    }
}
unsafe extern "C" fn xdebug_dbgp_handle_breakpoint_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    breakpoint_do_action(retval, context, args, BREAKPOINT_ACTION_GET);
}
unsafe extern "C" fn xdebug_dbgp_handle_breakpoint_remove(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    breakpoint_do_action(retval, context, args, BREAKPOINT_ACTION_REMOVE);
}
unsafe extern "C" fn xdebug_dbgp_handle_breakpoint_update(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    breakpoint_do_action(retval, context, args, BREAKPOINT_ACTION_UPDATE);
}
unsafe extern "C" fn breakpoint_exists_helper(
    mut retval: *mut ::core::ffi::c_void,
    mut he: *mut xdebug_hash_element,
    mut key_to_match: *mut ::core::ffi::c_void,
) {
    let mut line_found: *mut ::core::ffi::c_int = retval as *mut ::core::ffi::c_int;
    let mut admin: *mut xdebug_brk_admin = (*he).ptr as *mut xdebug_brk_admin;
    if strcmp((*admin).key, key_to_match as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        *line_found = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn line_breakpoint_exists(
    mut context: *mut xdebug_con,
    mut key: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut line_found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    xdebug_hash_apply_with_argument(
        (*context).breakpoint_list,
        &raw mut line_found as *mut ::core::ffi::c_void,
        Some(
            breakpoint_exists_helper
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        key as *mut ::core::ffi::c_void,
    );
    return line_found;
}
unsafe extern "C" fn breakpoint_list_helper(
    mut xml: *mut ::core::ffi::c_void,
    mut he: *mut xdebug_hash_element,
    mut dummy: *mut ::core::ffi::c_void,
) {
    let mut xml_node: *mut xdebug_xml_node = xml as *mut xdebug_xml_node;
    let mut child: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut admin: *mut xdebug_brk_admin = (*he).ptr as *mut xdebug_brk_admin;
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    child = xdebug_xml_node_init_ex(
        b"breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    brk_info = breakpoint_brk_info_fetch((*admin).type_0, (*admin).key);
    breakpoint_brk_info_add(child, brk_info);
    xdebug_xml_add_child(xml_node, child);
}
unsafe extern "C" fn xdebug_dbgp_handle_breakpoint_list(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    xdebug_hash_apply_with_argument(
        (*context).breakpoint_list,
        *retval as *mut ::core::ffi::c_void,
        Some(
            breakpoint_list_helper
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        NULL_1,
    );
}
unsafe extern "C" fn warn_if_breakpoint_file_does_not_exist(
    mut brk_info: *mut xdebug_brk_info,
) {
    if !brk_info.is_null() && !(*brk_info).filename.is_null()
        && strstr(
                &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                b"://\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
    {
        let mut buf: stat = stat {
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
        if stat(
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            &raw mut buf,
        ) != 0 as ::core::ffi::c_int
        {
            xdebug_log_ex(
                XLOG_CHAN_DEBUG,
                XLOG_WARN,
                b"BRKFILE\0" as *const u8 as *const ::core::ffi::c_char,
                b"Breakpoint file name does not exist: %s (%s).\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                strerror(*__errno_location()),
            );
        }
    }
}
unsafe extern "C" fn xdebug_dbgp_handle_breakpoint_set(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    let mut __switch_variable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    brk_info = xdebug_brk_info_ctor();
    if if 't' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('t' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        xdebug_brk_info_dtor(brk_info);
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    } else {
        let mut i: ::core::ffi::c_int = 0;
        let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < XDEBUG_BREAKPOINT_TYPES_COUNT {
            if strcmp(
                xdebug_breakpoint_types[i as usize].name,
                (if 't' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
                }),
            ) == 0 as ::core::ffi::c_int
            {
                (*brk_info).brk_type = xdebug_breakpoint_types[i as usize].value;
                found = 1 as ::core::ffi::c_int;
                break;
            } else {
                i += 1;
            }
        }
        if found == 0 {
            xdebug_brk_info_dtor(brk_info);
            let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_0,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_0,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_0, message_0);
            xdebug_xml_add_child(*retval, error_0);
            return;
        }
    }
    if !if 's' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('s' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        __switch_variable = if 's' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('s' as i32 - 'a' as i32) as usize]).d
        };
        if strcmp(
            __switch_variable,
            b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).disabled = 0 as ::core::ffi::c_int;
        } else if strcmp(
            __switch_variable,
            b"disabled\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).disabled = 1 as ::core::ffi::c_int;
        } else {
            let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_6,
                strlen(ta_6),
                tv_6,
                strlen(tv_6),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_1,
                ta_7,
                strlen(ta_7),
                tv_7,
                strlen(tv_7),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_1,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_1, message_1);
            xdebug_xml_add_child(*retval, error_1);
            return;
        }
        let mut ta_8: *const ::core::ffi::c_char = b"state\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = strdup(
            if 's' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('s' as i32 - 'a' as i32) as usize]).d
            },
        );
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !(if 'o' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('o' as i32 - 'a' as i32) as usize]
    })
        .is_null()
        && !(if 'h' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('h' as i32 - 'a' as i32) as usize]
        })
            .is_null()
    {
        __switch_variable = if 'o' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('o' as i32 - 'a' as i32) as usize]).d
        };
        if strcmp(__switch_variable, b">=\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        {
            (*brk_info).hit_condition = XDEBUG_HIT_GREATER_EQUAL;
        } else if strcmp(
            __switch_variable,
            b"==\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).hit_condition = XDEBUG_HIT_EQUAL;
        } else if strcmp(
            __switch_variable,
            b"%\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).hit_condition = XDEBUG_HIT_MOD;
        } else {
            let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_9: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_9,
                strlen(ta_9),
                tv_9,
                strlen(tv_9),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_10: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_10: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_10,
                strlen(ta_10),
                tv_10,
                strlen(tv_10),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_11: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_11: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_2,
                ta_11,
                strlen(ta_11),
                tv_11,
                strlen(tv_11),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_2,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_2, message_2);
            xdebug_xml_add_child(*retval, error_2);
            return;
        }
        (*brk_info).hit_value = strtol(
            if 'h' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('h' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if !if 'r' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('r' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*brk_info).temporary = strtol(
            if 'r' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('r' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if strcmp(
        (if 't' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
        }),
        b"line\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
        || strcmp(
            (if 't' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
            }),
            b"conditional\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut new_length: size_t = 0 as size_t;
        let mut tmp_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut fse: *mut function_stack_entry = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        if if 'n' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('n' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            let mut error_3: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_3: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_12: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_12: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_12,
                strlen(ta_12),
                tv_12,
                strlen(tv_12),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_13: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_13: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_13,
                strlen(ta_13),
                tv_13,
                strlen(tv_13),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_14: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_14: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_3,
                ta_14,
                strlen(ta_14),
                tv_14,
                strlen(tv_14),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_3,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_3, message_3);
            xdebug_xml_add_child(*retval, error_3);
            return;
        }
        (*brk_info).original_lineno = strtol(
            if 'n' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        (*brk_info).resolved_lineno = (*brk_info).original_lineno;
        if if 'f' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('f' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            if fse.is_null() {
                let mut error_4: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut message_4: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_15: *const ::core::ffi::c_char = b"status\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_15: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                    .globals
                    .debugger
                    .status as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_15,
                    strlen(ta_15),
                    tv_15,
                    strlen(tv_15),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_16: *const ::core::ffi::c_char = b"reason\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_16: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                    .globals
                    .debugger
                    .reason as usize];
                xdebug_xml_add_attribute_exl(
                    *retval,
                    ta_16,
                    strlen(ta_16),
                    tv_16,
                    strlen(tv_16),
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_17: *const ::core::ffi::c_char = b"code\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_17: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                    301 as ::core::ffi::c_int,
                );
                xdebug_xml_add_attribute_exl(
                    error_4,
                    ta_17,
                    strlen(ta_17),
                    tv_17,
                    strlen(tv_17),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                xdebug_xml_add_text(
                    message_4,
                    strdup(error_message_from_code(301 as ::core::ffi::c_int)),
                );
                xdebug_xml_add_child(error_4, message_4);
                xdebug_xml_add_child(*retval, error_4);
                return;
            } else {
                let mut tmp_path: *mut ::core::ffi::c_char = xdebug_path_from_url(
                    (*fse).filename,
                );
                (*brk_info).filename = zend_string_init(
                    tmp_path,
                    strlen(tmp_path),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
        } else {
            let mut realpath_file: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut tmp_f: *mut zend_string = zend_string_init(
                if 'f' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('f' as i32 - 'a' as i32) as usize]).d
                },
                if 'f' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).l
                } else {
                    (*(*args).value[('f' as i32 - 'a' as i32) as usize]).l
                },
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            let mut tmp_path_0: *mut ::core::ffi::c_char = xdebug_path_from_url(tmp_f);
            (*brk_info).filename = zend_string_init(
                tmp_path_0,
                strlen(tmp_path_0),
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            if !tsrm_realpath(
                    &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                    &raw mut realpath_file as *mut ::core::ffi::c_char,
                )
                .is_null()
            {
                zend_string_release((*brk_info).filename as *mut zend_string);
                (*brk_info).filename = zend_string_init(
                    &raw mut realpath_file as *mut ::core::ffi::c_char,
                    strlen(&raw mut realpath_file as *mut ::core::ffi::c_char),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
            zend_string_release(tmp_f as *mut zend_string);
            free(tmp_path_0 as *mut ::core::ffi::c_void);
        }
        map_local_to_remote_replace(brk_info);
        warn_if_breakpoint_file_does_not_exist(brk_info);
        if !if '-' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('-' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            (*brk_info).condition = xdebug_base64_decode(
                (if '-' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
                }) as *mut ::core::ffi::c_uchar,
                if '-' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).l
                } else {
                    (*(*args).value[('-' as i32 - 'a' as i32) as usize]).l
                },
                &raw mut new_length,
            ) as *mut ::core::ffi::c_char;
        }
        tmp_name = xdebug_sprintf(
            b"%s$%lu\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
            (*brk_info).original_lineno,
        );
        if line_breakpoint_exists(context, tmp_name) != 0 {
            free(tmp_name as *mut ::core::ffi::c_void);
            xdebug_brk_info_dtor(brk_info);
            let mut error_5: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_5: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_18: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_18: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_18,
                strlen(ta_18),
                tv_18,
                strlen(tv_18),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_19: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_19: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_19,
                strlen(ta_19),
                tv_19,
                strlen(tv_19),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_20: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_20: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                200 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_5,
                ta_20,
                strlen(ta_20),
                tv_20,
                strlen(tv_20),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_5,
                strdup(error_message_from_code(200 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_5, message_5);
            xdebug_xml_add_child(*retval, error_5);
            return;
        }
        if strcmp(
            (if 't' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
            }),
            b"line\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).id = breakpoint_admin_add(
                context,
                XDEBUG_BREAKPOINT_TYPE_LINE,
                tmp_name,
            );
        } else {
            (*brk_info).id = breakpoint_admin_add(
                context,
                XDEBUG_BREAKPOINT_TYPE_CONDITIONAL,
                tmp_name,
            );
        }
        free(tmp_name as *mut ::core::ffi::c_void);
        xdebug_llist_insert_next(
            (*context).line_breakpoints,
            (*(*context).line_breakpoints).tail,
            brk_info as *mut ::core::ffi::c_void,
        );
        if xdebug_globals.globals.debugger.context.resolved_breakpoints != 0 {
            let mut lines_list: *mut xdebug_lines_list = ::core::ptr::null_mut::<
                xdebug_lines_list,
            >();
            if xdebug_hash_extended_find(
                xdebug_globals.globals.debugger.breakable_lines_map,
                &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                (*(*brk_info).filename).len as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut lines_list as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                line_breakpoint_resolve_helper(context, lines_list, brk_info);
            }
        }
        if !fse.is_null() {
            let mut loop_fse: *mut function_stack_entry = fse;
            let mut i_0: ::core::ffi::c_int = 0;
            let mut stack_size: size_t = (*xdebug_globals.globals.base.stack).count;
            i_0 = 0 as ::core::ffi::c_int;
            while (i_0 as size_t) < stack_size {
                xdebug_debugger_set_has_line_breakpoints(loop_fse);
                i_0 += 1;
                loop_fse = loop_fse.offset(-1);
            }
        }
    } else if strcmp(
        (if 't' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
        }),
        b"call\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
        || strcmp(
            (if 't' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
            }),
            b"return\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut dummy: *mut ::core::ffi::c_void = NULL_1;
        let mut tmp_name_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if strcmp(
            (if 't' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
            }),
            b"call\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            (*brk_info).function_break_type = XDEBUG_BREAKPOINT_TYPE_CALL;
        } else {
            (*brk_info).function_break_type = XDEBUG_BREAKPOINT_TYPE_RETURN;
        }
        if if 'm' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('m' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            let mut error_6: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_6: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_21: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_21: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_21,
                strlen(ta_21),
                tv_21,
                strlen(tv_21),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_22: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_22: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_22,
                strlen(ta_22),
                tv_22,
                strlen(tv_22),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_23: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_23: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_6,
                ta_23,
                strlen(ta_23),
                tv_23,
                strlen(tv_23),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_6,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_6, message_6);
            xdebug_xml_add_child(*retval, error_6);
            return;
        }
        (*brk_info).functionname = strdup(
            if 'm' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('m' as i32 - 'a' as i32) as usize]).d
            },
        );
        if !if 'a' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('a' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            (*brk_info).classname = strdup(
                if 'a' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('a' as i32 - 'a' as i32) as usize]).d
                },
            );
            tmp_name_0 = xdebug_sprintf(
                b"%c/%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::flags_any_set((*brk_info).function_break_type, XDEBUG_BREAKPOINT_TYPE_CALL) {
                    'C' as i32
                } else {
                    'R' as i32
                },
                if 'a' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('a' as i32 - 'a' as i32) as usize]).d
                },
                if 'm' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('m' as i32 - 'a' as i32) as usize]).d
                },
            );
        } else {
            tmp_name_0 = xdebug_sprintf(
                b"%c/%s\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::flags_any_set((*brk_info).function_break_type, XDEBUG_BREAKPOINT_TYPE_CALL) {
                    'C' as i32
                } else {
                    'R' as i32
                },
                if 'm' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('m' as i32 - 'a' as i32) as usize]).d
                },
            );
        }
        if xdebug_hash_extended_find(
            (*context).function_breakpoints,
            tmp_name_0,
            strlen(tmp_name_0) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut dummy as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        ) != 0
        {
            free(tmp_name_0 as *mut ::core::ffi::c_void);
            let mut error_7: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_7: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_24: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_24: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_24,
                strlen(ta_24),
                tv_24,
                strlen(tv_24),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_25: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_25: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_25,
                strlen(ta_25),
                tv_25,
                strlen(tv_25),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_26: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_26: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                200 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_7,
                ta_26,
                strlen(ta_26),
                tv_26,
                strlen(tv_26),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_7,
                strdup(error_message_from_code(200 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_7, message_7);
            xdebug_xml_add_child(*retval, error_7);
            return;
        }
        if xdebug_hash_add_or_update(
            (*context).function_breakpoints,
            tmp_name_0,
            strlen(tmp_name_0) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            brk_info as *const ::core::ffi::c_void,
        ) == 0
        {
            free(tmp_name_0 as *mut ::core::ffi::c_void);
            let mut error_8: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_8: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_27: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_27: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_27,
                strlen(ta_27),
                tv_27,
                strlen(tv_27),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_28: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_28: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_28,
                strlen(ta_28),
                tv_28,
                strlen(tv_28),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_29: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_29: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                200 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_8,
                ta_29,
                strlen(ta_29),
                tv_29,
                strlen(tv_29),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_8,
                strdup(error_message_from_code(200 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_8, message_8);
            xdebug_xml_add_child(*retval, error_8);
            return;
        } else if php_zend_type_core::flags_any_set((*brk_info).function_break_type, XDEBUG_BREAKPOINT_TYPE_CALL) {
            (*brk_info).id = breakpoint_admin_add(
                context,
                XDEBUG_BREAKPOINT_TYPE_CALL,
                tmp_name_0,
            );
        } else {
            (*brk_info).id = breakpoint_admin_add(
                context,
                XDEBUG_BREAKPOINT_TYPE_RETURN,
                tmp_name_0,
            );
        }
        (*brk_info).resolved = XDEBUG_BRK_RESOLVED;
        free(tmp_name_0 as *mut ::core::ffi::c_void);
    } else if strcmp(
        (if 't' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
        }),
        b"exception\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        if if 'x' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('x' as i32 - 'a' as i32) as usize]
        }
            .is_null()
        {
            let mut error_9: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_9: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_30: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_30: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_30,
                strlen(ta_30),
                tv_30,
                strlen(tv_30),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_31: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_31: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_31,
                strlen(ta_31),
                tv_31,
                strlen(tv_31),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_32: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_32: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_9,
                ta_32,
                strlen(ta_32),
                tv_32,
                strlen(tv_32),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_9,
                strdup(error_message_from_code(3 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_9, message_9);
            xdebug_xml_add_child(*retval, error_9);
            return;
        }
        (*brk_info).exceptionname = strdup(
            if 'x' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('x' as i32 - 'a' as i32) as usize]).d
            },
        );
        if xdebug_hash_add_or_update(
            (*context).exception_breakpoints,
            if 'x' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('x' as i32 - 'a' as i32) as usize]).d
            },
            (if 'x' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).l
            } else {
                (*(*args).value[('x' as i32 - 'a' as i32) as usize]).l
            }) as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            brk_info as *mut ::core::ffi::c_void,
        ) == 0
        {
            let mut error_10: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_10: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_33: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_33: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_33,
                strlen(ta_33),
                tv_33,
                strlen(tv_33),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_34: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_34: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_34,
                strlen(ta_34),
                tv_34,
                strlen(tv_34),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_35: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_35: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                200 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_10,
                ta_35,
                strlen(ta_35),
                tv_35,
                strlen(tv_35),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_10,
                strdup(error_message_from_code(200 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_10, message_10);
            xdebug_xml_add_child(*retval, error_10);
            return;
        } else {
            (*brk_info).id = breakpoint_admin_add(
                context,
                XDEBUG_BREAKPOINT_TYPE_EXCEPTION,
                if 'x' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('x' as i32 - 'a' as i32) as usize]).d
                },
            );
        }
        (*brk_info).resolved = XDEBUG_BRK_RESOLVED;
    } else if strcmp(
        (if 't' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
        }),
        b"watch\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut error_11: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_11: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_36: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_36: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_36,
            strlen(ta_36),
            tv_36,
            strlen(tv_36),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_37: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_37: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_37,
            strlen(ta_37),
            tv_37,
            strlen(tv_37),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_38: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_38: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            201 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_11,
            ta_38,
            strlen(ta_38),
            tv_38,
            strlen(tv_38),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_11,
            strdup(error_message_from_code(201 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_11, message_11);
        xdebug_xml_add_child(*retval, error_11);
        return;
    }
    let mut ta_39: *const ::core::ffi::c_char = b"id\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_39: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*brk_info).id,
    );
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_39,
        strlen(ta_39),
        tv_39,
        strlen(tv_39),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    breakpoint_brk_info_add_resolved(*retval, brk_info);
}
unsafe extern "C" fn xdebug_dbgp_handle_eval(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut eval_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret_xml: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut ret_zval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut new_length: size_t = 0 as size_t;
    let mut res: ::core::ffi::c_int = 0;
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut return_message: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if if '-' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('-' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    options = (*context).options as *mut xdebug_var_export_options;
    if !if 'p' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('p' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = strtol(
            if 'p' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('p' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = 0
            as ::core::ffi::c_int;
    }
    eval_string = xdebug_base64_decode(
        (if '-' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
        }) as *mut ::core::ffi::c_uchar,
        if '-' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).l
        } else {
            (*(*args).value[('-' as i32 - 'a' as i32) as usize]).l
        },
        &raw mut new_length,
    ) as *mut ::core::ffi::c_char;
    if eval_string.is_null() {
        let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            206 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_0,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            xdebug_sprintf(
                b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                error_message_from_code(206 as ::core::ffi::c_int),
                b"invalid base64-encoded data value\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
        );
        xdebug_xml_add_child(error_0, message_0);
        xdebug_xml_add_child(*retval, error_0);
        return;
    }
    res = xdebug_do_eval(eval_string, &raw mut ret_zval, &raw mut return_message);
    free(eval_string as *mut ::core::ffi::c_void);
    if res == 0 {
        if !return_message.is_null() {
            let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_6,
                strlen(ta_6),
                tv_6,
                strlen(tv_6),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_1,
                ta_7,
                strlen(ta_7),
                tv_7,
                strlen(tv_7),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_1,
                xdebug_sprintf(
                    b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    error_message_from_code(206 as ::core::ffi::c_int),
                    &raw mut (*return_message).val as *mut ::core::ffi::c_char,
                ),
            );
            xdebug_xml_add_child(error_1, message_1);
            xdebug_xml_add_child(*retval, error_1);
            return;
        } else {
            let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_8: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_8: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_8,
                strlen(ta_8),
                tv_8,
                strlen(tv_8),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_9: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_9,
                strlen(ta_9),
                tv_9,
                strlen(tv_9),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_10: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_2,
                ta_10,
                strlen(ta_10),
                tv_10,
                strlen(tv_10),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_2,
                strdup(error_message_from_code(206 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_2, message_2);
            xdebug_xml_add_child(*retval, error_2);
            return;
        }
    } else {
        ret_xml = xdebug_get_zval_value_xml_node_ex(
            ::core::ptr::null_mut::<xdebug_str>(),
            &raw mut ret_zval,
            XDEBUG_VAR_TYPE_NORMAL,
            options,
        );
        xdebug_xml_add_child(*retval, ret_xml);
        zval_ptr_dtor(&raw mut ret_zval);
    };
}
unsafe extern "C" fn xdebug_send_stream(
    mut name: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut str_length: ::core::ffi::c_uint,
) {
    let mut message: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    if !xdebug_globals.globals.debugger.remote_connection_enabled {
        return;
    }
    message = xdebug_xml_node_init_ex(
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        message,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        message,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"type\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = name as *mut ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        message,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text_ex(
        message,
        xdebug_strndup(str, str_length as ::core::ffi::c_int),
        str_length as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    send_message(&raw mut xdebug_globals.globals.debugger.context, message);
    xdebug_xml_node_dtor(message);
}
unsafe extern "C" fn xdebug_dbgp_handle_stderr(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut ta: *const ::core::ffi::c_char = b"success\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"0\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_stdout(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut mode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut success: *const ::core::ffi::c_char = b"0\0" as *const u8
        as *const ::core::ffi::c_char;
    if if 'c' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('c' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    mode = strtol(
        if 'c' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('c' as i32 - 'a' as i32) as usize]).d
        },
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.stdout_mode = mode;
    success = b"1\0" as *const u8 as *const ::core::ffi::c_char;
    let mut ta_2: *const ::core::ffi::c_char = b"success\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_2: *const ::core::ffi::c_char = strdup(success);
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_2,
        strlen(ta_2),
        tv_2,
        strlen(tv_2),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_stop(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    xdebug_globals.globals.debugger.status = DBGP_STATUS_STOPPED;
    let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
        .globals
        .debugger
        .status as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
        .globals
        .debugger
        .reason as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_run(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut ta: *const ::core::ffi::c_char = b"filename\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = &raw mut (*(*context).program_name).val
        as *mut ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_step_into(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    xdebug_globals.globals.debugger.context.do_next = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_step = 1 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_finish = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_dbgp_handle_step_out(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    xdebug_globals.globals.debugger.context.do_next = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_step = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_finish = 1 as ::core::ffi::c_int;
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    if !fse.is_null() {
        xdebug_globals.globals.debugger.context.finish_level = (*fse).level()
            as ::core::ffi::c_int;
        xdebug_globals.globals.debugger.context.finish_func_nr = (*fse).function_nr
            as ::core::ffi::c_int;
    } else {
        xdebug_globals.globals.debugger.context.finish_level = -(1
            as ::core::ffi::c_int);
        xdebug_globals.globals.debugger.context.finish_func_nr = -(1
            as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn xdebug_dbgp_handle_step_over(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    xdebug_globals.globals.debugger.context.do_next = 1 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_step = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.context.do_finish = 0 as ::core::ffi::c_int;
    fse = xdebug_vector_element_get(
        xdebug_globals.globals.base.stack,
        (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
    ) as *mut function_stack_entry;
    if !fse.is_null() {
        xdebug_globals.globals.debugger.context.next_level = (*fse).level()
            as ::core::ffi::c_int;
        xdebug_globals.globals.debugger.context.next_stack = xdebug_globals
            .globals
            .base
            .stack;
    } else {
        xdebug_globals.globals.debugger.context.next_level = 0 as ::core::ffi::c_int;
        xdebug_globals.globals.debugger.context.next_stack = ::core::ptr::null_mut::<
            xdebug_vector,
        >();
    };
}
unsafe extern "C" fn xdebug_dbgp_handle_detach(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    xdebug_globals.globals.debugger.status = DBGP_STATUS_DETACHED;
    let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[3
        as ::core::ffi::c_int as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
        .globals
        .debugger
        .reason as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    (*xdebug_globals.globals.debugger.context.handler)
        .remote_deinit
        .expect(
            "non-null function pointer",
        )(&raw mut xdebug_globals.globals.debugger.context);
    xdebug_mark_debug_connection_not_active();
    xdebug_globals.globals.debugger.stdout_mode = 0 as ::core::ffi::c_int;
    xdebug_globals.globals.debugger.detached = 1 as ::core::ffi::c_int != 0;
    if !(if '-' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('-' as i32 - 'a' as i32) as usize]
    })
        .is_null()
        && (if '-' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).l
        } else {
            (*(*args).value[('-' as i32 - 'a' as i32) as usize]).l
        }) > 0 as size_t
    {
        let mut new_value: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
            ::core::ffi::c_uchar,
        >();
        let mut new_length: size_t = 0 as size_t;
        new_value = xdebug_base64_decode(
            (if '-' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
            }) as *mut ::core::ffi::c_uchar,
            if '-' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).l
            } else {
                (*(*args).value[('-' as i32 - 'a' as i32) as usize]).l
            },
            &raw mut new_length,
        );
        if !new_value.is_null() {
            if xdebug_is_printable(new_value as *mut ::core::ffi::c_char, new_length) {
                xdebug_globals.globals.debugger.context.detached_message = new_value
                    as *mut ::core::ffi::c_char;
            } else {
                free(new_value as *mut ::core::ffi::c_void);
                xdebug_globals.globals.debugger.context.detached_message = strdup(
                    if '-' as i32 == '-' as i32 {
                        (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                    } else {
                        (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
                    },
                );
            }
        } else {
            xdebug_globals.globals.debugger.context.detached_message = strdup(
                if '-' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
                },
            );
        }
        xdebug_log_ex(
            XLOG_CHAN_DEBUG,
            XLOG_WARN,
            b"DETACH\0" as *const u8 as *const ::core::ffi::c_char,
            b"Debug client detached: %s\0" as *const u8 as *const ::core::ffi::c_char,
            xdebug_globals.globals.debugger.context.detached_message,
        );
    }
}
unsafe extern "C" fn xdebug_dbgp_handle_source(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut source: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    let mut begin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end: ::core::ffi::c_int = 999999 as ::core::ffi::c_int;
    let mut filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    if if 'f' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('f' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        fse = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        if !fse.is_null() {
            filename = zend_string_copy((*fse).filename as *mut zend_string)
                as *mut zend_string;
        } else {
            let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error, message);
            xdebug_xml_add_child(*retval, error);
            return;
        }
    } else {
        filename = zend_string_init(
            if 'f' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('f' as i32 - 'a' as i32) as usize]).d
            },
            if 'f' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).l
            } else {
                (*(*args).value[('f' as i32 - 'a' as i32) as usize]).l
            },
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    if !if 'b' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('b' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        begin = strtol(
            if 'b' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('b' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if !if 'e' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('e' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        end = strtol(
            if 'e' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('e' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    xdebug_globals.globals.debugger.breakpoints_allowed = 0 as ::core::ffi::c_int != 0;
    source = return_source(filename, begin, end);
    xdebug_globals.globals.debugger.breakpoints_allowed = 1 as ::core::ffi::c_int != 0;
    zend_string_release(filename as *mut zend_string);
    if source.is_null() {
        let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            100 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_0,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            strdup(error_message_from_code(100 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_0, message_0);
        xdebug_xml_add_child(*retval, error_0);
        return;
    } else {
        xdebug_xml_add_text_ex(
            *retval,
            strdup((*source).d),
            (*source).l as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_str_free(source);
    };
}
unsafe extern "C" fn xdebug_dbgp_handle_feature_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut __switch_variable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    options = (*context).options as *mut xdebug_var_export_options;
    if if 'n' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('n' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    let mut ta_2: *const ::core::ffi::c_char = b"feature_name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_2: *const ::core::ffi::c_char = strdup(
        if 'n' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
        },
    );
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_2,
        strlen(ta_2),
        tv_2,
        strlen(tv_2),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    __switch_variable = if 'n' as i32 == '-' as i32 {
        (*(*args).value[26 as ::core::ffi::c_int as usize]).d
    } else {
        (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
    };
    if strcmp(
        __switch_variable,
        b"breakpoint_languages\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut ta_3: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = b"0\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"breakpoint_types\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(
                b"line conditional call return exception\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
        );
        let mut ta_4: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"data_encoding\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut ta_5: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_5: *const ::core::ffi::c_char = b"0\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_5,
            strlen(ta_5),
            tv_5,
            strlen(tv_5),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"iso-8859-1\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_6: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"language_name\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"PHP\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_7: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"language_supports_threads\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"0\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_8: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"multiple_sessions\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"0\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_9: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_9: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_9,
            strlen(ta_9),
            tv_9,
            strlen(tv_9),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"language_version\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(xdebug_globals.globals.base.php_version_run_time),
        );
        let mut ta_10: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_10: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_10,
            strlen(ta_10),
            tv_10,
            strlen(tv_10),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"max_children\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*options).max_children,
            ),
        );
        let mut ta_11: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_11: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_11,
            strlen(ta_11),
            tv_11,
            strlen(tv_11),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"max_data\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*options).max_data,
            ),
        );
        let mut ta_12: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_12: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_12,
            strlen(ta_12),
            tv_12,
            strlen(tv_12),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"max_depth\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*options).max_depth,
            ),
        );
        let mut ta_13: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_13: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_13,
            strlen(ta_13),
            tv_13,
            strlen(tv_13),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"protocol_version\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(*retval, strdup(DBGP_VERSION.as_ptr()));
        let mut ta_14: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_14: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_14,
            strlen(ta_14),
            tv_14,
            strlen(tv_14),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"supported_encodings\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"iso-8859-1\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_15: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_15: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_15,
            strlen(ta_15),
            tv_15,
            strlen(tv_15),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"supports_async\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"0\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_16: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_16: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_16,
            strlen(ta_16),
            tv_16,
            strlen(tv_16),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"supports_postmortem\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            strdup(b"1\0" as *const u8 as *const ::core::ffi::c_char),
        );
        let mut ta_17: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_17: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_17,
            strlen(ta_17),
            tv_17,
            strlen(tv_17),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"show_hidden\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*options).show_hidden,
            ),
        );
        let mut ta_18: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_18: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_18,
            strlen(ta_18),
            tv_18,
            strlen(tv_18),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"extended_properties\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*options).extended_properties,
            ),
        );
        let mut ta_19: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_19: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_19,
            strlen(ta_19),
            tv_19,
            strlen(tv_19),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"notify_ok\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.globals.debugger.context.send_notifications,
            ),
        );
        let mut ta_20: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_20: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_20,
            strlen(ta_20),
            tv_20,
            strlen(tv_20),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"resolved_breakpoints\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.globals.debugger.context.resolved_breakpoints,
            ),
        );
        let mut ta_21: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_21: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_21,
            strlen(ta_21),
            tv_21,
            strlen(tv_21),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"breakpoint_details\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.globals.debugger.context.breakpoint_details,
            ),
        );
        let mut ta_22: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_22: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_22,
            strlen(ta_22),
            tv_22,
            strlen(tv_22),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"breakpoint_include_return_value\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.globals.debugger.context.breakpoint_include_return_value,
            ),
        );
        let mut ta_23: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_23: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_23,
            strlen(ta_23),
            tv_23,
            strlen(tv_23),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else if strcmp(
        __switch_variable,
        b"virtual_exception_value\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_xml_add_text(
            *retval,
            xdebug_sprintf(
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                xdebug_globals.globals.debugger.context.virtual_exception_value,
            ),
        );
        let mut ta_24: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_24: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_24,
            strlen(ta_24),
            tv_24,
            strlen(tv_24),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        xdebug_xml_add_text(
            *retval,
            strdup(
                if !lookup_cmd(
                        if 'n' as i32 == '-' as i32 {
                            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                        } else {
                            (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
                        },
                    )
                    .is_null()
                {
                    b"1\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"0\0" as *const u8 as *const ::core::ffi::c_char
                },
            ),
        );
        let mut ta_25: *const ::core::ffi::c_char = b"supported\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_25: *const ::core::ffi::c_char = if !lookup_cmd(
                if 'n' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
                },
            )
            .is_null()
        {
            b"1\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"0\0" as *const u8 as *const ::core::ffi::c_char
        };
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_25,
            strlen(ta_25),
            tv_25,
            strlen(tv_25),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    };
}
unsafe extern "C" fn xdebug_dbgp_handle_feature_set(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut __switch_variable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    options = (*context).options as *mut xdebug_var_export_options;
    if (if 'n' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('n' as i32 - 'a' as i32) as usize]
    })
        .is_null()
        || (if 'v' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('v' as i32 - 'a' as i32) as usize]
        })
            .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    __switch_variable = if 'n' as i32 == '-' as i32 {
        (*(*args).value[26 as ::core::ffi::c_int as usize]).d
    } else {
        (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
    };
    if strcmp(
        __switch_variable,
        b"encoding\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        if strcmp(
            (if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            }),
            b"iso-8859-1\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0 as ::core::ffi::c_int
        {
            let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                900 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_0,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_0,
                strdup(error_message_from_code(900 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_0, message_0);
            xdebug_xml_add_child(*retval, error_0);
            return;
        }
    } else if strcmp(
        __switch_variable,
        b"max_children\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        (*options).max_children = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"max_data\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        (*options).max_data = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"max_depth\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        let mut i: ::core::ffi::c_int = 0;
        (*options).max_depth = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
        free((*options).runtime as *mut ::core::ffi::c_void);
        (*options).runtime = malloc(
            ((*options).max_depth as size_t)
                .wrapping_mul(
                    ::core::mem::size_of::<xdebug_var_runtime_page>() as size_t,
                ),
        ) as *mut xdebug_var_runtime_page;
        i = 0 as ::core::ffi::c_int;
        while i < (*options).max_depth {
            (*(*options).runtime.offset(i as isize)).page = 0 as ::core::ffi::c_int;
            (*(*options).runtime.offset(i as isize)).current_element_nr = 0
                as ::core::ffi::c_int;
            i += 1;
        }
    } else if strcmp(
        __switch_variable,
        b"show_hidden\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        (*options).show_hidden = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"extended_properties\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        (*options).extended_properties = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"notify_ok\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.debugger.context.send_notifications = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"resolved_breakpoints\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.debugger.context.resolved_breakpoints = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"breakpoint_details\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.debugger.context.breakpoint_details = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"breakpoint_include_return_value\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.debugger.context.breakpoint_include_return_value = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else if strcmp(
        __switch_variable,
        b"virtual_exception_value\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        xdebug_globals.globals.debugger.context.virtual_exception_value = strtol(
            if 'v' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('v' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else {
        let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_5,
            strlen(ta_5),
            tv_5,
            strlen(tv_5),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_1,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_1,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_1, message_1);
        xdebug_xml_add_child(*retval, error_1);
        return;
    }
    let mut ta_8: *const ::core::ffi::c_char = b"feature\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_8: *const ::core::ffi::c_char = strdup(
        if 'n' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
        },
    );
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_8,
        strlen(ta_8),
        tv_8,
        strlen(tv_8),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    let mut ta_9: *const ::core::ffi::c_char = b"success\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_9: *const ::core::ffi::c_char = b"1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_9,
        strlen(ta_9),
        tv_9,
        strlen(tv_9),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_typemap_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut type_0: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut ta: *const ::core::ffi::c_char = b"xmlns:xsi\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"http://www.w3.org/2001/XMLSchema-instance\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xsd\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"http://www.w3.org/2001/XMLSchema\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while i < XDEBUG_TYPES_COUNT {
        type_0 = xdebug_xml_node_init_ex(
            b"map\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"name\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_dbgp_typemap[i
            as usize][1 as ::core::ffi::c_int as usize];
        xdebug_xml_add_attribute_exl(
            type_0,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"type\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_typemap[i
            as usize][0 as ::core::ffi::c_int as usize];
        xdebug_xml_add_attribute_exl(
            type_0,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        if !xdebug_dbgp_typemap[i as usize][2 as ::core::ffi::c_int as usize].is_null() {
            let mut ta_3: *const ::core::ffi::c_char = b"xsi:type\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_typemap[i
                as usize][2 as ::core::ffi::c_int as usize];
            xdebug_xml_add_attribute_exl(
                type_0,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_xml_add_child(*retval, type_0);
        i += 1;
    }
}
unsafe extern "C" fn add_constant_node(
    mut node: *mut xdebug_xml_node,
    mut name: *mut xdebug_str,
    mut const_val: *mut zval,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut contents: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    contents = xdebug_get_zval_value_xml_node_ex(
        name,
        const_val,
        XDEBUG_VAR_TYPE_CONSTANT,
        options,
    );
    if contents.is_null() {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(
        contents,
        b"facet\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !orig_value.is_null() {
        xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char);
        xdebug_str_add(
            orig_value,
            b"constant\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
    } else {
        let mut ta: *const ::core::ffi::c_char = b"facet\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"constant\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            contents,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    xdebug_xml_add_child(node, contents);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn add_variable_node(
    mut node: *mut xdebug_xml_node,
    mut name: *mut xdebug_str,
    mut var_only: ::core::ffi::c_int,
    mut non_null: ::core::ffi::c_int,
    mut no_eval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut contents: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    contents = get_symbol(name, options);
    if contents.is_null() {
        return FAILURE as ::core::ffi::c_int;
    }
    xdebug_xml_add_child(node, contents);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_get_constant(
    mut val: *mut xdebug_str,
    mut const_val: *mut zval,
) -> ::core::ffi::c_int {
    let mut tmp_const: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp_const = zend_get_constant_str((*val).d, (*val).l);
    if tmp_const.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    *const_val = *tmp_const;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_dbgp_handle_property_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut context_nr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut old_max_data: ::core::ffi::c_int = 0;
    let mut options: *mut xdebug_var_export_options = (*context).options
        as *mut xdebug_var_export_options;
    if if 'n' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('n' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    if !if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        depth = strtol(
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if !if 'c' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('c' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        context_nr = strtol(
            if 'c' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('c' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if context_nr == 0 as ::core::ffi::c_int {
        fse = xdebug_get_stack_frame(depth);
        if !fse.is_null() {
            let mut old_fse: *mut function_stack_entry = xdebug_get_stack_frame(
                depth - 1 as ::core::ffi::c_int,
            );
            if depth > 0 as ::core::ffi::c_int {
                xdebug_lib_set_active_data((*old_fse).execute_data);
            } else {
                xdebug_lib_set_active_data(
                    executor_globals.current_execute_data as *mut zend_execute_data,
                );
            }
            xdebug_lib_set_active_stack_entry(fse);
            xdebug_lib_set_active_symbol_table((*fse).symbol_table);
        } else {
            let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_0,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_0,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_0, message_0);
            xdebug_xml_add_child(*retval, error_0);
            return;
        }
    } else if context_nr == 1 as ::core::ffi::c_int {
        xdebug_lib_set_active_symbol_table(&raw mut executor_globals.symbol_table);
    } else if context_nr == 2 as ::core::ffi::c_int {} else {
        let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_5,
            strlen(ta_5),
            tv_5,
            strlen(tv_5),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_1,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_1,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_1, message_1);
        xdebug_xml_add_child(*retval, error_1);
        return;
    }
    if !if 'p' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('p' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = strtol(
            if 'p' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('p' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = 0
            as ::core::ffi::c_int;
    }
    old_max_data = (*options).max_data;
    if !if 'm' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('m' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*options).max_data = strtol(
            if 'm' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('m' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if context_nr == 2 as ::core::ffi::c_int {
        let mut const_val: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        if xdebug_get_constant(
            if 'n' as i32 == '-' as i32 {
                (*args).value[26 as ::core::ffi::c_int as usize]
            } else {
                (*args).value[('n' as i32 - 'a' as i32) as usize]
            },
            &raw mut const_val,
        ) == 0
        {
            (*options).max_data = old_max_data;
            let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_8: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_8: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_8,
                strlen(ta_8),
                tv_8,
                strlen(tv_8),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_9: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_9,
                strlen(ta_9),
                tv_9,
                strlen(tv_9),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_10: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_2,
                ta_10,
                strlen(ta_10),
                tv_10,
                strlen(tv_10),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_2,
                strdup(error_message_from_code(300 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_2, message_2);
            xdebug_xml_add_child(*retval, error_2);
            return;
        }
        if add_constant_node(
            *retval,
            (if 'n' as i32 == '-' as i32 {
                (*args).value[26 as ::core::ffi::c_int as usize]
            } else {
                (*args).value[('n' as i32 - 'a' as i32) as usize]
            }),
            &raw mut const_val,
            options,
        ) == FAILURE as ::core::ffi::c_int
        {
            (*options).max_data = old_max_data;
            let mut error_3: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_3: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_11: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_11: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_11,
                strlen(ta_11),
                tv_11,
                strlen(tv_11),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_12: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_12: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_12,
                strlen(ta_12),
                tv_12,
                strlen(tv_12),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_13: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_13: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_3,
                ta_13,
                strlen(ta_13),
                tv_13,
                strlen(tv_13),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_3,
                strdup(error_message_from_code(300 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_3, message_3);
            xdebug_xml_add_child(*retval, error_3);
            return;
        }
    } else {
        let mut add_var_retval: ::core::ffi::c_int = 0;
        xdebug_globals.globals.debugger.context.inhibit_notifications = 1
            as ::core::ffi::c_int;
        add_var_retval = add_variable_node(
            *retval,
            if 'n' as i32 == '-' as i32 {
                (*args).value[26 as ::core::ffi::c_int as usize]
            } else {
                (*args).value[('n' as i32 - 'a' as i32) as usize]
            },
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            options,
        );
        xdebug_globals.globals.debugger.context.inhibit_notifications = 0
            as ::core::ffi::c_int;
        if add_var_retval == FAILURE as ::core::ffi::c_int {
            (*options).max_data = old_max_data;
            let mut error_4: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_4: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_14: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_14: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_14,
                strlen(ta_14),
                tv_14,
                strlen(tv_14),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_15: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_15: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_15,
                strlen(ta_15),
                tv_15,
                strlen(tv_15),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_16: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_16: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_4,
                ta_16,
                strlen(ta_16),
                tv_16,
                strlen(tv_16),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_4,
                strdup(error_message_from_code(300 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_4, message_4);
            xdebug_xml_add_child(*retval, error_4);
            return;
        }
    }
    (*options).max_data = old_max_data;
}
unsafe extern "C" fn xdebug_dbgp_handle_property_set(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut new_value: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut new_length: size_t = 0 as size_t;
    let mut depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut context_nr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut res: ::core::ffi::c_int = 0;
    let mut eval_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cast_as: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ret_zval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut options: *mut xdebug_var_export_options = (*context).options
        as *mut xdebug_var_export_options;
    let mut original_execute_data: *mut zend_execute_data = ::core::ptr::null_mut::<
        zend_execute_data,
    >();
    let mut __switch_variable: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if if 'n' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('n' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    if if '-' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('-' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_0,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_0, message_0);
        xdebug_xml_add_child(*retval, error_0);
        return;
    }
    if !if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        depth = strtol(
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if !if 'c' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('c' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        context_nr = strtol(
            if 'c' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('c' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if context_nr == 0 as ::core::ffi::c_int {
        fse = xdebug_get_stack_frame(depth);
        if !fse.is_null() {
            let mut old_fse: *mut function_stack_entry = xdebug_get_stack_frame(
                depth - 1 as ::core::ffi::c_int,
            );
            if depth > 0 as ::core::ffi::c_int {
                xdebug_lib_set_active_data((*old_fse).execute_data);
            } else {
                xdebug_lib_set_active_data(
                    executor_globals.current_execute_data as *mut zend_execute_data,
                );
            }
            xdebug_lib_set_active_stack_entry(fse);
            xdebug_lib_set_active_symbol_table((*fse).symbol_table);
        } else {
            let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_6,
                strlen(ta_6),
                tv_6,
                strlen(tv_6),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_1,
                ta_7,
                strlen(ta_7),
                tv_7,
                strlen(tv_7),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_1,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_1, message_1);
            xdebug_xml_add_child(*retval, error_1);
            return;
        }
    } else {
        xdebug_lib_set_active_symbol_table(&raw mut executor_globals.symbol_table);
    }
    if !if 'p' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('p' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = strtol(
            if 'p' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('p' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = 0
            as ::core::ffi::c_int;
    }
    new_value = xdebug_base64_decode(
        (if '-' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('-' as i32 - 'a' as i32) as usize]).d
        }) as *mut ::core::ffi::c_uchar,
        if '-' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).l
        } else {
            (*(*args).value[('-' as i32 - 'a' as i32) as usize]).l
        },
        &raw mut new_length,
    );
    if new_value.is_null() {
        let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_8: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_9: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_9,
            strlen(ta_9),
            tv_9,
            strlen(tv_9),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_10: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            206 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_2,
            ta_10,
            strlen(ta_10),
            tv_10,
            strlen(tv_10),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_2,
            xdebug_sprintf(
                b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
                error_message_from_code(206 as ::core::ffi::c_int),
                b"invalid base64-encoded data value\0" as *const u8
                    as *const ::core::ffi::c_char,
            ),
        );
        xdebug_xml_add_child(error_2, message_2);
        xdebug_xml_add_child(*retval, error_2);
        return;
    }
    cast_as = b"\0" as *const u8 as *const ::core::ffi::c_char;
    if !if 't' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('t' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        __switch_variable = if 't' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('t' as i32 - 'a' as i32) as usize]).d
        };
        if strcmp(
            __switch_variable,
            b"bool\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            cast_as = b"(bool) \0" as *const u8 as *const ::core::ffi::c_char;
        } else if strcmp(
            __switch_variable,
            b"int\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            cast_as = b"(int) \0" as *const u8 as *const ::core::ffi::c_char;
        } else if strcmp(
            __switch_variable,
            b"float\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            cast_as = b"(float) \0" as *const u8 as *const ::core::ffi::c_char;
        } else if strcmp(
            __switch_variable,
            b"string\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            cast_as = b"(string) \0" as *const u8 as *const ::core::ffi::c_char;
        } else {
            let mut ta_11: *const ::core::ffi::c_char = b"success\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_11: *const ::core::ffi::c_char = b"0\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_11,
                strlen(ta_11),
                tv_11,
                strlen(tv_11),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    }
    if depth > 0 as ::core::ffi::c_int {
        original_execute_data = executor_globals.current_execute_data
            as *mut zend_execute_data;
        executor_globals.current_execute_data = xdebug_lib_get_active_data()
            as *mut _zend_execute_data;
    }
    eval_string = xdebug_sprintf(
        b"%s = %s %s\0" as *const u8 as *const ::core::ffi::c_char,
        if 'n' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('n' as i32 - 'a' as i32) as usize]).d
        },
        cast_as,
        new_value,
    );
    res = xdebug_do_eval(
        eval_string,
        &raw mut ret_zval,
        ::core::ptr::null_mut::<*mut zend_string>(),
    );
    if depth > 0 as ::core::ffi::c_int {
        executor_globals.current_execute_data = original_execute_data
            as *mut _zend_execute_data;
    }
    free(eval_string as *mut ::core::ffi::c_void);
    free(new_value as *mut ::core::ffi::c_void);
    if res == 0 {
        let mut ta_12: *const ::core::ffi::c_char = b"success\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_12: *const ::core::ffi::c_char = b"0\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_12,
            strlen(ta_12),
            tv_12,
            strlen(tv_12),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    } else {
        zval_ptr_dtor_nogc(&raw mut ret_zval);
        let mut ta_13: *const ::core::ffi::c_char = b"success\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_13: *const ::core::ffi::c_char = b"1\0" as *const u8
            as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_13,
            strlen(ta_13),
            tv_13,
            strlen(tv_13),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    };
}
unsafe extern "C" fn add_variable_contents_node(
    mut node: *mut xdebug_xml_node,
    mut name: *mut xdebug_str,
    mut var_only: ::core::ffi::c_int,
    mut non_null: ::core::ffi::c_int,
    mut no_eval: ::core::ffi::c_int,
    mut options: *mut xdebug_var_export_options,
) -> ::core::ffi::c_int {
    let mut contents_found: ::core::ffi::c_int = 0;
    contents_found = get_symbol_contents(name, node, options);
    if contents_found == 0 {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_dbgp_handle_property_value(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut context_nr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut old_max_data: ::core::ffi::c_int = 0;
    let mut options: *mut xdebug_var_export_options = (*context).options
        as *mut xdebug_var_export_options;
    if if 'n' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('n' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    if !if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        depth = strtol(
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if !if 'c' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('c' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        context_nr = strtol(
            if 'c' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('c' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if context_nr == 0 as ::core::ffi::c_int {
        fse = xdebug_get_stack_frame(depth);
        if !fse.is_null() {
            let mut old_fse: *mut function_stack_entry = xdebug_get_stack_frame(
                depth - 1 as ::core::ffi::c_int,
            );
            if depth > 0 as ::core::ffi::c_int {
                xdebug_lib_set_active_data((*old_fse).execute_data);
            } else {
                xdebug_lib_set_active_data(
                    executor_globals.current_execute_data as *mut zend_execute_data,
                );
            }
            xdebug_lib_set_active_stack_entry(fse);
            xdebug_lib_set_active_symbol_table((*fse).symbol_table);
        } else {
            let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error_0,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_0,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error_0, message_0);
            xdebug_xml_add_child(*retval, error_0);
            return;
        }
    } else {
        xdebug_lib_set_active_symbol_table(&raw mut executor_globals.symbol_table);
    }
    if !if 'p' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('p' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = strtol(
            if 'p' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('p' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    } else {
        (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = 0
            as ::core::ffi::c_int;
    }
    old_max_data = (*options).max_data;
    if !if 'm' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('m' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        (*options).max_data = strtol(
            if 'm' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('m' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as ::core::ffi::c_int;
    }
    if (*options).max_data < 0 as ::core::ffi::c_int {
        (*options).max_data = old_max_data;
        let mut error_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_5: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_5: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_5,
            strlen(ta_5),
            tv_5,
            strlen(tv_5),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_6: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_7: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_1,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_1,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_1, message_1);
        xdebug_xml_add_child(*retval, error_1);
        return;
    }
    if add_variable_contents_node(
        *retval,
        (if 'n' as i32 == '-' as i32 {
            (*args).value[26 as ::core::ffi::c_int as usize]
        } else {
            (*args).value[('n' as i32 - 'a' as i32) as usize]
        }),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        options,
    ) == FAILURE as ::core::ffi::c_int
    {
        (*options).max_data = old_max_data;
        let mut error_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_2: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_8: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_9: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_9,
            strlen(ta_9),
            tv_9,
            strlen(tv_9),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_10: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_10: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            300 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_2,
            ta_10,
            strlen(ta_10),
            tv_10,
            strlen(tv_10),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_2,
            strdup(error_message_from_code(300 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_2, message_2);
        xdebug_xml_add_child(*retval, error_2);
        return;
    }
    (*options).max_data = old_max_data;
}
unsafe extern "C" fn attach_declared_var_with_contents(
    mut xml: *mut ::core::ffi::c_void,
    mut he: *mut xdebug_hash_element,
    mut options: *mut ::core::ffi::c_void,
) {
    let mut name: *mut xdebug_str = (*he).ptr as *mut xdebug_str;
    let mut node: *mut xdebug_xml_node = xml as *mut xdebug_xml_node;
    let mut contents: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    contents = get_symbol(name, options as *mut xdebug_var_export_options);
    if contents.is_null() {
        xdebug_var_xml_attach_uninitialized_var(
            options as *mut xdebug_var_export_options,
            node,
            name,
        );
        return;
    }
    xdebug_xml_add_child(node, contents);
}
unsafe extern "C" fn xdebug_add_filtered_symboltable_var(
    mut symbol: *mut zval,
    mut num_args: ::core::ffi::c_int,
    mut args: ::core::ffi::VaList,
    mut hash_key: *mut zend_hash_key,
) -> ::core::ffi::c_int {
    let mut tmp_hash: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
    let mut args = crate::valist::VaListImpl::from_va_list(args);
    tmp_hash = args.arg::<*mut xdebug_hash>();
    if (*hash_key).key.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if *(&raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        return 0 as ::core::ffi::c_int;
    }
    if strcmp(
        b"argc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if strcmp(
        b"argv\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if *(&raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '_' as i32
    {
        if strcmp(
            b"_COOKIE\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_ENV\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_FILES\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_GET\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_POST\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"_SESSION\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    if *(&raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char)
        .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'H' as i32
    {
        if strcmp(
            b"HTTP_COOKIE_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_ENV_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_GET_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_POST_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_POST_FILES\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_RAW_POST_DATA\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_SERVER_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        if strcmp(
            b"HTTP_SESSION_VARS\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    if strcmp(
        b"GLOBALS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    xdebug_hash_add_or_update(
        tmp_hash,
        &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
        (*(*hash_key).key).len as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        xdebug_str_create(
            &raw mut (*(*hash_key).key).val as *mut ::core::ffi::c_char,
            (*(*hash_key).key).len,
        ) as *const ::core::ffi::c_void,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn attach_context_vars(
    mut node: *mut xdebug_xml_node,
    mut options: *mut xdebug_var_export_options,
    mut context_id: ::core::ffi::c_long,
    mut depth: ::core::ffi::c_long,
    mut func: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut xdebug_hash_element,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
) -> ::core::ffi::c_int {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut var_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if context_id == 1 as ::core::ffi::c_long {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        xdebug_lib_set_active_symbol_table(&raw mut executor_globals.symbol_table);
        xdebug_lib_set_active_data(::core::ptr::null_mut::<zend_execute_data>());
        let mut __ht: *const HashTable = &raw mut executor_globals.symbol_table;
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
        let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size) as isize) as *mut zval;
        let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
        while _count > 0 as uint32_t {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
            {
                key = __key;
                if !key.is_null() {
                    let mut fresh0: xdebug_str = xdebug_str {
                        l: (strlen
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_char,
                            ) -> size_t)(
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                        ),
                        a: (strlen
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_char,
                            ) -> size_t)(&raw mut (*key).val as *mut ::core::ffi::c_char)
                            .wrapping_add(1 as size_t),
                        d: &raw mut (*key).val as *mut ::core::ffi::c_char,
                        rc: 0,
                        is_static: false,
                    };
                    add_variable_node(
                        node,
                        &raw mut fresh0,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                        options,
                    );
                }
            }
            _count = _count.wrapping_sub(1);
        }
        xdebug_lib_set_active_symbol_table(::core::ptr::null_mut::<HashTable>());
        return 0 as ::core::ffi::c_int;
    }
    if context_id == 2 as ::core::ffi::c_long {
        let mut val: *mut zend_constant = ::core::ptr::null_mut::<zend_constant>();
        let mut const_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut __ht_0: *const HashTable = executor_globals.zend_constants;
        let mut __h_0: zend_ulong = 0;
        let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx_0: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
        while _count_0 > 0 as uint32_t {
            let mut _z_0: *mut zval = __z_0;
            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z_0 = __z_0.offset(1);
                __h_0 = _idx_0 as zend_ulong;
                _idx_0 = _idx_0.wrapping_add(1);
            } else {
                let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
                __z_0 = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val
                    as *mut zval;
                __h_0 = (*_p_0).h;
                __key_0 = (*_p_0).key as *mut zend_string;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((zval_get_type(_z_0) as ::core::ffi::c_int == 0 as ::core::ffi::c_int))
            {
                const_name = __key_0;
                val = (*_z_0).value.ptr as *mut zend_constant;
                let mut tmp_name: *mut xdebug_str = ::core::ptr::null_mut::<
                    xdebug_str,
                >();
                if !((*val).value.u2.constant_flags >> 8 as ::core::ffi::c_int
                    != PHP_USER_CONSTANT as uint32_t)
                {
                    tmp_name = xdebug_str_create(
                        &raw mut (*const_name).val as *mut ::core::ffi::c_char,
                        (*const_name).len,
                    );
                    add_constant_node(node, tmp_name, &raw mut (*val).value, options);
                    xdebug_str_free(tmp_name);
                }
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
        return 0 as ::core::ffi::c_int;
    }
    if xdebug_globals.globals.debugger.context.breakpoint_include_return_value != 0
        && !xdebug_globals.globals.debugger.current_return_value.is_null()
        && depth == 0 as ::core::ffi::c_long
    {
        let mut tmp_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut name: *mut xdebug_str = xdebug_str_create_from_char(
            b"$__RETURN_VALUE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        tmp_node = xdebug_get_zval_value_xml_node_ex(
            name,
            xdebug_globals.globals.debugger.current_return_value,
            XDEBUG_VAR_TYPE_NORMAL,
            options,
        );
        let mut orig_value: *mut xdebug_str = xdebug_xml_get_attribute_value(
            tmp_node,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !orig_value.is_null() {
            xdebug_str_addc(orig_value, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(
                orig_value,
                b"readonly return_value virtual\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        } else {
            let mut ta: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = b"readonly return_value virtual\0"
                as *const u8 as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                tmp_node,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_xml_add_child(node, tmp_node);
        xdebug_str_free(name);
        return 0 as ::core::ffi::c_int;
    }
    if (*(*executor_globals.current_execute_data).func).type_0 as ::core::ffi::c_int
        != ZEND_INTERNAL_FUNCTION
        && (*(*executor_globals.current_execute_data).opline).opcode
            as ::core::ffi::c_int == ZEND_EXT_STMT
        && ((*(*executor_globals.current_execute_data).opline).op1_type
            as ::core::ffi::c_int == IS_VAR
            || (*(*executor_globals.current_execute_data).opline).op1_type
                as ::core::ffi::c_int == IS_TMP_VAR)
    {
        let mut tmp_node_0: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut name_0: *mut xdebug_str = xdebug_str_create_from_char(
            b"$__INTERMEDIATE_VALUE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        tmp_node_0 = xdebug_get_zval_value_xml_node_ex(
            name_0,
            (executor_globals.current_execute_data as *mut ::core::ffi::c_char)
                .offset(
                    (*(*executor_globals.current_execute_data).opline).op1.var
                        as ::core::ffi::c_int as isize,
                ) as *mut zval,
            XDEBUG_VAR_TYPE_NORMAL,
            options,
        );
        let mut orig_value_0: *mut xdebug_str = xdebug_xml_get_attribute_value(
            tmp_node_0,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !orig_value_0.is_null() {
            xdebug_str_addc(orig_value_0, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(
                orig_value_0,
                b"readonly intermediate_value virtual\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        } else {
            let mut ta_0: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = b"readonly intermediate_value virtual\0"
                as *const u8 as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                tmp_node_0,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_xml_add_child(node, tmp_node_0);
        xdebug_str_free(name_0);
    }
    if xdebug_globals.globals.debugger.context.virtual_exception_value != 0
        && !executor_globals.exception.is_null() && depth == 0 as ::core::ffi::c_long
    {
        let mut tmp_node_1: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut name_1: *mut xdebug_str = xdebug_str_create_from_char(
            b"$__EXCEPTION\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        let mut val_0: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut __z_1: *mut zval = &raw mut val_0;
        (*__z_1).value.obj = executor_globals.exception as *mut zend_object;
        (*__z_1).u1.type_info = IS_OBJECT_EX as uint32_t;
        tmp_node_1 = xdebug_get_zval_value_xml_node_ex(
            name_1,
            &raw mut val_0,
            XDEBUG_VAR_TYPE_NORMAL,
            options,
        );
        let mut orig_value_1: *mut xdebug_str = xdebug_xml_get_attribute_value(
            tmp_node_1,
            b"facet\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !orig_value_1.is_null() {
            xdebug_str_addc(orig_value_1, ' ' as i32 as ::core::ffi::c_char);
            xdebug_str_add(
                orig_value_1,
                b"readonly virtual\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
        } else {
            let mut ta_1: *const ::core::ffi::c_char = b"facet\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = b"readonly virtual\0" as *const u8
                as *const ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                tmp_node_1,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        xdebug_xml_add_child(node, tmp_node_1);
        xdebug_str_free(name_1);
    }
    fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    if !fse.is_null() {
        let mut old_fse: *mut function_stack_entry = xdebug_get_stack_frame(
            (depth - 1 as ::core::ffi::c_long) as ::core::ffi::c_int,
        );
        let mut must_add_this: bool = true_0 != 0;
        if depth > 0 as ::core::ffi::c_long {
            xdebug_lib_set_active_data((*old_fse).execute_data);
        } else {
            xdebug_lib_set_active_data(
                executor_globals.current_execute_data as *mut zend_execute_data,
            );
        }
        xdebug_lib_set_active_symbol_table((*fse).symbol_table);
        xdebug_lib_register_compiled_variables(fse);
        if !(*fse).declared_vars.is_null() {
            let mut tmp_hash: *mut xdebug_hash = ::core::ptr::null_mut::<xdebug_hash>();
            tmp_hash = xdebug_declared_var_hash_from_llist((*fse).declared_vars);
            if xdebug_lib_has_active_symbol_table() != 0 {
                zend_hash_apply_with_arguments(
                    xdebug_lib_get_active_symbol_table(),
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(
                                *mut zval,
                                ::core::ffi::c_int,
                                ::core::ffi::VaList,
                                *mut zend_hash_key,
                            ) -> ::core::ffi::c_int,
                        >,
                        apply_func_args_t,
                    >(
                        Some(
                            xdebug_add_filtered_symboltable_var
                                as unsafe extern "C" fn(
                                    *mut zval,
                                    ::core::ffi::c_int,
                                    ::core::ffi::VaList,
                                    *mut zend_hash_key,
                                ) -> ::core::ffi::c_int,
                        ),
                    ),
                    1 as ::core::ffi::c_int,
                    tmp_hash,
                );
            }
            xdebug_hash_apply_with_argument(
                tmp_hash,
                node as *mut ::core::ffi::c_void,
                func,
                options as *mut ::core::ffi::c_void,
            );
            if xdebug_hash_extended_find(
                tmp_hash,
                b"this\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_uint,
                0 as ::core::ffi::c_ulong,
                &raw mut var_name as *mut ::core::ffi::c_void
                    as *mut *mut ::core::ffi::c_void,
            ) != 0
            {
                must_add_this = false_0 != 0;
            }
            xdebug_hash_destroy(tmp_hash);
        }
        if must_add_this {
            let mut fresh1: xdebug_str = xdebug_str {
                l: (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)(b"this\0" as *const u8 as *const ::core::ffi::c_char),
                a: (strlen
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_char,
                    ) -> size_t)(b"this\0" as *const u8 as *const ::core::ffi::c_char)
                    .wrapping_add(1 as size_t),
                d: b"this\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                rc: 0,
                is_static: false,
            };
            add_variable_node(
                node,
                &raw mut fresh1,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                options,
            );
        }
        if (*fse).function.type_0 == XFUNC_STATIC_MEMBER {
            let mut ce: *mut zend_class_entry = zend_fetch_class(
                (*fse).function.object_class,
                ZEND_FETCH_CLASS_DEFAULT as uint32_t,
            );
            if (*ce).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_CLASS
                || php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
            {
                zend_class_init_statics(ce);
            }
            xdebug_var_xml_attach_static_vars(node, options, ce);
        }
        xdebug_lib_set_active_data(::core::ptr::null_mut::<zend_execute_data>());
        xdebug_lib_set_active_symbol_table(::core::ptr::null_mut::<HashTable>());
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_dbgp_handle_stack_depth(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut ta: *const ::core::ffi::c_char = b"depth\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (*xdebug_globals.globals.base.stack).count,
    );
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_stack_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut stackframe: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    let mut depth: ::core::ffi::c_long = 0;
    if !if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        depth = strtol(
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        );
        if depth >= 0 as ::core::ffi::c_long
            && depth < (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_long
        {
            stackframe = return_stackframe(depth as ::core::ffi::c_int);
            xdebug_xml_add_child(*retval, stackframe);
        } else {
            let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error, message);
            xdebug_xml_add_child(*retval, error);
            return;
        }
    } else {
        let mut fse: *mut function_stack_entry = xdebug_vector_element_get(
            xdebug_globals.globals.base.stack,
            (*xdebug_globals.globals.base.stack).count.wrapping_sub(1 as size_t),
        ) as *mut function_stack_entry;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while (i as size_t) < (*xdebug_globals.globals.base.stack).count {
            stackframe = return_stackframe(i);
            xdebug_xml_add_child(*retval, stackframe);
            i += 1;
            fse = fse.offset(-1);
        }
    };
}
unsafe extern "C" fn xdebug_dbgp_handle_status(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
        .globals
        .debugger
        .status as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
        .globals
        .debugger
        .reason as usize];
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_context_names(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut child: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    child = xdebug_xml_node_init_ex(
        b"context\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"Locals\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"id\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"0\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(*retval, child);
    child = xdebug_xml_node_init_ex(
        b"context\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"Superglobals\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_2: *const ::core::ffi::c_char = b"id\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_2: *const ::core::ffi::c_char = b"1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_2,
        strlen(ta_2),
        tv_2,
        strlen(tv_2),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(*retval, child);
    child = xdebug_xml_node_init_ex(
        b"context\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_3: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_3: *const ::core::ffi::c_char = b"User defined constants\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_3,
        strlen(ta_3),
        tv_3,
        strlen(tv_3),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_4: *const ::core::ffi::c_char = b"id\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_4: *const ::core::ffi::c_char = b"2\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_4,
        strlen(ta_4),
        tv_4,
        strlen(tv_4),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(*retval, child);
}
unsafe extern "C" fn xdebug_dbgp_handle_context_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut res: ::core::ffi::c_int = 0;
    let mut context_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut options: *mut xdebug_var_export_options = (*context).options
        as *mut xdebug_var_export_options;
    if !if 'c' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('c' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        context_id = atol(
            if 'c' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('c' as i32 - 'a' as i32) as usize]).d
            },
        ) as ::core::ffi::c_int;
    }
    if !if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        depth = atol(
            if 'd' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
            },
        ) as ::core::ffi::c_int;
    }
    (*(*options).runtime.offset(0 as ::core::ffi::c_int as isize)).page = 0
        as ::core::ffi::c_int;
    res = attach_context_vars(
        *retval,
        options,
        context_id as ::core::ffi::c_long,
        depth as ::core::ffi::c_long,
        Some(
            attach_declared_var_with_contents
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    match res {
        1 => {
            let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
                .globals
                .debugger
                .status as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
                .globals
                .debugger
                .reason as usize];
            xdebug_xml_add_attribute_exl(
                *retval,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                301 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message,
                strdup(error_message_from_code(301 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error, message);
            xdebug_xml_add_child(*retval, error);
            return;
        }
        _ => {}
    }
    let mut ta_2: *const ::core::ffi::c_char = b"context\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_2: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        context_id,
    );
    xdebug_xml_add_attribute_exl(
        *retval,
        ta_2,
        strlen(ta_2),
        tv_2,
        strlen(tv_2),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn xdebug_dbgp_handle_xcmd_profiler_name_get(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut filename: *mut ::core::ffi::c_char = xdebug_get_profiler_filename();
    if filename.is_null() {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            800 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(800 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    xdebug_xml_add_text(*retval, strdup(filename));
}
unsafe extern "C" fn xdebug_dbgp_handle_xcmd_get_executable_lines(
    mut retval: *mut *mut xdebug_xml_node,
    mut context: *mut xdebug_con,
    mut args: *mut xdebug_dbgp_arg,
) {
    let mut fse: *mut function_stack_entry = ::core::ptr::null_mut::<
        function_stack_entry,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut depth: ::core::ffi::c_long = 0;
    let mut lines: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut line: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    if if 'd' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('d' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        let mut error: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            3 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message,
            strdup(error_message_from_code(3 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error, message);
        xdebug_xml_add_child(*retval, error);
        return;
    }
    depth = strtol(
        if 'd' as i32 == '-' as i32 {
            (*(*args).value[26 as ::core::ffi::c_int as usize]).d
        } else {
            (*(*args).value[('d' as i32 - 'a' as i32) as usize]).d
        },
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    );
    if depth >= 0 as ::core::ffi::c_long
        && depth < (*xdebug_globals.globals.base.stack).count as ::core::ffi::c_long
    {
        fse = xdebug_get_stack_frame(depth as ::core::ffi::c_int);
    } else {
        let mut error_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            *retval,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            301 as ::core::ffi::c_int,
        );
        xdebug_xml_add_attribute_exl(
            error_0,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(
            message_0,
            strdup(error_message_from_code(301 as ::core::ffi::c_int)),
        );
        xdebug_xml_add_child(error_0, message_0);
        xdebug_xml_add_child(*retval, error_0);
        return;
    }
    lines = xdebug_xml_node_init_ex(
        b"xdebug:lines\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as uint32_t) < (*(*fse).op_array).last {
        if (*(*(*fse).op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int
            == ZEND_EXT_STMT
        {
            line = xdebug_xml_node_init_ex(
                b"xdebug:line\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                (*(*(*fse).op_array).opcodes.offset(i as isize)).lineno,
            );
            xdebug_xml_add_attribute_exl(
                line,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            xdebug_xml_add_child(lines, line);
        }
        i = i.wrapping_add(1);
    }
    xdebug_xml_add_child(*retval, lines);
}
unsafe extern "C" fn xdebug_dbgp_parse_option(
    mut context: *mut xdebug_con,
    mut line: *mut ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut retval: *mut xdebug_xml_node,
) -> ::core::ffi::c_int {
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut res: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut args: *mut xdebug_dbgp_arg = ::core::ptr::null_mut::<xdebug_dbgp_arg>();
    let mut command: *mut xdebug_dbgp_cmd = ::core::ptr::null_mut::<xdebug_dbgp_cmd>();
    let mut error: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        5 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"<- %s\0" as *const u8 as *const ::core::ffi::c_char,
        line,
    );
    res = xdebug_cmd_parse(line, &raw mut cmd, &raw mut args);
    if !cmd.is_null() {
        let mut ta: *const ::core::ffi::c_char = b"command\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = strdup(cmd);
        xdebug_xml_add_attribute_exl(
            retval,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if if 'i' as i32 == '-' as i32 {
        (*args).value[26 as ::core::ffi::c_int as usize]
    } else {
        (*args).value[('i' as i32 - 'a' as i32) as usize]
    }
        .is_null()
    {
        res = XDEBUG_ERROR_INVALID_ARGS;
    } else {
        let mut ta_0: *const ::core::ffi::c_char = b"transaction_id\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = strdup(
            if 'i' as i32 == '-' as i32 {
                (*(*args).value[26 as ::core::ffi::c_int as usize]).d
            } else {
                (*(*args).value[('i' as i32 - 'a' as i32) as usize]).d
            },
        );
        xdebug_xml_add_attribute_exl(
            retval,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if res != XDEBUG_ERROR_OK {
        error = xdebug_xml_node_init_ex(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta_1: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_sprintf(
            b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
            res,
        );
        xdebug_xml_add_attribute_exl(
            error,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        xdebug_xml_add_child(retval, error);
        let mut message: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        xdebug_xml_add_text(message, strdup(error_message_from_code(res)));
        xdebug_xml_add_child(error, message);
    } else {
        command = lookup_cmd(cmd);
        if !command.is_null() {
            if (*command).cont != 0 {
                xdebug_globals.globals.debugger.status = DBGP_STATUS_RUNNING;
                xdebug_globals.globals.debugger.reason = DBGP_REASON_OK;
            }
            xdebug_globals.globals.debugger.lastcmd = (*command).name;
            if !xdebug_globals.globals.debugger.lasttransid.is_null() {
                free(
                    xdebug_globals.globals.debugger.lasttransid
                        as *mut ::core::ffi::c_void,
                );
            }
            xdebug_globals.globals.debugger.lasttransid = strdup(
                if 'i' as i32 == '-' as i32 {
                    (*(*args).value[26 as ::core::ffi::c_int as usize]).d
                } else {
                    (*(*args).value[('i' as i32 - 'a' as i32) as usize]).d
                },
            );
            if xdebug_globals.globals.debugger.status != DBGP_STATUS_STOPPING
                || xdebug_globals.globals.debugger.status == DBGP_STATUS_STOPPING
                    && php_zend_type_core::flags_any_set((*command).flags, XDEBUG_DBGP_POST_MORTEM)
            {
                (*command)
                    .handler
                    .expect("non-null function pointer")(&raw mut retval, context, args);
                ret = (*command).cont;
            } else {
                error = xdebug_xml_node_init_ex(
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                let mut ta_2: *const ::core::ffi::c_char = b"code\0" as *const u8
                    as *const ::core::ffi::c_char;
                let mut tv_2: *const ::core::ffi::c_char = xdebug_sprintf(
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as ::core::ffi::c_int,
                );
                xdebug_xml_add_attribute_exl(
                    error,
                    ta_2,
                    strlen(ta_2),
                    tv_2,
                    strlen(tv_2),
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                let mut message_0: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                    b"message\0" as *const u8 as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                );
                xdebug_xml_add_text(
                    message_0,
                    strdup(error_message_from_code(5 as ::core::ffi::c_int)),
                );
                xdebug_xml_add_child(error, message_0);
                xdebug_xml_add_child(retval, error);
                ret = -(1 as ::core::ffi::c_int);
            }
        } else {
            error = xdebug_xml_node_init_ex(
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"code\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_int,
            );
            xdebug_xml_add_attribute_exl(
                error,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut message_1: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
                b"message\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            xdebug_xml_add_text(
                message_1,
                strdup(error_message_from_code(4 as ::core::ffi::c_int)),
            );
            xdebug_xml_add_child(error, message_1);
            xdebug_xml_add_child(retval, error);
            ret = -(1 as ::core::ffi::c_int);
        }
    }
    free(cmd as *mut ::core::ffi::c_void);
    xdebug_cmd_arg_dtor(args);
    return ret;
}
pub const DBGP_READ_BUFFER_SIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const DBGP_MAX_PACKET_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const FD_RL_FILE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FD_RL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn xdebug_fd_read_line_delim(
    mut socketfd: ::core::ffi::c_int,
    mut context: *mut fd_buf,
    mut type_0: ::core::ffi::c_int,
    mut delim: ::core::ffi::c_uchar,
    mut length: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut newl: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nbufsize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tmp_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buffer: [::core::ffi::c_char; 129] = [0; 129];
    if (*context).buffer.is_null() {
        (*context).buffer = calloc(1 as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
        (*context).buffer_size = 0 as ::core::ffi::c_int;
    }
    while (*context).buffer_size < 1 as ::core::ffi::c_int
        || *(*context)
            .buffer
            .offset(((*context).buffer_size - 1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_int != delim as ::core::ffi::c_int
    {
        ptr = (*context).buffer.offset((*context).buffer_size as isize);
        if type_0 == FD_RL_FILE {
            newl = read(
                socketfd,
                &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                DBGP_READ_BUFFER_SIZE as size_t,
            ) as ::core::ffi::c_int;
        } else {
            newl = recv(
                socketfd,
                &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                DBGP_READ_BUFFER_SIZE as size_t,
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        }
        if newl > 0 as ::core::ffi::c_int {
            let mut new_buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            if (*context).buffer_size + newl + 1 as ::core::ffi::c_int
                > DBGP_MAX_PACKET_SIZE
            {
                free((*context).buffer as *mut ::core::ffi::c_void);
                (*context).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*context).buffer_size = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            new_buffer = realloc(
                (*context).buffer as *mut ::core::ffi::c_void,
                ((*context).buffer_size + newl + 1 as ::core::ffi::c_int) as size_t,
            ) as *mut ::core::ffi::c_char;
            if new_buffer.is_null() {
                free((*context).buffer as *mut ::core::ffi::c_void);
                (*context).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*context).buffer_size = 0 as ::core::ffi::c_int;
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            (*context).buffer = new_buffer;
            memcpy(
                (*context).buffer.offset((*context).buffer_size as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut buffer as *mut ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                newl as size_t,
            );
            (*context).buffer_size += newl;
            *(*context).buffer.offset((*context).buffer_size as isize) = '\0' as i32
                as ::core::ffi::c_char;
        } else {
            if newl == -(1 as ::core::ffi::c_int) && *__errno_location() == EINTR {
                continue;
            }
            free((*context).buffer as *mut ::core::ffi::c_void);
            (*context).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*context).buffer_size = 0 as ::core::ffi::c_int;
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    ptr = memchr(
        (*context).buffer as *const ::core::ffi::c_void,
        delim as ::core::ffi::c_int,
        (*context).buffer_size as size_t,
    ) as *mut ::core::ffi::c_char;
    size = ptr.offset_from((*context).buffer) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    tmp = malloc((size + 1 as ::core::ffi::c_int) as size_t) as *mut ::core::ffi::c_char;
    *tmp.offset(size as isize) = '\0' as i32 as ::core::ffi::c_char;
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        (*context).buffer as *const ::core::ffi::c_void,
        size as size_t,
    );
    nbufsize = (*context).buffer_size - size - 1 as ::core::ffi::c_int;
    if nbufsize > 0 as ::core::ffi::c_int {
        tmp_buf = malloc((nbufsize + 1 as ::core::ffi::c_int) as size_t)
            as *mut ::core::ffi::c_char;
        memcpy(
            tmp_buf as *mut ::core::ffi::c_void,
            ptr.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            nbufsize as size_t,
        );
        *tmp_buf.offset(nbufsize as isize) = 0 as ::core::ffi::c_char;
    }
    free((*context).buffer as *mut ::core::ffi::c_void);
    (*context).buffer = tmp_buf;
    (*context).buffer_size = (*context).buffer_size - (size + 1 as ::core::ffi::c_int);
    if !length.is_null() {
        *length = size;
    }
    return tmp;
}
unsafe extern "C" fn xdebug_dbgp_cmdloop(
    mut context: *mut xdebug_con,
    mut bail: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut option: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut length: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    loop {
        length = 0 as ::core::ffi::c_int;
        option = xdebug_fd_read_line_delim(
            (*context).socket,
            (*context).buffer,
            FD_RL_SOCKET,
            '\0' as i32 as ::core::ffi::c_uchar,
            &raw mut length,
        );
        if option.is_null() {
            xdebug_mark_debug_connection_not_active();
            return 0 as ::core::ffi::c_int;
        }
        response = xdebug_xml_node_init_ex(
            b"response\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0"
            as *const u8 as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            response,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
            as *const u8 as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            response,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        ret = xdebug_dbgp_parse_option(
            context,
            option,
            0 as ::core::ffi::c_int,
            response,
        );
        if ret != 1 as ::core::ffi::c_int {
            send_message(context, response);
        }
        xdebug_xml_node_dtor(response);
        free(option as *mut ::core::ffi::c_void);
        if !(0 as ::core::ffi::c_int == ret) {
            break;
        }
    }
    if bail != 0 && xdebug_globals.globals.debugger.status == DBGP_STATUS_STOPPED {
        _zend_bailout(
            b"/home/hatch/workspace/php-rust/tmp/r607/build/src/debugger/handler_dbgp.c\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            2569 as uint32_t,
        );
    }
    return ret;
}
unsafe extern "C" fn xdebug_compare_brk_info(
    mut le1: *const ::core::ffi::c_void,
    mut le2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut a: *mut xdebug_brk_info = (**(le1 as *mut *mut xdebug_llist_element)).ptr
        as *mut xdebug_brk_info;
    let mut b: *mut xdebug_brk_info = (**(le2 as *mut *mut xdebug_llist_element)).ptr
        as *mut xdebug_brk_info;
    return ((*a).id > (*b).id) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_init(
    mut context: *mut xdebug_con,
    mut mode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut child: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut i: ::core::ffi::c_int = 0;
    if mode == XDEBUG_REQ {
        xdebug_globals.globals.debugger.status = DBGP_STATUS_STARTING;
        xdebug_globals.globals.debugger.reason = DBGP_REASON_OK;
    } else if mode == XDEBUG_JIT {
        xdebug_globals.globals.debugger.status = DBGP_STATUS_BREAK;
        xdebug_globals.globals.debugger.reason = DBGP_REASON_ERROR;
    }
    xdebug_globals.globals.debugger.lastcmd = ::core::ptr::null::<::core::ffi::c_char>();
    xdebug_globals.globals.debugger.lasttransid = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    response = xdebug_xml_node_init_ex(
        b"init\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    child = xdebug_xml_node_init_ex(
        b"engine\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"version\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"3.5.4-dev\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        child,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(child, strdup(XDEBUG_NAME.as_ptr()));
    xdebug_xml_add_child(response, child);
    child = xdebug_xml_node_init_ex(
        b"author\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(child, strdup(XDEBUG_AUTHOR.as_ptr()));
    xdebug_xml_add_child(response, child);
    child = xdebug_xml_node_init_ex(
        b"url\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(child, strdup(XDEBUG_URL.as_ptr()));
    xdebug_xml_add_child(response, child);
    child = xdebug_xml_node_init_ex(
        b"copyright\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(child, strdup(XDEBUG_COPYRIGHT.as_ptr()));
    xdebug_xml_add_child(response, child);
    if zend_string_equals_cstr(
        (*context).program_name,
        b"-\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            (*context).program_name,
            b"Command line code\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        let mut ta_2: *const ::core::ffi::c_char = b"fileuri\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = strdup(
            b"dbgp://stdin\0" as *const u8 as *const ::core::ffi::c_char,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    } else {
        let mut local_path: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
        let mut local_line: size_t = 0;
        let mut must_free_path: bool = false_0 != 0;
        xdebug_debugger_map_remote_to_local(
            (*context).program_name,
            1 as ::core::ffi::c_int,
            &raw mut local_path,
            &raw mut local_line,
            &raw mut must_free_path,
        );
        let mut ta_3: *const ::core::ffi::c_char = b"fileuri\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
            local_path,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        if must_free_path {
            xdebug_str_free(local_path);
        }
    }
    let mut ta_4: *const ::core::ffi::c_char = b"language\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_4: *const ::core::ffi::c_char = b"PHP\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_4,
        strlen(ta_4),
        tv_4,
        strlen(tv_4),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_5: *const ::core::ffi::c_char = b"xdebug:language_version\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_5: *const ::core::ffi::c_char = xdebug_globals
        .globals
        .base
        .php_version_run_time;
    xdebug_xml_add_attribute_exl(
        response,
        ta_5,
        strlen(ta_5),
        tv_5,
        strlen(tv_5),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_6: *const ::core::ffi::c_char = b"protocol_version\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_6: *const ::core::ffi::c_char = b"1.0\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_6,
        strlen(ta_6),
        tv_6,
        strlen(tv_6),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_7: *const ::core::ffi::c_char = b"appid\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_7: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        xdebug_get_pid(),
    );
    xdebug_xml_add_attribute_exl(
        response,
        ta_7,
        strlen(ta_7),
        tv_7,
        strlen(tv_7),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    if !getenv(b"DBGP_COOKIE\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        let mut ta_8: *const ::core::ffi::c_char = b"session\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = strdup(
            getenv(b"DBGP_COOKIE\0" as *const u8 as *const ::core::ffi::c_char),
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if xdebug_globals.globals.debugger.context.host_type == XDEBUG_CLOUD
        && !xdebug_globals.settings.debugger.cloud_id.is_null()
        && *xdebug_globals.settings.debugger.cloud_id as ::core::ffi::c_int != 0
    {
        let mut ta_9: *const ::core::ffi::c_char = b"xdebug:userid\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_9: *const ::core::ffi::c_char = strdup(
            xdebug_globals.settings.debugger.cloud_id,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_9,
            strlen(ta_9),
            tv_9,
            strlen(tv_9),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if xdebug_globals.globals.debugger.context.host_type
        == XDEBUG_CLOUD_FROM_TRIGGER_VALUE
        && !xdebug_globals.globals.debugger.ide_key.is_null()
        && *xdebug_globals.globals.debugger.ide_key as ::core::ffi::c_int != 0
    {
        let mut ta_10: *const ::core::ffi::c_char = b"xdebug:userid\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_10: *const ::core::ffi::c_char = strdup(
            xdebug_globals.globals.debugger.ide_key,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_10,
            strlen(ta_10),
            tv_10,
            strlen(tv_10),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if xdebug_globals.globals.debugger.context.host_type == XDEBUG_NORMAL
        && !xdebug_globals.globals.debugger.ide_key.is_null()
        && *xdebug_globals.globals.debugger.ide_key as ::core::ffi::c_int != 0
    {
        let mut ta_11: *const ::core::ffi::c_char = b"idekey\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_11: *const ::core::ffi::c_char = strdup(
            xdebug_globals.globals.debugger.ide_key,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_11,
            strlen(ta_11),
            tv_11,
            strlen(tv_11),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !xdebug_globals.globals.base.control_socket_path.is_null() {
        let mut ta_12: *const ::core::ffi::c_char = b"xdebug:ctrl_socket\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_12: *const ::core::ffi::c_char = strdup(
            xdebug_globals.globals.base.control_socket_path,
        );
        xdebug_xml_add_attribute_exl(
            response,
            ta_12,
            strlen(ta_12),
            tv_12,
            strlen(tv_12),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    (*context).buffer = malloc(::core::mem::size_of::<fd_buf>() as size_t)
        as *mut fd_buf;
    (*(*context).buffer).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*(*context).buffer).buffer_size = 0 as ::core::ffi::c_int;
    send_message_ex(context, response, DBGP_STATUS_STARTING);
    xdebug_xml_node_dtor(response);
    (*context).options = malloc(
        ::core::mem::size_of::<xdebug_var_export_options>() as size_t,
    );
    options = (*context).options as *mut xdebug_var_export_options;
    (*options).max_children = 32 as ::core::ffi::c_int;
    (*options).max_data = 1024 as ::core::ffi::c_int;
    (*options).max_depth = 1 as ::core::ffi::c_int;
    (*options).show_hidden = 0 as ::core::ffi::c_int;
    (*options).extended_properties = 0 as ::core::ffi::c_int;
    (*options).encode_as_extended_property = 0 as ::core::ffi::c_int;
    (*options).runtime = malloc(
        (((*options).max_depth + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<xdebug_var_runtime_page>() as size_t),
    ) as *mut xdebug_var_runtime_page;
    i = 0 as ::core::ffi::c_int;
    while i < (*options).max_depth {
        (*(*options).runtime.offset(i as isize)).page = 0 as ::core::ffi::c_int;
        (*(*options).runtime.offset(i as isize)).current_element_nr = 0
            as ::core::ffi::c_int;
        i += 1;
    }
    (*context).breakpoint_list = xdebug_hash_alloc_with_sort(
        64 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_brk_admin) -> ()>,
            xdebug_hash_dtor_t,
        >(
            Some(
                xdebug_hash_admin_dtor
                    as unsafe extern "C" fn(*mut xdebug_brk_admin) -> (),
            ),
        ),
        Some(
            xdebug_compare_brk_info
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    (*context).function_breakpoints = xdebug_hash_alloc(
        64 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_brk_info) -> ()>,
            xdebug_hash_dtor_t,
        >(Some(xdebug_hash_brk_dtor as unsafe extern "C" fn(*mut xdebug_brk_info) -> ())),
    );
    (*context).exception_breakpoints = xdebug_hash_alloc(
        64 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_brk_info) -> ()>,
            xdebug_hash_dtor_t,
        >(Some(xdebug_hash_brk_dtor as unsafe extern "C" fn(*mut xdebug_brk_info) -> ())),
    );
    (*context).line_breakpoints = xdebug_llist_alloc(
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_brk_info,
                ) -> (),
            >,
            xdebug_llist_dtor,
        >(
            Some(
                xdebug_llist_brk_dtor
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut xdebug_brk_info,
                    ) -> (),
            ),
        ),
    );
    (*context).eval_id_lookup = xdebug_hash_alloc(
        64 as ::core::ffi::c_int,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut xdebug_eval_info) -> ()>,
            xdebug_hash_dtor_t,
        >(
            Some(
                xdebug_hash_eval_info_dtor
                    as unsafe extern "C" fn(*mut xdebug_eval_info) -> (),
            ),
        ),
    );
    (*context).eval_id_sequence = 0 as ::core::ffi::c_int;
    (*context).send_notifications = 0 as ::core::ffi::c_int;
    (*context).inhibit_notifications = 0 as ::core::ffi::c_int;
    (*context).resolved_breakpoints = 0 as ::core::ffi::c_int;
    (*context).breakpoint_details = 0 as ::core::ffi::c_int;
    (*context).breakpoint_include_return_value = 0 as ::core::ffi::c_int;
    (*context).virtual_exception_value = 0 as ::core::ffi::c_int;
    xdebug_mark_debug_connection_active();
    xdebug_dbgp_cmdloop(context, XDEBUG_CMDLOOP_BAIL);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_deinit(
    mut context: *mut xdebug_con,
) -> ::core::ffi::c_int {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    let mut detaching: ::core::ffi::c_int = (xdebug_globals.globals.debugger.status
        == DBGP_STATUS_DETACHED) as ::core::ffi::c_int;
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        xdebug_globals.globals.debugger.status = DBGP_STATUS_STOPPING;
        xdebug_globals.globals.debugger.reason = DBGP_REASON_OK;
        response = xdebug_xml_node_init_ex(
            b"response\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0"
            as *const u8 as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            response,
            ta,
            strlen(ta),
            tv,
            strlen(tv),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
            as *const u8 as *const ::core::ffi::c_char;
        xdebug_xml_add_attribute_exl(
            response,
            ta_0,
            strlen(ta_0),
            tv_0,
            strlen(tv_0),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        if !xdebug_globals.globals.debugger.lastcmd.is_null()
            && !xdebug_globals.globals.debugger.lasttransid.is_null()
        {
            let mut ta_1: *const ::core::ffi::c_char = b"command\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_globals
                .globals
                .debugger
                .lastcmd;
            xdebug_xml_add_attribute_exl(
                response,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"transaction_id\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_globals
                .globals
                .debugger
                .lasttransid;
            xdebug_xml_add_attribute_exl(
                response,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
        let mut ta_3: *const ::core::ffi::c_char = b"status\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
            .globals
            .debugger
            .status as usize];
        xdebug_xml_add_attribute_exl(
            response,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_4: *const ::core::ffi::c_char = b"reason\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
            .globals
            .debugger
            .reason as usize];
        xdebug_xml_add_attribute_exl(
            response,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        send_message(context, response);
        xdebug_xml_node_dtor(response);
        if detaching == 0 {
            xdebug_dbgp_cmdloop(context, XDEBUG_CMDLOOP_NONBAIL);
        }
    }
    if xdebug_globals.globals.debugger.remote_connection_enabled {
        options = (*context).options as *mut xdebug_var_export_options;
        free((*options).runtime as *mut ::core::ffi::c_void);
        free((*context).options);
        xdebug_hash_destroy((*context).function_breakpoints);
        xdebug_hash_destroy((*context).exception_breakpoints);
        xdebug_hash_destroy((*context).eval_id_lookup);
        xdebug_llist_destroy((*context).line_breakpoints, NULL_1);
        xdebug_hash_destroy((*context).breakpoint_list);
        free((*context).buffer as *mut ::core::ffi::c_void);
        (*context).buffer = ::core::ptr::null_mut::<fd_buf>();
    }
    if !xdebug_globals.globals.debugger.lasttransid.is_null() {
        free(xdebug_globals.globals.debugger.lasttransid as *mut ::core::ffi::c_void);
        xdebug_globals.globals.debugger.lasttransid = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    xdebug_mark_debug_connection_not_active();
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_error(
    mut context: *mut xdebug_con,
    mut type_0: ::core::ffi::c_int,
    mut exception_type: *mut ::core::ffi::c_char,
    mut message: *mut ::core::ffi::c_char,
    mut location: *const ::core::ffi::c_char,
    line: ::core::ffi::c_uint,
    mut stack: *mut xdebug_vector,
) -> ::core::ffi::c_int {
    let mut errortype: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut error: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    if !exception_type.is_null() {
        errortype = exception_type;
    } else {
        errortype = xdebug_error_type(type_0);
    }
    if !exception_type.is_null() {
        xdebug_globals.globals.debugger.status = DBGP_STATUS_BREAK;
        xdebug_globals.globals.debugger.reason = DBGP_REASON_EXCEPTION;
    } else {
        match type_0 {
            E_CORE_ERROR | E_ERROR | E_COMPILE_ERROR | E_USER_ERROR => {
                xdebug_globals.globals.debugger.status = DBGP_STATUS_STOPPING;
                xdebug_globals.globals.debugger.reason = DBGP_REASON_ABORTED;
            }
            _ => {
                xdebug_globals.globals.debugger.status = DBGP_STATUS_BREAK;
                xdebug_globals.globals.debugger.reason = DBGP_REASON_ERROR;
            }
        }
    }
    response = xdebug_xml_node_init_ex(
        b"response\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if !xdebug_globals.globals.debugger.lastcmd.is_null()
        && !xdebug_globals.globals.debugger.lasttransid.is_null()
    {
        let mut ta_1: *const ::core::ffi::c_char = b"command\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_1: *const ::core::ffi::c_char = xdebug_globals
            .globals
            .debugger
            .lastcmd;
        xdebug_xml_add_attribute_exl(
            response,
            ta_1,
            strlen(ta_1),
            tv_1,
            strlen(tv_1),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_2: *const ::core::ffi::c_char = b"transaction_id\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_2: *const ::core::ffi::c_char = xdebug_globals
            .globals
            .debugger
            .lasttransid;
        xdebug_xml_add_attribute_exl(
            response,
            ta_2,
            strlen(ta_2),
            tv_2,
            strlen(tv_2),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let mut ta_3: *const ::core::ffi::c_char = b"status\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_3: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
        .globals
        .debugger
        .status as usize];
    xdebug_xml_add_attribute_exl(
        response,
        ta_3,
        strlen(ta_3),
        tv_3,
        strlen(tv_3),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_4: *const ::core::ffi::c_char = b"reason\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_4: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
        .globals
        .debugger
        .reason as usize];
    xdebug_xml_add_attribute_exl(
        response,
        ta_4,
        strlen(ta_4),
        tv_4,
        strlen(tv_4),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    error = xdebug_xml_node_init_ex(
        b"error\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_5: *const ::core::ffi::c_char = b"code\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_5: *const ::core::ffi::c_char = xdebug_sprintf(
        b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
        type_0,
    );
    xdebug_xml_add_attribute_exl(
        error,
        ta_5,
        strlen(ta_5),
        tv_5,
        strlen(tv_5),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    let mut ta_6: *const ::core::ffi::c_char = b"exception\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_6: *const ::core::ffi::c_char = strdup(errortype);
    xdebug_xml_add_attribute_exl(
        error,
        ta_6,
        strlen(ta_6),
        tv_6,
        strlen(tv_6),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    xdebug_xml_add_text(error, strdup(message));
    xdebug_xml_add_child(response, error);
    send_message(context, response);
    xdebug_xml_node_dtor(response);
    if exception_type.is_null() {
        free(errortype as *mut ::core::ffi::c_void);
    }
    xdebug_dbgp_cmdloop(context, XDEBUG_CMDLOOP_BAIL);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_break_on_line(
    mut context: *mut xdebug_con,
    mut brk: *mut xdebug_brk_info,
    mut orig_filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut resolved_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Checking whether to break on %s:%d.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char,
        (*brk).resolved_lineno,
    );
    if (*brk).disabled != 0 {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"R: Breakpoint is disabled.\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"I: Current location: %s:%d.\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*orig_filename).val as *mut ::core::ffi::c_char,
        lineno,
    );
    if is_dbgp_url(&raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char) != 0
        && xdebug_debugger_check_evaled_code_zstr(
            orig_filename,
            &raw mut resolved_filename,
        ) as ::core::ffi::c_int != 0
    {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"I: Found eval code for '%s': %s.\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*orig_filename).val as *mut ::core::ffi::c_char,
            &raw mut (*resolved_filename).val as *mut ::core::ffi::c_char,
        );
    } else {
        resolved_filename = zend_string_init(
            &raw mut (*orig_filename).val as *mut ::core::ffi::c_char,
            (*orig_filename).len,
            false_0 != 0,
        ) as *mut zend_string;
    }
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"I: Matching breakpoint '%s:%d' against location '%s:%d'.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char,
        (*brk).resolved_lineno,
        &raw mut (*resolved_filename).val as *mut ::core::ffi::c_char,
        lineno,
    );
    if (*brk).resolved_lineno != lineno {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"R: Line number (%d) doesn't match with breakpoint (%d).\0" as *const u8
                as *const ::core::ffi::c_char,
            lineno,
            (*brk).resolved_lineno,
        );
        zend_string_release(resolved_filename as *mut zend_string);
        return 0 as ::core::ffi::c_int;
    }
    if (*(*brk).filename).len == (*resolved_filename).len
        && zend_binary_strcasecmp(
            &raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char,
            (*(*brk).filename).len,
            &raw mut (*resolved_filename).val as *mut ::core::ffi::c_char,
            (*resolved_filename).len,
        ) == 0
    {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"F: File names match (%s).\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(resolved_filename as *mut zend_string);
        return 1 as ::core::ffi::c_int;
    }
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"R: File names (%s) doesn't match with breakpoint (%s).\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut (*resolved_filename).val as *mut ::core::ffi::c_char,
        &raw mut (*(*brk).filename).val as *mut ::core::ffi::c_char,
    );
    zend_string_release(resolved_filename as *mut zend_string);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_breakpoint(
    mut context: *mut xdebug_con,
    mut stack: *mut xdebug_vector,
    mut filename: *mut xdebug_str,
    mut lineno: ::core::ffi::c_long,
    mut type_0: ::core::ffi::c_int,
    mut exception: *mut ::core::ffi::c_char,
    mut code: *mut ::core::ffi::c_char,
    mut message: *const ::core::ffi::c_char,
    mut brk_info: *mut xdebug_brk_info,
    mut return_value: *mut zval,
) -> ::core::ffi::c_int {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut message_container: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    message_container = xdebug_xml_node_init_ex(
        b"xdebug:message\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    if !filename.is_null() {
        let mut tmp_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if xdebug_debugger_check_evaled_code_xdebug_str(
            filename,
            &raw mut tmp_filename,
        ) {
            let mut ta: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv: *const ::core::ffi::c_char = &raw mut (*tmp_filename).val
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                message_container,
                ta,
                strlen(ta),
                tv,
                strlen(tv),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_0: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_0: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                message_container,
                ta_0,
                strlen(ta_0),
                tv_0,
                strlen(tv_0),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_filename as *mut zend_string);
        } else {
            let mut ta_1: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_1: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
                filename,
            );
            xdebug_xml_add_attribute_exl(
                message_container,
                ta_1,
                strlen(ta_1),
                tv_1,
                strlen(tv_1),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_2: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                message_container,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
        }
    }
    if !exception.is_null() {
        let mut ta_3: *const ::core::ffi::c_char = b"exception\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_3: *const ::core::ffi::c_char = strdup(exception);
        xdebug_xml_add_attribute_exl(
            message_container,
            ta_3,
            strlen(ta_3),
            tv_3,
            strlen(tv_3),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !code.is_null() {
        let mut ta_4: *const ::core::ffi::c_char = b"code\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_4: *const ::core::ffi::c_char = strdup(code);
        xdebug_xml_add_attribute_exl(
            message_container,
            ta_4,
            strlen(ta_4),
            tv_4,
            strlen(tv_4),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !message.is_null() {
        xdebug_xml_add_text(message_container, strdup(message));
    }
    xdebug_globals.globals.debugger.status = DBGP_STATUS_BREAK;
    xdebug_globals.globals.debugger.reason = DBGP_REASON_OK;
    response = xdebug_xml_node_init_ex(
        b"response\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta_5: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_5: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_5,
        strlen(ta_5),
        tv_5,
        strlen(tv_5),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_6: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_6: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_6,
        strlen(ta_6),
        tv_6,
        strlen(tv_6),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if !xdebug_globals.globals.debugger.lastcmd.is_null()
        && !xdebug_globals.globals.debugger.lasttransid.is_null()
    {
        let mut ta_7: *const ::core::ffi::c_char = b"command\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_7: *const ::core::ffi::c_char = xdebug_globals
            .globals
            .debugger
            .lastcmd;
        xdebug_xml_add_attribute_exl(
            response,
            ta_7,
            strlen(ta_7),
            tv_7,
            strlen(tv_7),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        let mut ta_8: *const ::core::ffi::c_char = b"transaction_id\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_8: *const ::core::ffi::c_char = xdebug_globals
            .globals
            .debugger
            .lasttransid;
        xdebug_xml_add_attribute_exl(
            response,
            ta_8,
            strlen(ta_8),
            tv_8,
            strlen(tv_8),
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
    }
    let mut ta_9: *const ::core::ffi::c_char = b"status\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_9: *const ::core::ffi::c_char = xdebug_dbgp_status_strings[xdebug_globals
        .globals
        .debugger
        .status as usize];
    xdebug_xml_add_attribute_exl(
        response,
        ta_9,
        strlen(ta_9),
        tv_9,
        strlen(tv_9),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_10: *const ::core::ffi::c_char = b"reason\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_10: *const ::core::ffi::c_char = xdebug_dbgp_reason_strings[xdebug_globals
        .globals
        .debugger
        .reason as usize];
    xdebug_xml_add_attribute_exl(
        response,
        ta_10,
        strlen(ta_10),
        tv_10,
        strlen(tv_10),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(response, message_container);
    if xdebug_globals.globals.debugger.context.breakpoint_include_return_value != 0
        && !return_value.is_null()
    {
        let mut return_value_container: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut tmp_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<
            xdebug_xml_node,
        >();
        let mut options: *mut xdebug_var_export_options = (*context).options
            as *mut xdebug_var_export_options;
        return_value_container = xdebug_xml_node_init_ex(
            b"xdebug:return_value\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        tmp_node = xdebug_get_zval_value_xml_node_ex(
            ::core::ptr::null_mut::<xdebug_str>(),
            return_value,
            XDEBUG_VAR_TYPE_NORMAL,
            options,
        );
        xdebug_xml_add_child(return_value_container, tmp_node);
        xdebug_xml_add_child(response, return_value_container);
    }
    if xdebug_globals.globals.debugger.context.breakpoint_details != 0
        && !brk_info.is_null()
    {
        let mut breakpoint_node: *mut xdebug_xml_node = xdebug_xml_node_init_ex(
            b"breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
        );
        breakpoint_brk_info_add(breakpoint_node, brk_info);
        xdebug_xml_add_child(response, breakpoint_node);
    }
    send_message(context, response);
    xdebug_xml_node_dtor(response);
    xdebug_globals.globals.debugger.lastcmd = ::core::ptr::null::<::core::ffi::c_char>();
    if !xdebug_globals.globals.debugger.lasttransid.is_null() {
        free(xdebug_globals.globals.debugger.lasttransid as *mut ::core::ffi::c_void);
        xdebug_globals.globals.debugger.lasttransid = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
    }
    xdebug_globals.globals.debugger.current_return_value = return_value;
    if !xdebug_globals.globals.debugger.current_return_value.is_null() {
        let mut _pz: *mut zval = xdebug_globals.globals.debugger.current_return_value;
        if (*_pz).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            zval_addref_p(_pz as *mut zval);
        }
    }
    xdebug_dbgp_cmdloop(context, XDEBUG_CMDLOOP_BAIL);
    if !xdebug_globals.globals.debugger.current_return_value.is_null() {
        let mut _pz_0: *mut zval = xdebug_globals.globals.debugger.current_return_value;
        if (*_pz_0).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            zval_delref_p(_pz_0 as *mut zval);
        }
    }
    xdebug_globals.globals.debugger.current_return_value = ::core::ptr::null_mut::<
        zval,
    >();
    return xdebug_globals.globals.debugger.remote_connection_enabled
        as ::core::ffi::c_int;
}
unsafe extern "C" fn xdebug_dbgp_resolved_breakpoint_notification(
    mut context: *mut xdebug_con,
    mut brk_info: *mut xdebug_brk_info,
) -> ::core::ffi::c_int {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut child: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    if (*context).send_notifications == 0 {
        return 0 as ::core::ffi::c_int;
    }
    response = xdebug_xml_node_init_ex(
        b"notify\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"breakpoint_resolved\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    child = xdebug_xml_node_init_ex(
        b"breakpoint\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    breakpoint_brk_info_add(child, brk_info);
    xdebug_xml_add_child(response, child);
    send_message(context, response);
    xdebug_xml_node_dtor(response);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn find_smallest_range(
    mut lines_list: *mut xdebug_lines_list,
    mut brk_info: *mut xdebug_brk_info,
) -> *mut xdebug_function_lines_map_item {
    let mut i: ::core::ffi::c_int = 0;
    let mut found_item: *mut xdebug_function_lines_map_item = ::core::ptr::null_mut::<
        xdebug_function_lines_map_item,
    >();
    let mut found_item_span: ::core::ffi::c_int = XDEBUG_RESOLVED_SPAN_MAX;
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < (*lines_list).count {
        let mut item: *mut xdebug_function_lines_map_item = *(*lines_list)
            .functions
            .offset(i as isize);
        if ((*brk_info).original_lineno as size_t) < (*item).line_start
            || (*brk_info).original_lineno as size_t > (*item).line_end
        {
            xdebug_log_ex(
                2 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"R: Line number (%d) out of range (%zd-%zd).\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*brk_info).original_lineno,
                (*item).line_start,
                (*item).line_end,
            );
        } else if (*item).line_span < found_item_span as size_t {
            found_item = item;
            found_item_span = (*item).line_span as ::core::ffi::c_int;
        }
        i += 1;
    }
    return found_item;
}
unsafe extern "C" fn line_breakpoint_resolve_helper(
    mut context: *mut xdebug_con,
    mut lines_list: *mut xdebug_lines_list,
    mut brk_info: *mut xdebug_brk_info,
) {
    let mut found_item: *mut xdebug_function_lines_map_item = ::core::ptr::null_mut::<
        xdebug_function_lines_map_item,
    >();
    found_item = find_smallest_range(lines_list, brk_info);
    if found_item.is_null() {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"R: Could not find any file/line entry in lines list.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"R: Line number (%d) in smallest range of range (%zd-%zd).\0" as *const u8
            as *const ::core::ffi::c_char,
        (*brk_info).original_lineno,
        (*found_item).line_start,
        (*found_item).line_end,
    );
    if xdebug_set_in_ex(
        (*found_item).lines_breakable,
        (*brk_info).original_lineno as ::core::ffi::c_uint,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"F: Breakpoint line (%d) found in set of executable lines.\0" as *const u8
                as *const ::core::ffi::c_char,
            (*brk_info).original_lineno,
        );
        (*brk_info).resolved_lineno = (*brk_info).original_lineno;
        (*brk_info).resolved = XDEBUG_BRK_RESOLVED;
        xdebug_dbgp_resolved_breakpoint_notification(context, brk_info);
        return;
    } else {
        let mut tmp_lineno: ::core::ffi::c_int = 0;
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"I: Breakpoint line (%d) NOT found in set of executable lines.\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*brk_info).original_lineno,
        );
        tmp_lineno = (*brk_info).original_lineno;
        loop {
            tmp_lineno += 1;
            if xdebug_set_in_ex(
                (*found_item).lines_breakable,
                tmp_lineno as ::core::ffi::c_uint,
                1 as ::core::ffi::c_int,
            ) != 0
            {
                xdebug_log_ex(
                    2 as ::core::ffi::c_int,
                    10 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"  F: Line (%d) in set.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    tmp_lineno,
                );
                (*brk_info).resolved_lineno = tmp_lineno;
                (*brk_info).resolved = XDEBUG_BRK_RESOLVED;
                xdebug_dbgp_resolved_breakpoint_notification(context, brk_info);
                return;
            } else {
                xdebug_log_ex(
                    2 as ::core::ffi::c_int,
                    10 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"  I: Line (%d) not in set.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    tmp_lineno,
                );
            }
            if !((tmp_lineno as size_t) < (*found_item).line_end
                && tmp_lineno < (*brk_info).original_lineno + XDEBUG_DBGP_SCAN_RANGE)
            {
                break;
            }
        }
        tmp_lineno = (*brk_info).original_lineno;
        loop {
            tmp_lineno -= 1;
            if xdebug_set_in_ex(
                (*found_item).lines_breakable,
                tmp_lineno as ::core::ffi::c_uint,
                1 as ::core::ffi::c_int,
            ) != 0
            {
                xdebug_log_ex(
                    2 as ::core::ffi::c_int,
                    10 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"  F: Line (%d) in set.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    tmp_lineno,
                );
                (*brk_info).resolved_lineno = tmp_lineno;
                (*brk_info).resolved = XDEBUG_BRK_RESOLVED;
                xdebug_dbgp_resolved_breakpoint_notification(context, brk_info);
                return;
            } else {
                xdebug_log_ex(
                    2 as ::core::ffi::c_int,
                    10 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"  I: Line (%d) not in set.\0" as *const u8
                        as *const ::core::ffi::c_char,
                    tmp_lineno,
                );
            }
            if !(tmp_lineno as size_t > (*found_item).line_start
                && tmp_lineno > (*brk_info).original_lineno - XDEBUG_DBGP_SCAN_RANGE)
            {
                break;
            }
        }
    };
}
unsafe extern "C" fn breakpoint_resolve_helper(
    mut rctxt: *mut ::core::ffi::c_void,
    mut he: *mut xdebug_hash_element,
    mut dummy: *mut ::core::ffi::c_void,
) {
    let mut ctxt: *mut xdebug_dbgp_resolve_context = rctxt
        as *mut xdebug_dbgp_resolve_context;
    let mut admin: *mut xdebug_brk_admin = (*he).ptr as *mut xdebug_brk_admin;
    let mut brk_info: *mut xdebug_brk_info = ::core::ptr::null_mut::<xdebug_brk_info>();
    brk_info = breakpoint_brk_info_fetch((*admin).type_0, (*admin).key);
    xdebug_log_ex(
        2 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Breakpoint %d (type: %s).\0" as *const u8 as *const ::core::ffi::c_char,
        (*admin).id,
        xdebug_breakpoint_types[log2((*brk_info).brk_type as ::core::ffi::c_double)
                as ::core::ffi::c_int as usize]
            .name,
    );
    if (*brk_info).resolved == XDEBUG_BRK_RESOLVED {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"D: Breakpoint %d (type: %s) is already resolved.\0" as *const u8
                as *const ::core::ffi::c_char,
            (*admin).id,
            xdebug_breakpoint_types[log2((*brk_info).brk_type as ::core::ffi::c_double)
                    as ::core::ffi::c_int as usize]
                .name,
        );
        return;
    }
    match (*brk_info).brk_type {
        XDEBUG_BREAKPOINT_TYPE_LINE | XDEBUG_BREAKPOINT_TYPE_CONDITIONAL => {
            if !zend_string_equals((*brk_info).filename, (*ctxt).filename) {
                xdebug_log_ex(
                    2 as ::core::ffi::c_int,
                    10 as ::core::ffi::c_int,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    b"R: File name (%s) does not match breakpoint to resolve (%s).\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ctxt).filename).val as *mut ::core::ffi::c_char,
                    &raw mut (*(*brk_info).filename).val as *mut ::core::ffi::c_char,
                );
                return;
            }
            line_breakpoint_resolve_helper(
                (*ctxt).context,
                (*ctxt).lines_list,
                brk_info,
            );
            return;
        }
        _ => {
            xdebug_log_ex(
                2 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                ::core::ptr::null::<::core::ffi::c_char>(),
                b"R: The breakpoint type '%s' can not be resolved.\0" as *const u8
                    as *const ::core::ffi::c_char,
                xdebug_breakpoint_types[log2(
                        (*brk_info).brk_type as ::core::ffi::c_double,
                    ) as ::core::ffi::c_int as usize]
                    .name,
            );
            return;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_resolve_breakpoints(
    mut context: *mut xdebug_con,
    mut filename: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut resolv_ctxt: xdebug_dbgp_resolve_context = xdebug_dbgp_resolve_context {
        context: ::core::ptr::null_mut::<xdebug_con>(),
        filename: ::core::ptr::null_mut::<zend_string>(),
        lines_list: ::core::ptr::null_mut::<xdebug_lines_list>(),
    };
    let mut lines_list: *mut xdebug_lines_list = ::core::ptr::null_mut::<
        xdebug_lines_list,
    >();
    if xdebug_globals.globals.debugger.breakable_lines_map.is_null()
        || xdebug_hash_extended_find(
            xdebug_globals.globals.debugger.breakable_lines_map,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
            (*filename).len as ::core::ffi::c_uint,
            0 as ::core::ffi::c_ulong,
            &raw mut lines_list as *mut ::core::ffi::c_void
                as *mut *mut ::core::ffi::c_void,
        ) == 0
    {
        xdebug_log_ex(
            2 as ::core::ffi::c_int,
            10 as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            b"E: Lines list for '%s' does not exist.\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*filename).val as *mut ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    resolv_ctxt.context = context;
    resolv_ctxt.filename = filename;
    resolv_ctxt.lines_list = lines_list;
    xdebug_hash_apply_with_argument(
        (*context).breakpoint_list,
        &raw mut resolv_ctxt as *mut ::core::ffi::c_void,
        Some(
            breakpoint_resolve_helper
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut xdebug_hash_element,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        NULL_1,
    );
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_stream_output(
    mut string: *const ::core::ffi::c_char,
    mut length: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if (xdebug_globals.globals.debugger.stdout_mode == 1 as ::core::ffi::c_int
        || xdebug_globals.globals.debugger.stdout_mode == 2 as ::core::ffi::c_int)
        && length != 0
    {
        xdebug_send_stream(
            b"stdout\0" as *const u8 as *const ::core::ffi::c_char,
            string,
            length,
        );
    }
    if xdebug_globals.globals.debugger.stdout_mode == 0 as ::core::ffi::c_int
        || xdebug_globals.globals.debugger.stdout_mode == 1 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_notification(
    mut context: *mut xdebug_con,
    mut filename: *mut xdebug_str,
    mut lineno: ::core::ffi::c_long,
    mut type_0: ::core::ffi::c_int,
    mut type_string: *mut ::core::ffi::c_char,
    mut message: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut error_container: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    response = xdebug_xml_node_init_ex(
        b"notify\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"error\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    error_container = xdebug_xml_node_init_ex(
        b"xdebug:message\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    if !filename.is_null() {
        let mut tmp_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if xdebug_debugger_check_evaled_code_xdebug_str(
            filename,
            &raw mut tmp_filename,
        ) {
            let mut ta_2: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = &raw mut (*tmp_filename).val
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                error_container,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                error_container,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_filename as *mut zend_string);
        } else {
            let mut ta_4: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_xdebug_str_path_to_url(
                filename,
            );
            xdebug_xml_add_attribute_exl(
                error_container,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                error_container,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
        }
    }
    if !type_string.is_null() {
        let mut ta_6: *const ::core::ffi::c_char = b"type\0" as *const u8
            as *const ::core::ffi::c_char;
        let mut tv_6: *const ::core::ffi::c_char = strdup(type_string);
        xdebug_xml_add_attribute_exl(
            error_container,
            ta_6,
            strlen(ta_6),
            tv_6,
            strlen(tv_6),
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    if !message.is_null() {
        let mut tmp_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if type_0 == E_ERROR
            && {
                tmp_buf = xdebug_strip_php_stack_trace(message);
                !tmp_buf.is_null()
            }
        {
            xdebug_xml_add_text(error_container, tmp_buf);
        } else {
            xdebug_xml_add_text(error_container, strdup(message));
        }
    }
    xdebug_xml_add_child(response, error_container);
    send_message(context, response);
    xdebug_xml_node_dtor(response);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_user_notify(
    mut context: *mut xdebug_con,
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_long,
    mut data: *mut zval,
) -> ::core::ffi::c_int {
    let mut response: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut data_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<xdebug_xml_node>();
    let mut location_node: *mut xdebug_xml_node = ::core::ptr::null_mut::<
        xdebug_xml_node,
    >();
    let mut options: *mut xdebug_var_export_options = ::core::ptr::null_mut::<
        xdebug_var_export_options,
    >();
    if (*context).send_notifications == 0 {
        return 0 as ::core::ffi::c_int;
    }
    response = xdebug_xml_node_init_ex(
        b"notify\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    let mut ta: *const ::core::ffi::c_char = b"xmlns\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv: *const ::core::ffi::c_char = b"urn:debugger_protocol_v1\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta,
        strlen(ta),
        tv,
        strlen(tv),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_0: *const ::core::ffi::c_char = b"xmlns:xdebug\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_0: *const ::core::ffi::c_char = b"https://xdebug.org/dbgp/xdebug\0"
        as *const u8 as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_0,
        strlen(ta_0),
        tv_0,
        strlen(tv_0),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    let mut ta_1: *const ::core::ffi::c_char = b"name\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut tv_1: *const ::core::ffi::c_char = b"user\0" as *const u8
        as *const ::core::ffi::c_char;
    xdebug_xml_add_attribute_exl(
        response,
        ta_1,
        strlen(ta_1),
        tv_1,
        strlen(tv_1),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    options = xdebug_var_export_options_from_ini();
    (*options).extended_properties = 1 as ::core::ffi::c_int;
    location_node = xdebug_xml_node_init_ex(
        b"xdebug:location\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    if !filename.is_null() {
        let mut tmp_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if xdebug_debugger_check_evaled_code_zstr(filename, &raw mut tmp_filename) {
            let mut ta_2: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_2: *const ::core::ffi::c_char = &raw mut (*tmp_filename).val
                as *mut ::core::ffi::c_char;
            xdebug_xml_add_attribute_exl(
                location_node,
                ta_2,
                strlen(ta_2),
                tv_2,
                strlen(tv_2),
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
            let mut ta_3: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_3: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                location_node,
                ta_3,
                strlen(ta_3),
                tv_3,
                strlen(tv_3),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_string_release(tmp_filename as *mut zend_string);
        } else {
            let mut ta_4: *const ::core::ffi::c_char = b"filename\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_4: *const ::core::ffi::c_char = xdebug_zstr_path_to_url(filename);
            xdebug_xml_add_attribute_exl(
                location_node,
                ta_4,
                strlen(ta_4),
                tv_4,
                strlen(tv_4),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            let mut ta_5: *const ::core::ffi::c_char = b"lineno\0" as *const u8
                as *const ::core::ffi::c_char;
            let mut tv_5: *const ::core::ffi::c_char = xdebug_sprintf(
                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                lineno,
            );
            xdebug_xml_add_attribute_exl(
                location_node,
                ta_5,
                strlen(ta_5),
                tv_5,
                strlen(tv_5),
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
        }
    }
    xdebug_xml_add_child(response, location_node);
    data_node = xdebug_xml_node_init_ex(
        b"property\0" as *const u8 as *const ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
    );
    xdebug_var_export_xml_node(
        &raw mut data,
        ::core::ptr::null_mut::<xdebug_str>(),
        data_node,
        options,
        0 as ::core::ffi::c_int,
    );
    xdebug_xml_add_child(response, data_node);
    send_message(context, response);
    xdebug_xml_node_dtor(response);
    free((*options).runtime as *mut ::core::ffi::c_void);
    free(options as *mut ::core::ffi::c_void);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn create_eval_key_file(
    mut filename: *mut zend_string,
    mut lineno: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    return xdebug_sprintf(
        b"%s(%d) : eval()'d code\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*filename).val as *mut ::core::ffi::c_char,
        lineno,
    );
}
unsafe extern "C" fn create_eval_key_id(
    mut id: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    return xdebug_sprintf(b"%04x\0" as *const u8 as *const ::core::ffi::c_char, id);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_dbgp_register_eval_id(
    mut context: *mut xdebug_con,
    mut fse: *mut function_stack_entry,
) -> ::core::ffi::c_int {
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ei: *mut xdebug_eval_info = ::core::ptr::null_mut::<xdebug_eval_info>();
    (*context).eval_id_sequence += 1;
    ei = calloc(1 as size_t, ::core::mem::size_of::<xdebug_eval_info>() as size_t)
        as *mut xdebug_eval_info;
    (*ei).id = (*context).eval_id_sequence;
    (*ei).contents = zend_string_copy(
        (*fse).function.include_filename as *mut zend_string,
    ) as *mut zend_string;
    (*ei).refcount = 2 as ::core::ffi::c_int;
    key = create_eval_key_file((*fse).filename, (*fse).lineno);
    xdebug_hash_add_or_update(
        (*context).eval_id_lookup,
        key,
        strlen(key) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        ei as *mut ::core::ffi::c_void,
    );
    free(key as *mut ::core::ffi::c_void);
    key = create_eval_key_id((*ei).id);
    xdebug_hash_add_or_update(
        (*context).eval_id_lookup,
        key,
        strlen(key) as ::core::ffi::c_uint,
        0 as ::core::ffi::c_ulong,
        ei as *mut ::core::ffi::c_void,
    );
    free(key as *mut ::core::ffi::c_void);
    return (*ei).id;
}
pub const XLOG_WARN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const XLOG_INFO: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const XLOG_CHAN_DEBUG: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const XLOG_CHAN_PATHMAP: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const XDEBUG_VAR_TYPE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_VAR_TYPE_CONSTANT: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EPIPE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = 16;
pub const E_COMPILE_ERROR: ::core::ffi::c_int = 64;
pub const E_USER_ERROR: ::core::ffi::c_int = 256;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
