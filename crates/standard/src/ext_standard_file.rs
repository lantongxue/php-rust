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
pub struct php_unserialize_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn mblen(__s: *const ::core::ffi::c_char, __n: size_t) -> ::core::ffi::c_int;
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
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_register_ini_entries_ex(
        ini_entry: *const zend_ini_entry_def,
        module_number: ::core::ffi::c_int,
        module_type: ::core::ffi::c_int,
    ) -> zend_result;
    fn zend_ini_parse_bool(str: *mut zend_string) -> bool;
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
    fn OnUpdateString(
        entry: *mut zend_ini_entry,
        new_value: *mut zend_string,
        mh_arg1: *mut ::core::ffi::c_void,
        mh_arg2: *mut ::core::ffi::c_void,
        mh_arg3: *mut ::core::ffi::c_void,
        stage: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_wrong_param_count();
    fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
    fn add_index_stringl(
        arg: *mut zval,
        index: zend_ulong,
        str: *const ::core::ffi::c_char,
        length: size_t,
    );
    fn zend_try_assign_typed_ref_long(ref_0: *mut zend_reference, lval: zend_long) -> zend_result;
    fn zend_wrong_parameters_none_error();
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_type_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: uint32_t) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: uint32_t,
    ) -> bool;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: size_t, size: size_t, offset: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_hash_str_add_new(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn umask(__mask: __mode_t) -> __mode_t;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn _convert_to_string(op: *mut zval);
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_str_tolower(str: *mut ::core::ffi::c_char, length: size_t);
    static mut executor_globals: zend_executor_globals;
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_list_close(res: *mut zend_resource);
    fn zend_fetch_resource2(
        res: *mut zend_resource,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_fetch_resource_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_fetch_resource2_ex(
        res: *mut zval,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
        resource_type2: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        lval: zend_long,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_error_docref2(
        docref: *const ::core::ffi::c_char,
        param1: *const ::core::ffi::c_char,
        param2: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_stream_context_free(context: *mut php_stream_context);
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn php_file_le_pstream() -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn php_stream_read_to_str(stream: *mut php_stream, len: size_t) -> *mut zend_string;
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_eof(stream: *mut php_stream) -> bool;
    fn _php_stream_getc(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn _php_stream_flush(
        stream: *mut php_stream,
        closing: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_sync(stream: *mut php_stream, data_only: bool) -> ::core::ffi::c_int;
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
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_mkdir(
        path: *const ::core::ffi::c_char,
        mode: ::core::ffi::c_int,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_rmdir(
        path: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_truncate_set_size(
        stream: *mut php_stream,
        newsize: size_t,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn _php_stream_copy_to_mem(
        src: *mut php_stream,
        maxlen: size_t,
        persistent: bool,
    ) -> *mut zend_string;
    fn _php_stream_passthru(src: *mut php_stream) -> ssize_t;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_stream_locate_url_wrapper(
        path: *const ::core::ffi::c_char,
        path_for_open: *mut *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
    ) -> *mut php_stream_wrapper;
    fn php_stream_locate_eol(
        stream: *mut php_stream,
        buf: *mut zend_string,
    ) -> *const ::core::ffi::c_char;
    static mut php_stream_stdio_ops: php_stream_ops;
    static mut php_plain_files_wrapper: php_stream_wrapper;
    fn _php_stream_fopen_from_pipe(
        file: *mut FILE,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    fn tsrm_realpath(
        path: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_open_temporary_fd_ex(
        dir: *const ::core::ffi::c_char,
        pfx: *const ::core::ffi::c_char,
        opened_path_p: *mut *mut zend_string,
        flags: uint32_t,
    ) -> ::core::ffi::c_int;
    fn php_get_temporary_directory() -> *const ::core::ffi::c_char;
    static mut basic_globals: php_basic_globals;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_basename(
        s: *const ::core::ffi::c_char,
        len: size_t,
        suffix: *const ::core::ffi::c_char,
        sufflen: size_t,
    ) -> *mut zend_string;
    fn php_sscanf_internal(
        string: *mut ::core::ffi::c_char,
        format: *mut ::core::ffi::c_char,
        argCount: ::core::ffi::c_int,
        args: *mut zval,
        varStart: ::core::ffi::c_int,
        return_value: *mut zval,
    ) -> ::core::ffi::c_int;
    fn fnmatch(
        __pattern: *const ::core::ffi::c_char,
        __name: *const ::core::ffi::c_char,
        __flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
pub type zend_uchar = ::core::ffi::c_uchar;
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
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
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

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
// derive was dropped (the crate is not a dependency); these two are
// the only accessors this TU calls. Bit layout mirrors
// main/php_streams.h: `is_persistent` is bit 0, `__exposed` is bit 4
// of the little-endian u16 in the [u8; 2] storage field.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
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
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub const SOCK_STREAM: __socket_type = 1;
pub type php_stream_xport_send_recv_flags = ::core::ffi::c_uint;
pub const STREAM_PEEK: php_stream_xport_send_recv_flags = 2;
pub const STREAM_OOB: php_stream_xport_send_recv_flags = 1;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const STREAM_SHUT_RDWR: C2RustUnnamed_16 = 2;
pub const STREAM_SHUT_WR: C2RustUnnamed_16 = 1;
pub const STREAM_SHUT_RD: C2RustUnnamed_16 = 0;
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const STREAM_CRYPTO_METHOD_ANY_SERVER: C2RustUnnamed_17 = 126;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_SERVER: C2RustUnnamed_17 = 120;
pub const STREAM_CRYPTO_METHOD_TLS_SERVER: C2RustUnnamed_17 = 120;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_SERVER: C2RustUnnamed_17 = 64;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_SERVER: C2RustUnnamed_17 = 32;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_SERVER: C2RustUnnamed_17 = 16;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_SERVER: C2RustUnnamed_17 = 8;
pub const STREAM_CRYPTO_METHOD_SSLv23_SERVER: C2RustUnnamed_17 = 120;
pub const STREAM_CRYPTO_METHOD_SSLv3_SERVER: C2RustUnnamed_17 = 4;
pub const STREAM_CRYPTO_METHOD_SSLv2_SERVER: C2RustUnnamed_17 = 2;
pub const STREAM_CRYPTO_METHOD_ANY_CLIENT: C2RustUnnamed_17 = 127;
pub const STREAM_CRYPTO_METHOD_TLS_ANY_CLIENT: C2RustUnnamed_17 = 121;
pub const STREAM_CRYPTO_METHOD_TLS_CLIENT: C2RustUnnamed_17 = 121;
pub const STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT: C2RustUnnamed_17 = 65;
pub const STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT: C2RustUnnamed_17 = 33;
pub const STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT: C2RustUnnamed_17 = 17;
pub const STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT: C2RustUnnamed_17 = 9;
pub const STREAM_CRYPTO_METHOD_SSLv23_CLIENT: C2RustUnnamed_17 = 57;
pub const STREAM_CRYPTO_METHOD_SSLv3_CLIENT: C2RustUnnamed_17 = 5;
pub const STREAM_CRYPTO_METHOD_SSLv2_CLIENT: C2RustUnnamed_17 = 3;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct url_adapt_state_ex_t {
    pub tag: smart_str,
    pub arg: smart_str,
    pub val: smart_str,
    pub buf: smart_str,
    pub result: smart_str,
    pub form_app: smart_str,
    pub url_app: smart_str,
    pub active: ::core::ffi::c_int,
    pub lookup_data: *mut ::core::ffi::c_char,
    pub state: ::core::ffi::c_int,
    pub type_0: ::core::ffi::c_int,
    pub attr_val: smart_str,
    pub tag_type: ::core::ffi::c_int,
    pub attr_type: ::core::ffi::c_int,
    pub tags: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_basic_globals {
    pub user_shutdown_function_names: *mut HashTable,
    pub putenv_ht: HashTable,
    pub strtok_string: *mut zend_string,
    pub ctype_string: *mut zend_string,
    pub locale_changed: bool,
    pub strtok_last: *mut ::core::ffi::c_char,
    pub strtok_table: [::core::ffi::c_char; 256],
    pub strtok_len: size_t,
    pub user_compare_fci: zend_fcall_info,
    pub user_compare_fci_cache: zend_fcall_info_cache,
    pub user_tick_functions: *mut zend_llist,
    pub active_ini_file_section: zval,
    pub last_http_headers: zval,
    pub page_uid: zend_long,
    pub page_gid: zend_long,
    pub page_inode: zend_long,
    pub page_mtime: time_t,
    pub CurrentStatFile: *mut zend_string,
    pub CurrentLStatFile: *mut zend_string,
    pub ssb: php_stream_statbuf,
    pub lssb: php_stream_statbuf,
    pub syslog_device: *mut ::core::ffi::c_char,
    pub serialize_lock: ::core::ffi::c_uint,
    pub serialize: C2RustUnnamed_19,
    pub unserialize: C2RustUnnamed_18,
    pub url_adapt_session_ex: url_adapt_state_ex_t,
    pub url_adapt_session_hosts_ht: HashTable,
    pub url_adapt_output_ex: url_adapt_state_ex_t,
    pub url_adapt_output_hosts_ht: HashTable,
    pub user_filter_map: *mut HashTable,
    pub umask: ::core::ffi::c_int,
    pub unserialize_max_depth: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub data: *mut php_unserialize_data,
    pub level: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub data: *mut php_serialize_data,
    pub level: ::core::ffi::c_uint,
}
pub type php_basic_globals = _php_basic_globals;
pub type C2RustUnnamed_20 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_20 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_20 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_20 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_20 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_20 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_20 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_20 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_20 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_20 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_20 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_20 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_20 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_20 = 92;
pub const IPPROTO_AH: C2RustUnnamed_20 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_20 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_20 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_20 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_20 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_20 = 33;
pub const IPPROTO_TP: C2RustUnnamed_20 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_20 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_20 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_20 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_20 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_20 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_20 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_20 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_20 = 1;
pub const IPPROTO_IP: C2RustUnnamed_20 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
pub type zend_attribute = _zend_attribute;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_file_globals {
    pub pclose_ret: ::core::ffi::c_int,
    pub def_chunk_size: size_t,
    pub auto_detect_line_endings: bool,
    pub default_socket_timeout: zend_long,
    pub user_agent: *mut ::core::ffi::c_char,
    pub from_address: *mut ::core::ffi::c_char,
    pub user_stream_current_filename: *const ::core::ffi::c_char,
    pub default_context: *mut php_stream_context,
    pub stream_wrappers: *mut HashTable,
    pub stream_filters: *mut HashTable,
    pub wrapper_errors: *mut HashTable,
    pub pclose_wait: ::core::ffi::c_int,
    pub tmp_host_info: hostent,
    pub tmp_host_buf: *mut ::core::ffi::c_char,
    pub tmp_host_buf_len: size_t,
}
pub type _php_meta_tags_token = ::core::ffi::c_uint;
pub const TOK_OTHER: _php_meta_tags_token = 8;
pub const TOK_STRING: _php_meta_tags_token = 7;
pub const TOK_ID: _php_meta_tags_token = 6;
pub const TOK_SPACE: _php_meta_tags_token = 5;
pub const TOK_EQUAL: _php_meta_tags_token = 4;
pub const TOK_SLASH: _php_meta_tags_token = 3;
pub const TOK_CLOSETAG: _php_meta_tags_token = 2;
pub const TOK_OPENTAG: _php_meta_tags_token = 1;
pub const TOK_EOF: _php_meta_tags_token = 0;
pub type php_meta_tags_token = _php_meta_tags_token;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_meta_tags_data {
    pub stream: *mut php_stream,
    pub ulc: ::core::ffi::c_int,
    pub lc: ::core::ffi::c_int,
    pub input_buffer: *mut ::core::ffi::c_char,
    pub token_data: *mut ::core::ffi::c_char,
    pub token_len: ::core::ffi::c_int,
    pub in_meta: ::core::ffi::c_int,
}
pub type php_meta_tags_data = _php_meta_tags_data;
pub const INT64_MAX: i64 = i64::MAX;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZEND_LONG_MAX: zend_long = INT64_MAX;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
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
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<zend_execute_data>()
    as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZPP_ERROR_UNEXPECTED_EXTRA_NAMED: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool_ex(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 3 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = 1 as ::core::ffi::c_int != 0;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 2 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as ::core::ffi::c_int != 0;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_bool(
    mut arg: *const zval,
    mut dest: *mut bool,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long_ex(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    if check_null {
        *is_null = 0 as ::core::ffi::c_int != 0;
    }
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.lval;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
    {
        *is_null = 1 as ::core::ffi::c_int != 0;
        *dest = 0 as zend_long;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_long(
    mut arg: *mut zval,
    mut dest: *mut zend_long,
    mut is_null: *mut bool,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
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
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || php_zend_type_core::ptr_is_present((*dest).is_null())
            && zend_str_has_nul_byte(*dest) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_path(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        *dest_len = 0 as size_t;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_array(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut or_object: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
            && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_resource(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 9 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_zval_deref(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) {
    *dest = if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        ::core::ptr::null_mut::<zval>()
    } else {
        arg
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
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
    return zend_string_falloc(len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_falloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        _safe_malloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _safe_femalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else {
        _safe_emalloc(
            n,
            m,
            (24 as size_t)
                .wrapping_add(l)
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string =
        zend_string_safe_falloc(len, 1 as size_t, 0 as size_t, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_string_ftruncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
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
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_truncate(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_ftruncate(s, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_string_efree(mut s: *mut zend_string) {
    _efree(s as *mut ::core::ffi::c_void);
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if php_zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
pub const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff as ::core::ffi::c_int;
#[no_mangle]
pub static mut file_globals: php_file_globals = php_file_globals {
    pclose_ret: 0,
    def_chunk_size: 0,
    auto_detect_line_endings: false,
    default_socket_timeout: 0,
    user_agent: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    from_address: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    user_stream_current_filename: ::core::ptr::null::<::core::ffi::c_char>(),
    default_context: ::core::ptr::null::<php_stream_context>() as *mut php_stream_context,
    stream_wrappers: ::core::ptr::null::<HashTable>() as *mut HashTable,
    stream_filters: ::core::ptr::null::<HashTable>() as *mut HashTable,
    wrapper_errors: ::core::ptr::null::<HashTable>() as *mut HashTable,
    pclose_wait: 0,
    tmp_host_info: hostent {
        h_name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        h_aliases: ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char,
        h_addrtype: 0,
        h_length: 0,
        h_addr_list: ::core::ptr::null::<*mut ::core::ffi::c_char>()
            as *mut *mut ::core::ffi::c_char,
    },
    tmp_host_buf: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    tmp_host_buf_len: 0,
};
static mut le_stream_context: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_le_stream_context() -> ::core::ffi::c_int {
    return le_stream_context;
}
unsafe extern "C" fn file_context_dtor(mut res: *mut zend_resource) {
    let mut context: *mut php_stream_context = (*res).ptr as *mut php_stream_context;
    if zval_get_type(&raw mut (*context).options) as ::core::ffi::c_int != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*context).options);
        (*context).options.u1.type_info = IS_UNDEF as uint32_t;
    }
    php_stream_context_free(context);
}
unsafe extern "C" fn file_globals_ctor(mut file_globals_p: *mut php_file_globals) {
    memset(
        file_globals_p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_file_globals>() as size_t,
    );
    (*file_globals_p).def_chunk_size = PHP_SOCK_CHUNK_SIZE as size_t;
}
unsafe extern "C" fn file_globals_dtor(mut file_globals_p: *mut php_file_globals) {
    if php_zend_type_core::ptr_is_present((*file_globals_p).tmp_host_buf.is_null()) {
        free((*file_globals_p).tmp_host_buf as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn OnUpdateAutoDetectLineEndings(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if zend_ini_parse_bool(new_value) {
        zend_error(
            E_DEPRECATED,
            b"auto_detect_line_endings is deprecated\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return OnUpdateBool(entry, new_value, mh_arg1, mh_arg2, mh_arg3, stage);
}
pub static mut ini_entries: [zend_ini_entry_def; 5] = [_zend_ini_entry_def {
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
}; 5];
#[no_mangle]
pub unsafe extern "C" fn zm_startup_file(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    le_stream_context = zend_register_list_destructors_ex(
        Some(file_context_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        b"stream-context\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    file_globals_ctor(&raw mut file_globals);
    zend_register_ini_entries_ex(
        &raw const ini_entries as *const zend_ini_entry_def,
        module_number,
        type_0,
    );
    register_file_symbols(module_number);
    return SUCCESS;
}

/// Round 19: register the stream-context resource type (the
/// `zend_register_list_destructors_ex` half of `zm_startup_file`,
/// split out so the harness can call it per request without
/// re-running the ini-entries half). The harness re-inits the
/// list_destructors table every request_startup
/// (`zend_init_rsrc_list_dtors`), so a Once registration would be
/// wiped; per-request is what keeps `stream_context_create()`
/// resources typed "stream-context".
pub unsafe extern "C" fn php_register_stream_context_dtor() {
    le_stream_context = zend_register_list_destructors_ex(
        Some(file_context_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        b"stream-context\0" as *const u8 as *const ::core::ffi::c_char,
        0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_file(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    file_globals_dtor(&raw mut file_globals);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_flock_common(
    mut stream: *mut php_stream,
    mut operation: zend_long,
    mut operation_arg_num: uint32_t,
    mut wouldblock: *mut zval,
    mut return_value: *mut zval,
) {
    let mut flock_values: [::core::ffi::c_int; 3] = [LOCK_SH, LOCK_EX, LOCK_UN];
    let mut act: ::core::ffi::c_int = 0;
    act = (operation & PHP_LOCK_UN as zend_long) as ::core::ffi::c_int;
    if act < 1 as ::core::ffi::c_int || act > 3 as ::core::ffi::c_int {
        zend_argument_value_error(
            operation_arg_num,
            b"must be one of LOCK_SH, LOCK_EX, or LOCK_UN\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(wouldblock.is_null()) {
        let mut current_block_16: u64;
        let mut _zv: *mut zval = wouldblock;
        if 1 as ::core::ffi::c_int != 0
            || (zval_get_type(_zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            let mut ref_0: *mut zend_reference = (*_zv).value.ref_0;
            if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                zend_try_assign_typed_ref_long(ref_0, 0 as zend_long);
                current_block_16 = 2370887241019905314;
            } else {
                _zv = &raw mut (*ref_0).val as *mut zval;
                current_block_16 = 12599329904712511516;
            }
        } else {
            current_block_16 = 12599329904712511516;
        }
        match current_block_16 {
            12599329904712511516 => {
                zval_ptr_safe_dtor(_zv as *mut zval);
                let mut __z: *mut zval = _zv;
                (*__z).value.lval = 0 as zend_long;
                (*__z).u1.type_info = IS_LONG as uint32_t;
            }
            _ => {}
        }
    }
    act = flock_values[(act - 1 as ::core::ffi::c_int) as usize]
        | (if php_zend_type_core::flags_any_set(operation, PHP_LOCK_NB as zend_long) {
            LOCK_NB
        } else {
            0 as ::core::ffi::c_int
        });
    if _php_stream_set_option(stream, PHP_STREAM_OPTION_LOCKING, act, NULL_1) != 0 {
        if php_zend_type_core::value_is_nonzero(operation) && *__errno_location() == EWOULDBLOCK && php_zend_type_core::ptr_is_present(wouldblock.is_null()) {
            let mut current_block_30: u64;
            let mut _zv_0: *mut zval = wouldblock;
            if 1 as ::core::ffi::c_int != 0
                || (zval_get_type(_zv_0) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
            {
                let mut ref_1: *mut zend_reference = (*_zv_0).value.ref_0;
                if php_zend_type_core::ptr_is_present((*ref_1).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    zend_try_assign_typed_ref_long(ref_1, 1 as zend_long);
                    current_block_30 = 7245201122033322888;
                } else {
                    _zv_0 = &raw mut (*ref_1).val as *mut zval;
                    current_block_30 = 8693738493027456495;
                }
            } else {
                current_block_30 = 8693738493027456495;
            }
            match current_block_30 {
                8693738493027456495 => {
                    zval_ptr_safe_dtor(_zv_0 as *mut zval);
                    let mut __z_0: *mut zval = _zv_0;
                    (*__z_0).value.lval = 1 as zend_long;
                    (*__z_0).u1.type_info = IS_LONG as uint32_t;
                }
                _ => {}
            }
        }
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_flock(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut wouldblock: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut operation: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_102: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_102 = 11995618668192240200;
            } else {
                current_block_102 = 26972500619410423;
            }
        } else {
            current_block_102 = 26972500619410423;
        }
        match current_block_102 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_102 = 11995618668192240200;
                        } else {
                            current_block_102 = 7990025728955927862;
                        }
                    } else {
                        current_block_102 = 7990025728955927862;
                    }
                    match current_block_102 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut operation,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_102 = 11995618668192240200;
                                    } else {
                                        current_block_102 = 993425571616822999;
                                    }
                                } else {
                                    current_block_102 = 993425571616822999;
                                }
                                match current_block_102 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut wouldblock,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_flock_common(stream, operation, 2 as uint32_t, wouldblock, return_value);
}
pub const PHP_META_UNSAFE: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b".\\+*?[^]$() \0") };
#[no_mangle]
pub unsafe extern "C" fn zif_get_meta_tags(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut in_tag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut done: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut looking_for_val: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut have_name: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut have_content: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut saw_name: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut saw_content: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tok: php_meta_tags_token = TOK_EOF;
    let mut tok_last: php_meta_tags_token = TOK_EOF;
    let mut md: php_meta_tags_data = _php_meta_tags_data {
        stream: ::core::ptr::null_mut::<php_stream>(),
        ulc: 0,
        lc: 0,
        input_buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_data: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_len: 0,
        in_meta: 0,
    };
    memset(
        &raw mut md as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_meta_tags_data>() as size_t,
    );
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_72: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_72 = 479107131381816815;
            } else {
                current_block_72 = 11307063007268554308;
            }
        } else {
            current_block_72 = 11307063007268554308;
        }
        match current_block_72 {
            479107131381816815 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_72 = 479107131381816815;
                        } else {
                            current_block_72 = 5892776923941496671;
                        }
                    } else {
                        current_block_72 = 5892776923941496671;
                    }
                    match current_block_72 {
                        479107131381816815 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut use_include_path,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    md.stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero(use_include_path as ::core::ffi::c_int) {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(md.stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __arr_1: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.arr = __arr_1 as *mut zend_array;
    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
    tok_last = TOK_EOF;
    while php_zend_type_core::value_is_zero(done) && {
        tok = php_next_meta_token(&raw mut md);
        tok as ::core::ffi::c_uint != TOK_EOF as ::core::ffi::c_int as ::core::ffi::c_uint
    } {
        if tok as ::core::ffi::c_uint == TOK_ID as ::core::ffi::c_int as ::core::ffi::c_uint {
            if tok_last as ::core::ffi::c_uint
                == TOK_OPENTAG as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                md.in_meta = (strcasecmp(
                    b"meta\0" as *const u8 as *const ::core::ffi::c_char,
                    md.token_data,
                ) == 0) as ::core::ffi::c_int;
            } else if tok_last as ::core::ffi::c_uint
                == TOK_SLASH as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::value_is_nonzero(in_tag)
            {
                if strcasecmp(
                    b"head\0" as *const u8 as *const ::core::ffi::c_char,
                    md.token_data,
                ) == 0 as ::core::ffi::c_int
                {
                    done = 1 as ::core::ffi::c_int;
                }
            } else if tok_last as ::core::ffi::c_uint
                == TOK_EQUAL as ::core::ffi::c_int as ::core::ffi::c_uint
                && php_zend_type_core::value_is_nonzero(looking_for_val)
            {
                if php_zend_type_core::value_is_nonzero(saw_name) {
                    if php_zend_type_core::ptr_is_present(name.is_null()) {
                        _efree(name as *mut ::core::ffi::c_void);
                    }
                    name = _estrndup(md.token_data, md.token_len as size_t);
                    temp = name;
                    while php_zend_type_core::ptr_is_present(temp.is_null()) && php_zend_type_core::value_is_nonzero(*temp as ::core::ffi::c_int) {
                        if !strchr(PHP_META_UNSAFE.as_ptr(), *temp as ::core::ffi::c_int).is_null()
                        {
                            *temp = '_' as i32 as ::core::ffi::c_char;
                        }
                        temp = temp.offset(1);
                    }
                    have_name = 1 as ::core::ffi::c_int;
                } else if php_zend_type_core::value_is_nonzero(saw_content) {
                    if php_zend_type_core::ptr_is_present(value.is_null()) {
                        _efree(value as *mut ::core::ffi::c_void);
                    }
                    value = _estrndup(md.token_data, md.token_len as size_t);
                    have_content = 1 as ::core::ffi::c_int;
                }
                looking_for_val = 0 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_nonzero(md.in_meta) {
                if strcasecmp(
                    b"name\0" as *const u8 as *const ::core::ffi::c_char,
                    md.token_data,
                ) == 0 as ::core::ffi::c_int
                {
                    saw_name = 1 as ::core::ffi::c_int;
                    saw_content = 0 as ::core::ffi::c_int;
                    looking_for_val = 1 as ::core::ffi::c_int;
                } else if strcasecmp(
                    b"content\0" as *const u8 as *const ::core::ffi::c_char,
                    md.token_data,
                ) == 0 as ::core::ffi::c_int
                {
                    saw_name = 0 as ::core::ffi::c_int;
                    saw_content = 1 as ::core::ffi::c_int;
                    looking_for_val = 1 as ::core::ffi::c_int;
                }
            }
        } else if tok as ::core::ffi::c_uint
            == TOK_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
            && tok_last as ::core::ffi::c_uint
                == TOK_EQUAL as ::core::ffi::c_int as ::core::ffi::c_uint
            && php_zend_type_core::value_is_nonzero(looking_for_val)
        {
            if php_zend_type_core::value_is_nonzero(saw_name) {
                if php_zend_type_core::ptr_is_present(name.is_null()) {
                    _efree(name as *mut ::core::ffi::c_void);
                }
                name = _estrndup(md.token_data, md.token_len as size_t);
                temp = name;
                while php_zend_type_core::ptr_is_present(temp.is_null()) && php_zend_type_core::value_is_nonzero(*temp as ::core::ffi::c_int) {
                    if !strchr(PHP_META_UNSAFE.as_ptr(), *temp as ::core::ffi::c_int).is_null() {
                        *temp = '_' as i32 as ::core::ffi::c_char;
                    }
                    temp = temp.offset(1);
                }
                have_name = 1 as ::core::ffi::c_int;
            } else if php_zend_type_core::value_is_nonzero(saw_content) {
                if php_zend_type_core::ptr_is_present(value.is_null()) {
                    _efree(value as *mut ::core::ffi::c_void);
                }
                value = _estrndup(md.token_data, md.token_len as size_t);
                have_content = 1 as ::core::ffi::c_int;
            }
            looking_for_val = 0 as ::core::ffi::c_int;
        } else if tok as ::core::ffi::c_uint
            == TOK_OPENTAG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::value_is_nonzero(looking_for_val) {
                looking_for_val = 0 as ::core::ffi::c_int;
                saw_name = 0 as ::core::ffi::c_int;
                have_name = saw_name;
                saw_content = 0 as ::core::ffi::c_int;
                have_content = saw_content;
            }
            in_tag = 1 as ::core::ffi::c_int;
        } else if tok as ::core::ffi::c_uint
            == TOK_CLOSETAG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if php_zend_type_core::value_is_nonzero(have_name) {
                zend_str_tolower(name, strlen(name));
                if php_zend_type_core::value_is_nonzero(have_content) {
                    add_assoc_string(return_value, name, value);
                } else {
                    add_assoc_string(
                        return_value,
                        name,
                        b"\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            if php_zend_type_core::ptr_is_present(name.is_null()) {
                _efree(name as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                _efree(value as *mut ::core::ffi::c_void);
            }
            value = ::core::ptr::null_mut::<::core::ffi::c_char>();
            name = value;
            looking_for_val = 0 as ::core::ffi::c_int;
            in_tag = looking_for_val;
            saw_name = 0 as ::core::ffi::c_int;
            have_name = saw_name;
            saw_content = 0 as ::core::ffi::c_int;
            have_content = saw_content;
            md.in_meta = 0 as ::core::ffi::c_int;
        }
        tok_last = tok;
        if php_zend_type_core::ptr_is_present(md.token_data.is_null()) {
            _efree(md.token_data as *mut ::core::ffi::c_void);
        }
        md.token_data = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(value.is_null()) {
        _efree(value as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        _efree(name as *mut ::core::ffi::c_void);
    }
    _php_stream_free(md.stream, PHP_STREAM_FREE_CLOSE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_file_get_contents(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut offset: zend_long = 0 as zend_long;
    let mut maxlen: zend_long = 0;
    let mut maxlen_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let mut contents: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_158: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_158 = 17100064147490331435;
            } else {
                current_block_158 = 5634871135123216486;
            }
        } else {
            current_block_158 = 5634871135123216486;
        }
        match current_block_158 {
            17100064147490331435 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_158 = 17100064147490331435;
                        } else {
                            current_block_158 = 2516253395664191498;
                        }
                    } else {
                        current_block_158 = 2516253395664191498;
                    }
                    match current_block_158 {
                        17100064147490331435 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut use_include_path,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_158 = 17100064147490331435;
                                    } else {
                                        current_block_158 = 8464383504555462953;
                                    }
                                } else {
                                    current_block_158 = 8464383504555462953;
                                }
                                match current_block_158 {
                                    17100064147490331435 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_resource(
                                            _arg,
                                            &raw mut zcontext,
                                            1 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_158 = 17100064147490331435;
                                                } else {
                                                    current_block_158 = 7639320476250304355;
                                                }
                                            } else {
                                                current_block_158 = 7639320476250304355;
                                            }
                                            match current_block_158 {
                                                17100064147490331435 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_long(
                                                        _arg,
                                                        &raw mut offset,
                                                        &raw mut _dummy,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_LONG_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_158 =
                                                                    17100064147490331435;
                                                            } else {
                                                                current_block_158 =
                                                                    9587810615301548814;
                                                            }
                                                        } else {
                                                            current_block_158 = 9587810615301548814;
                                                        }
                                                        match current_block_158 {
                                                            17100064147490331435 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_long(
                                                                    _arg,
                                                                    &raw mut maxlen,
                                                                    &raw mut maxlen_is_null,
                                                                    1 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                )
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long
                                                                    != 0
                                                                {
                                                                    _expected_type = (if 1
                                                                        as ::core::ffi::c_int
                                                                        != 0
                                                                    {
                                                                        Z_EXPECTED_LONG_OR_NULL
                                                                            as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_LONG
                                                                            as ::core::ffi::c_int
                                                                    })
                                                                        as zend_expected_type;
                                                                    _error_code =
                                                                        ZPP_ERROR_WRONG_ARG;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if maxlen_is_null {
        maxlen = PHP_STREAM_COPY_ALL as ssize_t as zend_long;
    } else if php_zend_type_core::value_is_negative(maxlen) {
        zend_argument_value_error(
            5 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero(use_include_path as ::core::ffi::c_int) {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*stream).ops == &raw mut php_stream_stdio_ops as *const php_stream_ops {
        _php_stream_set_option(
            stream,
            2 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        );
    }
    if php_zend_type_core::value_is_nonzero(offset)
        && _php_stream_seek(
            stream,
            offset as zend_off_t,
            (if php_zend_type_core::value_is_positive(offset) {
                0 as ::core::ffi::c_int
            } else {
                2 as ::core::ffi::c_int
            }),
        ) < 0 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to seek to position %ld in the stream\0" as *const u8
                as *const ::core::ffi::c_char,
            offset,
        );
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    contents = _php_stream_copy_to_mem(stream, maxlen as size_t, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(contents.is_null()) {
        let mut __z_4: *mut zval = return_value;
        let mut __s: *mut zend_string = contents;
        (*__z_4).value.str_0 = __s as *mut zend_string;
        (*__z_4).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        let mut __z_5: *mut zval = return_value;
        let mut __s_0: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_5).value.str_0 = __s_0 as *mut zend_string;
        (*__z_5).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    }
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_file_put_contents(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut numbytes: ssize_t = 0 as ssize_t;
    let mut flags: zend_long = 0 as zend_long;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let mut srcstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut mode: [::core::ffi::c_char; 3] =
        ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"wb\0");
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_128: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_128 = 13454018412769612774;
            } else {
                current_block_128 = 5634871135123216486;
            }
        } else {
            current_block_128 = 5634871135123216486;
        }
        match current_block_128 {
            13454018412769612774 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_128 = 13454018412769612774;
                        } else {
                            current_block_128 = 11777552016271000781;
                        }
                    } else {
                        current_block_128 = 11777552016271000781;
                    }
                    match current_block_128 {
                        13454018412769612774 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            zend_parse_arg_zval_deref(
                                _arg,
                                &raw mut data,
                                0 as ::core::ffi::c_int != 0,
                            );
                            _optional = 1 as ::core::ffi::c_int != 0;
                            _i = _i.wrapping_add(1);
                            if _optional {
                                if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                    != 0
                                {
                                    current_block_128 = 13454018412769612774;
                                } else {
                                    current_block_128 = 6033931424626438518;
                                }
                            } else {
                                current_block_128 = 6033931424626438518;
                            }
                            match current_block_128 {
                                13454018412769612774 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_long(
                                        _arg,
                                        &raw mut flags,
                                        &raw mut _dummy,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int
                                        as ::core::ffi::c_long
                                        != 0
                                    {
                                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                            Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                        } else {
                                            Z_EXPECTED_LONG as ::core::ffi::c_int
                                        })
                                            as zend_expected_type;
                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                    } else {
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_128 = 13454018412769612774;
                                            } else {
                                                current_block_128 = 3812947724376655173;
                                            }
                                        } else {
                                            current_block_128 = 3812947724376655173;
                                        }
                                        match current_block_128 {
                                            13454018412769612774 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_resource(
                                                    _arg,
                                                    &raw mut zcontext,
                                                    1 as ::core::ffi::c_int != 0,
                                                )
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    _expected_type = (if 1 as ::core::ffi::c_int
                                                        != 0
                                                    {
                                                        Z_EXPECTED_RESOURCE_OR_NULL
                                                            as ::core::ffi::c_int
                                                    } else {
                                                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                                    })
                                                        as zend_expected_type;
                                                    _error_code = ZPP_ERROR_WRONG_ARG;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if zval_get_type(data) as ::core::ffi::c_int == IS_RESOURCE {
        srcstream = zend_fetch_resource2_ex(
            data,
            b"stream\0" as *const u8 as *const ::core::ffi::c_char,
            php_file_le_stream(),
            php_file_le_pstream(),
        ) as *mut php_stream;
        if php_zend_type_core::ptr_is_absent(srcstream.is_null()) {
            return;
        }
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as zend_long != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    if php_zend_type_core::flags_any_set(flags, PHP_FILE_APPEND as zend_long) {
        mode[0 as ::core::ffi::c_int as usize] = 'a' as i32 as ::core::ffi::c_char;
    } else if php_zend_type_core::flags_any_set(flags, LOCK_EX as zend_long) {
        if !zend_memnstr(
            filename,
            b"://\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            filename.offset(filename_len as isize),
        )
        .is_null()
        {
            if strncasecmp(
                filename,
                b"file://\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) != 0
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Exclusive locks may only be set for regular files\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
        }
        mode[0 as ::core::ffi::c_int as usize] = 'c' as i32 as ::core::ffi::c_char;
    }
    mode[2 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    stream = _php_stream_open_wrapper_ex(
        filename,
        &raw mut mode as *mut ::core::ffi::c_char,
        (if flags & ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long != 0 {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::flags_any_set(flags, LOCK_EX as zend_long)
        && ((if _php_stream_set_option(
            stream,
            PHP_STREAM_OPTION_LOCKING,
            0 as ::core::ffi::c_int,
            PHP_STREAM_LOCK_SUPPORTED as *mut ::core::ffi::c_void,
        ) == 0 as ::core::ffi::c_int
        {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0
            || _php_stream_set_option(
                stream,
                PHP_STREAM_OPTION_LOCKING,
                2 as ::core::ffi::c_int,
                NULL_1,
            ) != 0)
    {
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Exclusive locks are not supported for this stream\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if mode[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'c' as i32 {
        _php_stream_truncate_set_size(stream, 0 as size_t);
    }
    let mut current_block_227: u64;
    match zval_get_type(data) as ::core::ffi::c_int {
        IS_RESOURCE => {
            let mut len: size_t = 0;
            if _php_stream_copy_to_stream_ex(
                srcstream,
                stream,
                -(1 as ::core::ffi::c_int) as size_t,
                &raw mut len,
            ) as ::core::ffi::c_int
                != SUCCESS as ::core::ffi::c_int
            {
                numbytes = -(1 as ::core::ffi::c_int) as ssize_t;
            } else {
                if len > ZEND_LONG_MAX as size_t {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"content truncated from %zu to %lld bytes\0" as *const u8
                            as *const ::core::ffi::c_char,
                        len,
                        ZEND_LONG_MAX,
                    );
                    len = ZEND_LONG_MAX as size_t;
                }
                numbytes = len as ssize_t;
            }
            current_block_227 = 6678684093116635837;
        }
        IS_NULL | IS_LONG | IS_DOUBLE | IS_FALSE | IS_TRUE => {
            if zval_get_type(data) as ::core::ffi::c_int != IS_STRING {
                _convert_to_string(data as *mut zval);
            }
            current_block_227 = 12415516730874320927;
        }
        IS_STRING => {
            current_block_227 = 12415516730874320927;
        }
        IS_ARRAY => {
            if zend_hash_num_elements((*data).value.arr) != 0 {
                let mut bytes_written: ssize_t = 0;
                let mut tmp: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = (*data).value.arr;
                let mut _count: uint32_t = (*__ht).nNumUsed;
                let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
                );
                let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                while php_zend_type_core::value_is_positive(_count) {
                    if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        tmp = _z;
                        let mut t: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                        let mut str: *mut zend_string =
                            zval_get_tmp_string(tmp as *mut zval, &raw mut t);
                        if php_zend_type_core::value_is_nonzero((*str).len) {
                            numbytes =
                                (numbytes as size_t).wrapping_add((*str).len) as ssize_t as ssize_t;
                            bytes_written = _php_stream_write(
                                stream,
                                &raw mut (*str).val as *mut ::core::ffi::c_char,
                                (*str).len,
                            );
                            if bytes_written as size_t != (*str).len {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"Failed to write %zd bytes to %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    (*str).len,
                                    filename,
                                );
                                zend_tmp_string_release(t);
                                numbytes = -(1 as ::core::ffi::c_int) as ssize_t;
                                break;
                            }
                        }
                        zend_tmp_string_release(t);
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
            }
            current_block_227 = 6678684093116635837;
        }
        IS_OBJECT => {
            if !(*(*data).value.obj).handlers.is_null() {
                let mut out: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if zend_std_cast_object_tostring(
                    (*data).value.obj as *mut zend_object,
                    &raw mut out,
                    IS_STRING,
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    numbytes = _php_stream_write(
                        stream,
                        &raw mut (*out.value.str_0).val as *mut ::core::ffi::c_char,
                        (*out.value.str_0).len,
                    );
                    if numbytes != -(1 as ::core::ffi::c_int) as ssize_t
                        && numbytes as size_t != (*out.value.str_0).len
                    {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"Only %zd of %zd bytes written, possibly out of free disk space\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            numbytes,
                            (*out.value.str_0).len,
                        );
                        numbytes = -(1 as ::core::ffi::c_int) as ssize_t;
                    }
                    zval_ptr_dtor_str(&raw mut out);
                    current_block_227 = 6678684093116635837;
                } else {
                    current_block_227 = 3781069527115529338;
                }
            } else {
                current_block_227 = 3781069527115529338;
            }
        }
        _ => {
            current_block_227 = 3781069527115529338;
        }
    }
    match current_block_227 {
        12415516730874320927 => {
            if (*(*data).value.str_0).len != 0 {
                numbytes = _php_stream_write(
                    stream,
                    &raw mut (*(*data).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*data).value.str_0).len,
                );
                if numbytes != -(1 as ::core::ffi::c_int) as ssize_t
                    && numbytes as size_t != (*(*data).value.str_0).len
                {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Only %zd of %zd bytes written, possibly out of free disk space\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        numbytes,
                        (*(*data).value.str_0).len,
                    );
                    numbytes = -(1 as ::core::ffi::c_int) as ssize_t;
                }
            }
        }
        3781069527115529338 => {
            numbytes = -(1 as ::core::ffi::c_int) as ssize_t;
        }
        _ => {}
    }
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
    if php_zend_type_core::value_is_negative(numbytes) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.lval = numbytes as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_file(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut current_block: u64;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut eol_marker: ::core::ffi::c_char = '\n' as i32 as ::core::ffi::c_char;
    let mut flags: zend_long = 0 as zend_long;
    let mut use_include_path: bool = false;
    let mut include_new_line: bool = false;
    let mut skip_blank_lines: bool = false;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let mut target_buf: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 14483658890531361756;
            } else {
                current_block_100 = 13472856163611868459;
            }
        } else {
            current_block_100 = 13472856163611868459;
        }
        match current_block_100 {
            14483658890531361756 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 14483658890531361756;
                        } else {
                            current_block_100 = 2290177392965769716;
                        }
                    } else {
                        current_block_100 = 2290177392965769716;
                    }
                    match current_block_100 {
                        14483658890531361756 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut flags,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 14483658890531361756;
                                    } else {
                                        current_block_100 = 17167606947040001567;
                                    }
                                } else {
                                    current_block_100 = 17167606947040001567;
                                }
                                match current_block_100 {
                                    14483658890531361756 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_resource(
                                            _arg,
                                            &raw mut zcontext,
                                            1 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if flags
        & !(PHP_FILE_USE_INCLUDE_PATH
            | PHP_FILE_IGNORE_NEW_LINES
            | PHP_FILE_SKIP_EMPTY_LINES
            | PHP_FILE_NO_DEFAULT_CONTEXT) as zend_long
        != 0 as zend_long
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be a valid flag value\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    use_include_path = php_zend_type_core::flags_any_set(flags, PHP_FILE_USE_INCLUDE_PATH as zend_long);
    include_new_line = php_zend_type_core::flags_are_clear(flags, PHP_FILE_IGNORE_NEW_LINES as zend_long);
    skip_blank_lines = php_zend_type_core::flags_any_set(flags, PHP_FILE_SKIP_EMPTY_LINES as zend_long);
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if flags & ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as zend_long != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero(use_include_path as ::core::ffi::c_int) {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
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
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.arr = __arr_2 as *mut zend_array;
    (*__z_2).u1.type_info = IS_ARRAY_EX as uint32_t;
    target_buf = _php_stream_copy_to_mem(
        stream,
        -(1 as ::core::ffi::c_int) as size_t,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_present(target_buf.is_null()) {
        s = &raw mut (*target_buf).val as *mut ::core::ffi::c_char;
        e = (&raw mut (*target_buf).val as *mut ::core::ffi::c_char)
            .offset((*target_buf).len as isize);
        p = php_stream_locate_eol(stream, target_buf) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            p = e;
            current_block = 15118692371300437687;
        } else {
            if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_EOL_MAC as uint32_t) {
                eol_marker = '\r' as i32 as ::core::ffi::c_char;
            }
            if include_new_line {
                current_block = 850175865728824115;
            } else {
                loop {
                    let mut windows_eol: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        break;
                    }
                    if p != &raw mut (*target_buf).val as *mut ::core::ffi::c_char
                        && eol_marker as ::core::ffi::c_int == '\n' as i32
                        && *p.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                            == '\r' as i32
                    {
                        windows_eol += 1;
                    }
                    if php_zend_type_core::value_is_nonzero(skip_blank_lines as ::core::ffi::c_int)
                        && p.offset_from(s) as ::core::ffi::c_long
                            - windows_eol as ::core::ffi::c_long
                            == 0
                    {
                        p = p.offset(1);
                        s = p;
                    } else {
                        let fresh8 = i;
                        i = i + 1;
                        add_index_stringl(
                            return_value,
                            fresh8 as zend_ulong,
                            s,
                            (p.offset_from(s) as ::core::ffi::c_long
                                - windows_eol as ::core::ffi::c_long)
                                as size_t,
                        );
                        p = p.offset(1);
                        s = p;
                    }
                    p = memchr(
                        p as *const ::core::ffi::c_void,
                        eol_marker as ::core::ffi::c_int,
                        e.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_absent(p.is_null()) {
                        break;
                    }
                }
                current_block = 14978853949656116236;
            }
        }
        loop {
            match current_block {
                850175865728824115 => {
                    p = p.offset(1);
                    current_block = 15118692371300437687;
                }
                14978853949656116236 => {
                    if !(s != e
                        && (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                            as ::core::ffi::c_int as ::core::ffi::c_long
                            == 0)
                    {
                        break;
                    }
                    p = e;
                    current_block = 15118692371300437687;
                }
                _ => {
                    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0
                    {
                        current_block = 14978853949656116236;
                        continue;
                    }
                    let fresh7 = i;
                    i = i + 1;
                    add_index_stringl(
                        return_value,
                        fresh7 as zend_ulong,
                        s,
                        p.offset_from(s) as ::core::ffi::c_long as size_t,
                    );
                    s = p;
                    p = memchr(
                        p as *const ::core::ffi::c_void,
                        eol_marker as ::core::ffi::c_int,
                        e.offset_from(p) as ::core::ffi::c_long as size_t,
                    ) as *mut ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(p.is_null()) {
                        current_block = 850175865728824115;
                    } else {
                        current_block = 14978853949656116236;
                    }
                }
            }
        }
    }
    if php_zend_type_core::ptr_is_present(target_buf.is_null()) {
        zend_string_free(target_buf as *mut zend_string);
    }
    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
}
#[no_mangle]
pub unsafe extern "C" fn zif_tempnam(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dir_len: size_t = 0;
    let mut prefix_len: size_t = 0;
    let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fd: ::core::ffi::c_int = 0;
    let mut p: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 3736434875406665187;
            } else {
                current_block_70 = 5601891728916014340;
            }
        } else {
            current_block_70 = 5601891728916014340;
        }
        match current_block_70 {
            3736434875406665187 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut dir,
                    &raw mut dir_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 3736434875406665187;
                        } else {
                            current_block_70 = 3689906465960840878;
                        }
                    } else {
                        current_block_70 = 3689906465960840878;
                    }
                    match current_block_70 {
                        3736434875406665187 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut prefix,
                                &raw mut prefix_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    p = php_basename(
        prefix,
        prefix_len,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    if (*p).len >= 64 as size_t {
        *(&raw mut (*p).val as *mut ::core::ffi::c_char)
            .offset(63 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    fd = php_open_temporary_fd_ex(
        dir,
        &raw mut (*p).val as *mut ::core::ffi::c_char,
        &raw mut opened_path,
        PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ALWAYS as uint32_t,
    );
    if fd >= 0 as ::core::ffi::c_int {
        close(fd);
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = opened_path;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    }
    zend_string_release_ex(p as *mut zend_string, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zif_tmpfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    stream = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut __z: *mut zval = return_value;
        (*__z).value.res = (*stream).res;
        (*__z).u1.type_info = IS_RESOURCE_EX as uint32_t;
        (*stream).set___exposed(1 as uint16_t as uint16_t);
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_fopen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut mode_len: size_t = 0;
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 15460309861373144675;
            } else {
                current_block_129 = 15089075282327824602;
            }
        } else {
            current_block_129 = 15089075282327824602;
        }
        match current_block_129 {
            15460309861373144675 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 15460309861373144675;
                        } else {
                            current_block_129 = 1423531122933789233;
                        }
                    } else {
                        current_block_129 = 1423531122933789233;
                    }
                    match current_block_129 {
                        15460309861373144675 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut mode,
                                &raw mut mode_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 15460309861373144675;
                                    } else {
                                        current_block_129 = 851619935621435220;
                                    }
                                } else {
                                    current_block_129 = 851619935621435220;
                                }
                                match current_block_129 {
                                    15460309861373144675 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut use_include_path,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 15460309861373144675;
                                                } else {
                                                    current_block_129 = 5697748000427295508;
                                                }
                                            } else {
                                                current_block_129 = 5697748000427295508;
                                            }
                                            match current_block_129 {
                                                15460309861373144675 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_resource(
                                                        _arg,
                                                        &raw mut zcontext,
                                                        1 as ::core::ffi::c_int != 0,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type =
                                                            (if 1 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_RESOURCE_OR_NULL
                                                                    as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_RESOURCE
                                                                    as ::core::ffi::c_int
                                                            })
                                                                as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    stream = _php_stream_open_wrapper_ex(
        filename,
        mode,
        (if php_zend_type_core::value_is_nonzero(use_include_path as ::core::ffi::c_int) {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.res = (*stream).res;
    (*__z_3).u1.type_info = IS_RESOURCE_EX as uint32_t;
    (*stream).set___exposed(1 as uint16_t as uint16_t);
}
#[no_mangle]
pub unsafe extern "C" fn zif_fclose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_FCLOSE as uint32_t) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"cannot close the provided stream, as it must not be manually closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    _php_stream_free(
        stream,
        64 as ::core::ffi::c_int
            | (if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
                1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int | 16 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int | 2 as ::core::ffi::c_int
            }),
    );
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_popen(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut command: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut command_len: size_t = 0;
    let mut mode_len: size_t = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut posix_mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_70: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_70 = 3736434875406665187;
            } else {
                current_block_70 = 5601891728916014340;
            }
        } else {
            current_block_70 = 5601891728916014340;
        }
        match current_block_70 {
            3736434875406665187 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut command,
                    &raw mut command_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_70 = 3736434875406665187;
                        } else {
                            current_block_70 = 3689906465960840878;
                        }
                    } else {
                        current_block_70 = 3689906465960840878;
                    }
                    match current_block_70 {
                        3736434875406665187 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut mode,
                                &raw mut mode_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    posix_mode = _estrndup(mode, mode_len);
    let mut z: *mut ::core::ffi::c_char = memchr(
        posix_mode as *const ::core::ffi::c_void,
        'b' as i32,
        mode_len,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(z.is_null()) {
        memmove(
            z as *mut ::core::ffi::c_void,
            z.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            mode_len.wrapping_sub(z.offset_from(posix_mode) as ::core::ffi::c_long as size_t),
        );
        mode_len = mode_len.wrapping_sub(1);
    }
    if mode_len > 2 as size_t
        || php_zend_type_core::value_is_one(mode_len)
            && (*posix_mode as ::core::ffi::c_int != 'r' as i32
                && *posix_mode as ::core::ffi::c_int != 'w' as i32)
        || mode_len == 2 as size_t
            && (memcmp(
                posix_mode as *const ::core::ffi::c_void,
                b"rb\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                2 as size_t,
            ) != 0
                && memcmp(
                    posix_mode as *const ::core::ffi::c_void,
                    b"wb\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    2 as size_t,
                ) != 0)
    {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be one of \"r\", \"rb\", \"w\", or \"wb\"\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        _efree(posix_mode as *mut ::core::ffi::c_void);
        return;
    }
    fp = popen(command, posix_mode);
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        php_error_docref2(
            ::core::ptr::null::<::core::ffi::c_char>(),
            command,
            posix_mode,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        _efree(posix_mode as *mut ::core::ffi::c_void);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    stream = _php_stream_fopen_from_pipe(fp, mode);
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        php_error_docref2(
            ::core::ptr::null::<::core::ffi::c_char>(),
            command,
            mode,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        let mut __z_1: *mut zval = return_value;
        (*__z_1).value.res = (*stream).res;
        (*__z_1).u1.type_info = IS_RESOURCE_EX as uint32_t;
        (*stream).set___exposed(1 as uint16_t as uint16_t);
    }
    _efree(posix_mode as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zif_pclose(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_FCLOSE as uint32_t) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"cannot close the provided stream, as it must not be manually closed\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        let mut __z_0: *mut zval = return_value;
        (*__z_0).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    file_globals.pclose_wait = 1 as ::core::ffi::c_int;
    zend_list_close((*stream).res);
    file_globals.pclose_wait = 0 as ::core::ffi::c_int;
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = file_globals.pclose_ret as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_feof(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if _php_stream_eof(stream) {
        (*return_value).u1.type_info = IS_TRUE as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_fgets(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut len: zend_long = 1024 as zend_long;
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut line_len: size_t = 0 as size_t;
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_74: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_74 = 10778260831612459202;
            } else {
                current_block_74 = 15089075282327824602;
            }
        } else {
            current_block_74 = 15089075282327824602;
        }
        match current_block_74 {
            10778260831612459202 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_74 = 10778260831612459202;
                        } else {
                            current_block_74 = 17747245473264231573;
                        }
                    } else {
                        current_block_74 = 17747245473264231573;
                    }
                    match current_block_74 {
                        10778260831612459202 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut len,
                                &raw mut len_is_null,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if len_is_null {
        buf = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut line_len,
        );
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        str = zend_string_finit(buf, line_len, php_zend_type_core::value_is_nonzero(false_0), php_zend_type_core::value_is_nonzero(true_0)) as *mut zend_string;
        _efree(buf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_absent(str.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return;
        }
        let mut __z_1: *mut zval = return_value;
        let mut __s: *mut zend_string = str;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info =
            (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
                IS_INTERNED_STRING_EX
            } else {
                IS_STRING_EX
            }) as uint32_t;
    } else {
        if php_zend_type_core::value_is_nonpositive(len) {
            zend_argument_value_error(
                2 as uint32_t,
                b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        str = zend_string_alloc(len as size_t, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        if _php_stream_get_line(
            stream,
            &raw mut (*str).val as *mut ::core::ffi::c_char,
            len as size_t,
            &raw mut line_len,
        )
        .is_null()
        {
            zend_string_efree(str as *mut zend_string);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        if line_len < (len as size_t).wrapping_div(2 as size_t) {
            str = zend_string_truncate(
                str as *mut zend_string,
                line_len,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        } else {
            (*str).len = line_len;
        }
        let mut __z_2: *mut zval = return_value;
        let mut __s_0: *mut zend_string = str;
        (*__z_2).value.str_0 = __s_0 as *mut zend_string;
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_fgetc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut result: ::core::ffi::c_int = _php_stream_getc(stream);
    if result == EOF {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        let mut _c: ::core::ffi::c_char = result as ::core::ffi::c_char;
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_one_char_string[_c as zend_uchar as usize];
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_fscanf(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut result: ::core::ffi::c_int = 0;
    let mut argc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut format_len: size_t = 0;
    let mut args: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut file_handle: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: size_t = 0;
    let mut what: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = -(1 as ::core::ffi::c_int) as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_81: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_81 = 17688141731389699982;
            } else {
                current_block_81 = 2668756484064249700;
            }
        } else {
            current_block_81 = 2668756484064249700;
        }
        match current_block_81 {
            17688141731389699982 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(
                    _arg,
                    &raw mut file_handle,
                    0 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_81 = 17688141731389699982;
                        } else {
                            current_block_81 = 5891011138178424807;
                        }
                    } else {
                        current_block_81 = 5891011138178424807;
                    }
                    match current_block_81 {
                        17688141731389699982 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut format,
                                &raw mut format_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                let mut _num_varargs: uint32_t =
                                    _num_args.wrapping_sub(_i).wrapping_sub(0 as uint32_t);
                                if (php_zend_type_core::value_is_positive(_num_varargs)) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    args = _real_arg.offset(1 as ::core::ffi::c_int as isize);
                                    argc = _num_varargs as ::core::ffi::c_int;
                                    _i = _i.wrapping_add(_num_varargs);
                                    _real_arg = _real_arg.offset(_num_varargs as isize);
                                } else {
                                    args = ::core::ptr::null_mut::<zval>();
                                    argc = 0 as ::core::ffi::c_int;
                                }
                                if ((*execute_data).This.u1.type_info
                                    & ((1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int)
                                        as uint32_t
                                    != 0) as ::core::ffi::c_int
                                    as ::core::ffi::c_long
                                    != 0
                                {
                                    _error_code = ZPP_ERROR_UNEXPECTED_EXTRA_NAMED;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    what = zend_fetch_resource2(
        (*file_handle).value.res,
        b"File-Handle\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
        php_file_le_pstream(),
    );
    if php_zend_type_core::ptr_is_absent(what.is_null()) {
        return;
    }
    buf = _php_stream_get_line(
        what as *mut php_stream,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as size_t,
        &raw mut len,
    );
    if php_zend_type_core::ptr_is_absent(buf.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    result = php_sscanf_internal(
        buf,
        format,
        argc,
        args,
        0 as ::core::ffi::c_int,
        return_value,
    );
    _efree(buf as *mut ::core::ffi::c_void);
    if SCAN_ERROR_WRONG_PARAM_COUNT == result {
        zend_wrong_param_count();
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_fwrite(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut inputlen: size_t = 0;
    let mut ret: ssize_t = 0;
    let mut num_bytes: size_t = 0;
    let mut maxlen: zend_long = 0 as zend_long;
    let mut maxlen_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_103: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_103 = 14483658890531361756;
            } else {
                current_block_103 = 2668756484064249700;
            }
        } else {
            current_block_103 = 2668756484064249700;
        }
        match current_block_103 {
            14483658890531361756 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_103 = 14483658890531361756;
                        } else {
                            current_block_103 = 13826291924415791078;
                        }
                    } else {
                        current_block_103 = 13826291924415791078;
                    }
                    match current_block_103 {
                        14483658890531361756 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_string(
                                _arg,
                                &raw mut input,
                                &raw mut inputlen,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_103 = 14483658890531361756;
                                    } else {
                                        current_block_103 = 17167606947040001567;
                                    }
                                } else {
                                    current_block_103 = 17167606947040001567;
                                }
                                match current_block_103 {
                                    14483658890531361756 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut maxlen,
                                            &raw mut maxlen_is_null,
                                            1 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if maxlen_is_null {
        num_bytes = inputlen;
    } else if php_zend_type_core::value_is_nonpositive(maxlen) {
        num_bytes = 0 as size_t;
    } else {
        num_bytes = if (maxlen as size_t) < inputlen {
            maxlen as size_t
        } else {
            inputlen
        };
    }
    if php_zend_type_core::value_is_zero(num_bytes) {
        let mut __z_2: *mut zval = return_value;
        (*__z_2).value.lval = 0 as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    ret = _php_stream_write(stream, input, num_bytes);
    if php_zend_type_core::value_is_negative(ret) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_3: *mut zval = return_value;
    (*__z_3).value.lval = ret as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fflush(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ret: ::core::ffi::c_int = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 12497913735442871383;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            12497913735442871383 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ret = _php_stream_flush(stream, 0 as ::core::ffi::c_int);
    if php_zend_type_core::value_is_nonzero(ret) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_rewind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if -(1 as ::core::ffi::c_int) == _php_stream_seek(stream, 0 as zend_off_t, SEEK_SET) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_TRUE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ftell(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut ret: zend_long = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 12497913735442871383;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            12497913735442871383 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    ret = _php_stream_tell(stream) as zend_long;
    if ret == -(1 as ::core::ffi::c_int) as zend_long {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = ret;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fseek(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut offset: zend_long = 0;
    let mut whence: zend_long = SEEK_SET as zend_long;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_103: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_103 = 8140372313878014523;
            } else {
                current_block_103 = 13797916685926291137;
            }
        } else {
            current_block_103 = 13797916685926291137;
        }
        match current_block_103 {
            8140372313878014523 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_103 = 8140372313878014523;
                        } else {
                            current_block_103 = 5141539773904409130;
                        }
                    } else {
                        current_block_103 = 5141539773904409130;
                    }
                    match current_block_103 {
                        8140372313878014523 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut offset,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_103 = 8140372313878014523;
                                    } else {
                                        current_block_103 = 17485376261910781866;
                                    }
                                } else {
                                    current_block_103 = 17485376261910781866;
                                }
                                match current_block_103 {
                                    8140372313878014523 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut whence,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    let mut __z_2: *mut zval = return_value;
    (*__z_2).value.lval =
        _php_stream_seek(stream, offset as zend_off_t, whence as ::core::ffi::c_int) as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_mkdir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dir_len: size_t = 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mode: zend_long = 0o777 as zend_long;
    let mut recursive: bool = 0 as ::core::ffi::c_int != 0;
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 4 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_129: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_129 = 15460309861373144675;
            } else {
                current_block_129 = 15089075282327824602;
            }
        } else {
            current_block_129 = 15089075282327824602;
        }
        match current_block_129 {
            15460309861373144675 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut dir,
                    &raw mut dir_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_129 = 15460309861373144675;
                        } else {
                            current_block_129 = 11793792312832361944;
                        }
                    } else {
                        current_block_129 = 11793792312832361944;
                    }
                    match current_block_129 {
                        15460309861373144675 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut mode,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_129 = 15460309861373144675;
                                    } else {
                                        current_block_129 = 851619935621435220;
                                    }
                                } else {
                                    current_block_129 = 851619935621435220;
                                }
                                match current_block_129 {
                                    15460309861373144675 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_bool(
                                            _arg,
                                            &raw mut recursive,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_BOOL as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_129 = 15460309861373144675;
                                                } else {
                                                    current_block_129 = 5697748000427295508;
                                                }
                                            } else {
                                                current_block_129 = 5697748000427295508;
                                            }
                                            match current_block_129 {
                                                15460309861373144675 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_resource(
                                                        _arg,
                                                        &raw mut zcontext,
                                                        1 as ::core::ffi::c_int != 0,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type =
                                                            (if 1 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_RESOURCE_OR_NULL
                                                                    as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_RESOURCE
                                                                    as ::core::ffi::c_int
                                                            })
                                                                as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    (*return_value).u1.type_info = (if _php_stream_mkdir(
        dir,
        mode as ::core::ffi::c_int,
        (if php_zend_type_core::value_is_nonzero(recursive as ::core::ffi::c_int) {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        context,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_rmdir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dir_len: size_t = 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 17020603795727957434;
            } else {
                current_block_71 = 12147880666119273379;
            }
        } else {
            current_block_71 = 12147880666119273379;
        }
        match current_block_71 {
            17020603795727957434 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut dir,
                    &raw mut dir_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 17020603795727957434;
                        } else {
                            current_block_71 = 13678349939556791712;
                        }
                    } else {
                        current_block_71 = 13678349939556791712;
                    }
                    match current_block_71 {
                        17020603795727957434 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_resource(
                                _arg,
                                &raw mut zcontext,
                                1 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    (*return_value).u1.type_info =
        (if _php_stream_rmdir(dir, 0x8 as ::core::ffi::c_int, context) != 0 {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_readfile(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut size: size_t = 0 as size_t;
    let mut use_include_path: bool = 0 as ::core::ffi::c_int != 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 2904036176499606090;
            } else {
                current_block_100 = 2668756484064249700;
            }
        } else {
            current_block_100 = 2668756484064249700;
        }
        match current_block_100 {
            2904036176499606090 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 2904036176499606090;
                        } else {
                            current_block_100 = 9627623479216730126;
                        }
                    } else {
                        current_block_100 = 9627623479216730126;
                    }
                    match current_block_100 {
                        2904036176499606090 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_bool(
                                _arg,
                                &raw mut use_include_path,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_BOOL_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_BOOL as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 2904036176499606090;
                                    } else {
                                        current_block_100 = 10007731352114176167;
                                    }
                                } else {
                                    current_block_100 = 10007731352114176167;
                                }
                                match current_block_100 {
                                    2904036176499606090 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_resource(
                                            _arg,
                                            &raw mut zcontext,
                                            1 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    stream = _php_stream_open_wrapper_ex(
        filename,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        (if php_zend_type_core::value_is_nonzero(use_include_path as ::core::ffi::c_int) {
            0x1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        context,
    );
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        size = _php_stream_passthru(stream) as size_t;
        _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
        let mut __z_2: *mut zval = return_value;
        (*__z_2).value.lval = size as zend_long;
        (*__z_2).u1.type_info = IS_LONG as uint32_t;
        return;
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_umask(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut mask: zend_long = 0 as zend_long;
    let mut mask_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut oldumask: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 0 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_42: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_42 = 1345366029464561491;
            } else {
                current_block_42 = 224731115979188411;
            }
        } else {
            current_block_42 = 224731115979188411;
        }
        match current_block_42 {
            1345366029464561491 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_long(
                    _arg,
                    &raw mut mask,
                    &raw mut mask_is_null,
                    1 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_LONG as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    oldumask = umask(0o77 as __mode_t) as ::core::ffi::c_int;
    if basic_globals.umask == -(1 as ::core::ffi::c_int) {
        basic_globals.umask = oldumask;
    }
    if mask_is_null {
        umask(oldumask as __mode_t);
    } else {
        umask(mask as ::core::ffi::c_int as __mode_t);
    }
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = oldumask as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fpassthru(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut size: size_t = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 12497913735442871383;
            } else {
                current_block_44 = 13797916685926291137;
            }
        } else {
            current_block_44 = 13797916685926291137;
        }
        match current_block_44 {
            12497913735442871383 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    size = _php_stream_passthru(stream) as size_t;
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.lval = size as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_rename(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut old_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut new_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut old_name_len: size_t = 0;
    let mut new_name_len: size_t = 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 6074735043880891984;
            } else {
                current_block_100 = 5601891728916014340;
            }
        } else {
            current_block_100 = 5601891728916014340;
        }
        match current_block_100 {
            6074735043880891984 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut old_name,
                    &raw mut old_name_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 6074735043880891984;
                        } else {
                            current_block_100 = 3689906465960840878;
                        }
                    } else {
                        current_block_100 = 3689906465960840878;
                    }
                    match current_block_100 {
                        6074735043880891984 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut new_name,
                                &raw mut new_name_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 6074735043880891984;
                                    } else {
                                        current_block_100 = 6033931424626438518;
                                    }
                                } else {
                                    current_block_100 = 6033931424626438518;
                                }
                                match current_block_100 {
                                    6074735043880891984 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_resource(
                                            _arg,
                                            &raw mut zcontext,
                                            1 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    wrapper = php_stream_locate_url_wrapper(
        old_name,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) || php_zend_type_core::ptr_is_absent((*wrapper).wops.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to locate stream wrapper\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*wrapper).wops).rename.is_none() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s wrapper does not support renaming\0" as *const u8 as *const ::core::ffi::c_char,
            if !(*(*wrapper).wops).label.is_null() {
                (*(*wrapper).wops).label
            } else {
                b"Source\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if wrapper
        != php_stream_locate_url_wrapper(
            new_name,
            ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            0 as ::core::ffi::c_int,
        )
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot rename a file across wrapper types\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    (*return_value).u1.type_info = (if (*(*wrapper).wops)
        .rename
        .expect("non-null function pointer")(
        wrapper,
        old_name,
        new_name,
        0 as ::core::ffi::c_int,
        context,
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_unlink(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut wrapper: *mut php_stream_wrapper = ::core::ptr::null_mut::<php_stream_wrapper>();
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_71: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_71 = 11796148217846552555;
            } else {
                current_block_71 = 5601891728916014340;
            }
        } else {
            current_block_71 = 5601891728916014340;
        }
        match current_block_71 {
            11796148217846552555 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 11796148217846552555;
                        } else {
                            current_block_71 = 14945149239039849694;
                        }
                    } else {
                        current_block_71 = 14945149239039849694;
                    }
                    match current_block_71 {
                        11796148217846552555 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_resource(
                                _arg,
                                &raw mut zcontext,
                                1 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    wrapper = php_stream_locate_url_wrapper(
        filename,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(wrapper.is_null()) || php_zend_type_core::ptr_is_absent((*wrapper).wops.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to locate stream wrapper\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if (*(*wrapper).wops).unlink.is_none() {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s does not allow unlinking\0" as *const u8 as *const ::core::ffi::c_char,
            if !(*(*wrapper).wops).label.is_null() {
                (*(*wrapper).wops).label
            } else {
                b"Wrapper\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if (*(*wrapper).wops)
        .unlink
        .expect("non-null function pointer")(
        wrapper, filename, 0x8 as ::core::ffi::c_int, context
    ) != 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fsync(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if if _php_stream_set_option(
        stream,
        PHP_STREAM_OPTION_SYNC_API,
        PHP_STREAM_SYNC_SUPPORTED,
        NULL_1,
    ) == PHP_STREAM_OPTION_RETURN_OK
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't fsync this stream!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info =
        (if _php_stream_sync(stream, 0 as ::core::ffi::c_int != 0) == 0 as ::core::ffi::c_int {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fdatasync(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if if _php_stream_set_option(
        stream,
        PHP_STREAM_OPTION_SYNC_API,
        PHP_STREAM_SYNC_SUPPORTED,
        NULL_1,
    ) == PHP_STREAM_OPTION_RETURN_OK
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't fsync this stream!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info =
        (if _php_stream_sync(stream, 1 as ::core::ffi::c_int != 0) == 0 as ::core::ffi::c_int {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_ftruncate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut size: zend_long = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 10435735846551762309;
            } else {
                current_block_73 = 13797916685926291137;
            }
        } else {
            current_block_73 = 13797916685926291137;
        }
        match current_block_73 {
            10435735846551762309 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_73 = 10435735846551762309;
                        } else {
                            current_block_73 = 5141539773904409130;
                        }
                    } else {
                        current_block_73 = 5141539773904409130;
                    }
                    match current_block_73 {
                        10435735846551762309 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut size,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_negative(size) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if if _php_stream_set_option(
        stream,
        PHP_STREAM_OPTION_TRUNCATE_API,
        PHP_STREAM_TRUNCATE_SUPPORTED,
        NULL_1,
    ) == PHP_STREAM_OPTION_RETURN_OK
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't truncate this stream!\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info =
        (if 0 as ::core::ffi::c_int == _php_stream_truncate_set_size(stream, size as size_t) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_fstat(mut stream: *mut php_stream, mut return_value: *mut zval) {
    let mut stat_ssb: php_stream_statbuf = _php_stream_statbuf {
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
    let mut stat_dev: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_ino: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_mode: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_nlink: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_uid: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_gid: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_rdev: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_size: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_atime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_mtime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_ctime: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_blksize: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_blocks: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut stat_sb_names: [*mut ::core::ffi::c_char; 13] = [
        b"dev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ino\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"mode\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"nlink\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"uid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"gid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"rdev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"size\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"atime\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"mtime\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ctime\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"blksize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"blocks\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    if _php_stream_stat(stream, &raw mut stat_ssb) != 0 {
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
    let mut __z_0: *mut zval = &raw mut stat_dev;
    (*__z_0).value.lval = stat_ssb.sb.st_dev as zend_long;
    (*__z_0).u1.type_info = IS_LONG as uint32_t;
    let mut __z_1: *mut zval = &raw mut stat_ino;
    (*__z_1).value.lval = stat_ssb.sb.st_ino as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
    let mut __z_2: *mut zval = &raw mut stat_mode;
    (*__z_2).value.lval = stat_ssb.sb.st_mode as zend_long;
    (*__z_2).u1.type_info = IS_LONG as uint32_t;
    let mut __z_3: *mut zval = &raw mut stat_nlink;
    (*__z_3).value.lval = stat_ssb.sb.st_nlink as zend_long;
    (*__z_3).u1.type_info = IS_LONG as uint32_t;
    let mut __z_4: *mut zval = &raw mut stat_uid;
    (*__z_4).value.lval = stat_ssb.sb.st_uid as zend_long;
    (*__z_4).u1.type_info = IS_LONG as uint32_t;
    let mut __z_5: *mut zval = &raw mut stat_gid;
    (*__z_5).value.lval = stat_ssb.sb.st_gid as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
    let mut __z_6: *mut zval = &raw mut stat_rdev;
    (*__z_6).value.lval = stat_ssb.sb.st_rdev as zend_long;
    (*__z_6).u1.type_info = IS_LONG as uint32_t;
    let mut __z_7: *mut zval = &raw mut stat_size;
    (*__z_7).value.lval = stat_ssb.sb.st_size as zend_long;
    (*__z_7).u1.type_info = IS_LONG as uint32_t;
    let mut __z_8: *mut zval = &raw mut stat_atime;
    (*__z_8).value.lval = stat_ssb.sb.st_atim.tv_sec as zend_long;
    (*__z_8).u1.type_info = IS_LONG as uint32_t;
    let mut __z_9: *mut zval = &raw mut stat_mtime;
    (*__z_9).value.lval = stat_ssb.sb.st_mtim.tv_sec as zend_long;
    (*__z_9).u1.type_info = IS_LONG as uint32_t;
    let mut __z_10: *mut zval = &raw mut stat_ctime;
    (*__z_10).value.lval = stat_ssb.sb.st_ctim.tv_sec as zend_long;
    (*__z_10).u1.type_info = IS_LONG as uint32_t;
    let mut __z_11: *mut zval = &raw mut stat_blksize;
    (*__z_11).value.lval = stat_ssb.sb.st_blksize as zend_long;
    (*__z_11).u1.type_info = IS_LONG as uint32_t;
    let mut __z_12: *mut zval = &raw mut stat_blocks;
    (*__z_12).value.lval = stat_ssb.sb.st_blocks as zend_long;
    (*__z_12).u1.type_info = IS_LONG as uint32_t;
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_dev,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_ino,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_mode,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_nlink,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_uid,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_gid,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_rdev,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_size,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_atime,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_mtime,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_ctime,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_blksize,
    );
    zend_hash_next_index_insert(
        (*return_value).value.arr as *mut HashTable,
        &raw mut stat_blocks,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[0 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[0 as ::core::ffi::c_int as usize]),
        &raw mut stat_dev,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[1 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[1 as ::core::ffi::c_int as usize]),
        &raw mut stat_ino,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[2 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[2 as ::core::ffi::c_int as usize]),
        &raw mut stat_mode,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[3 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[3 as ::core::ffi::c_int as usize]),
        &raw mut stat_nlink,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[4 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[4 as ::core::ffi::c_int as usize]),
        &raw mut stat_uid,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[5 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[5 as ::core::ffi::c_int as usize]),
        &raw mut stat_gid,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[6 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[6 as ::core::ffi::c_int as usize]),
        &raw mut stat_rdev,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[7 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[7 as ::core::ffi::c_int as usize]),
        &raw mut stat_size,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[8 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[8 as ::core::ffi::c_int as usize]),
        &raw mut stat_atime,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[9 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[9 as ::core::ffi::c_int as usize]),
        &raw mut stat_mtime,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[10 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[10 as ::core::ffi::c_int as usize]),
        &raw mut stat_ctime,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[11 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[11 as ::core::ffi::c_int as usize]),
        &raw mut stat_blksize,
    );
    zend_hash_str_add_new(
        (*return_value).value.arr as *mut HashTable,
        stat_sb_names[12 as ::core::ffi::c_int as usize],
        strlen(stat_sb_names[12 as ::core::ffi::c_int as usize]),
        &raw mut stat_blocks,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zif_fstat(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_44: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_44 = 10150597327160359210;
            } else {
                current_block_44 = 12124785117276362961;
            }
        } else {
            current_block_44 = 12124785117276362961;
        }
        match current_block_44 {
            10150597327160359210 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    php_fstat(stream, return_value);
}
#[no_mangle]
pub unsafe extern "C" fn zif_copy(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut target: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut source_len: size_t = 0;
    let mut target_len: size_t = 0;
    let mut zcontext: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 11995618668192240200;
            } else {
                current_block_100 = 12147880666119273379;
            }
        } else {
            current_block_100 = 12147880666119273379;
        }
        match current_block_100 {
            11995618668192240200 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut source,
                    &raw mut source_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 11995618668192240200;
                        } else {
                            current_block_100 = 14220266465818359136;
                        }
                    } else {
                        current_block_100 = 14220266465818359136;
                    }
                    match current_block_100 {
                        11995618668192240200 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut target,
                                &raw mut target_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 7318352876044315808;
                                    }
                                } else {
                                    current_block_100 = 7318352876044315808;
                                }
                                match current_block_100 {
                                    11995618668192240200 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_resource(
                                            _arg,
                                            &raw mut zcontext,
                                            1 as ::core::ffi::c_int != 0,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_stream_locate_url_wrapper(
        source,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    ) == &raw mut php_plain_files_wrapper
        && php_check_open_basedir(source) != 0
    {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    context = (if php_zend_type_core::ptr_is_present(zcontext.is_null()) {
        zend_fetch_resource_ex(
            zcontext,
            b"Stream-Context\0" as *const u8 as *const ::core::ffi::c_char,
            php_le_stream_context(),
        )
    } else {
        (if 0 as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<php_stream_context>()
        } else if php_zend_type_core::ptr_is_present(file_globals.default_context.is_null()) {
            file_globals.default_context
        } else {
            file_globals.default_context = php_stream_context_alloc();
            file_globals.default_context
        }) as *mut ::core::ffi::c_void
    }) as *mut php_stream_context;
    (*return_value).u1.type_info =
        (if php_copy_file_ctx(source, target, 0 as ::core::ffi::c_int, context)
            as ::core::ffi::c_int
            == SUCCESS as ::core::ffi::c_int
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_copy_file(
    mut src: *const ::core::ffi::c_char,
    mut dest: *const ::core::ffi::c_char,
) -> zend_result {
    return php_copy_file_ctx(
        src,
        dest,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_copy_file_ex(
    mut src: *const ::core::ffi::c_char,
    mut dest: *const ::core::ffi::c_char,
    mut src_flags: ::core::ffi::c_int,
) -> zend_result {
    return php_copy_file_ctx(
        src,
        dest,
        src_flags,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_copy_file_ctx(
    mut src: *const ::core::ffi::c_char,
    mut dest: *const ::core::ffi::c_char,
    mut src_flags: ::core::ffi::c_int,
    mut ctx: *mut php_stream_context,
) -> zend_result {
    let mut current_block: u64;
    let mut srcstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut deststream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut ret: zend_result = FAILURE;
    let mut src_s: php_stream_statbuf = _php_stream_statbuf {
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
    let mut dest_s: php_stream_statbuf = _php_stream_statbuf {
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
    let mut src_stat_flags: ::core::ffi::c_int = if php_zend_type_core::flags_any_set(src_flags, STREAM_DISABLE_OPEN_BASEDIR) {
        PHP_STREAM_URL_STAT_IGNORE_OPEN_BASEDIR
    } else {
        0 as ::core::ffi::c_int
    };
    match _php_stream_stat_path(src, src_stat_flags, &raw mut src_s, ctx) {
        -1 => {}
        0 => {
            if src_s.sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"The first argument to copy() function cannot be a directory\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE;
            }
            match _php_stream_stat_path(dest, 2 as ::core::ffi::c_int, &raw mut dest_s, ctx) {
                -1 => {}
                0 => {
                    current_block = 11650488183268122163;
                    match current_block {
                        8272346234155318962 => return ret,
                        _ => {
                            if dest_s.sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"The second argument to copy() function cannot be a directory\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                return FAILURE;
                            }
                            if php_zend_type_core::value_is_zero(src_s.sb.st_ino) || php_zend_type_core::value_is_zero(dest_s.sb.st_ino) {
                                let mut sp: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                let mut dp: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                let mut res: ::core::ffi::c_int = 0;
                                sp = expand_filepath(
                                    src,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(sp.is_null()) {
                                    return ret;
                                }
                                dp = expand_filepath(
                                    dest,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(dp.is_null()) {
                                    _efree(sp as *mut ::core::ffi::c_void);
                                } else {
                                    res = (strcmp(sp, dp) == 0) as ::core::ffi::c_int;
                                    _efree(sp as *mut ::core::ffi::c_void);
                                    _efree(dp as *mut ::core::ffi::c_void);
                                    if php_zend_type_core::value_is_nonzero(res) {
                                        return ret;
                                    }
                                }
                            } else if src_s.sb.st_ino == dest_s.sb.st_ino
                                && src_s.sb.st_dev == dest_s.sb.st_dev
                            {
                                return ret;
                            }
                        }
                    }
                }
                _ => {
                    current_block = 8272346234155318962;
                    match current_block {
                        8272346234155318962 => return ret,
                        _ => {
                            if dest_s.sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t {
                                php_error_docref(
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    E_WARNING,
                                    b"The second argument to copy() function cannot be a directory\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                return FAILURE;
                            }
                            if php_zend_type_core::value_is_zero(src_s.sb.st_ino) || php_zend_type_core::value_is_zero(dest_s.sb.st_ino) {
                                let mut sp: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                let mut dp: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                let mut res: ::core::ffi::c_int = 0;
                                sp = expand_filepath(
                                    src,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(sp.is_null()) {
                                    return ret;
                                }
                                dp = expand_filepath(
                                    dest,
                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                );
                                if php_zend_type_core::ptr_is_absent(dp.is_null()) {
                                    _efree(sp as *mut ::core::ffi::c_void);
                                } else {
                                    res = (strcmp(sp, dp) == 0) as ::core::ffi::c_int;
                                    _efree(sp as *mut ::core::ffi::c_void);
                                    _efree(dp as *mut ::core::ffi::c_void);
                                    if php_zend_type_core::value_is_nonzero(res) {
                                        return ret;
                                    }
                                }
                            } else if src_s.sb.st_ino == dest_s.sb.st_ino
                                && src_s.sb.st_dev == dest_s.sb.st_dev
                            {
                                return ret;
                            }
                        }
                    }
                }
            }
        }
        _ => return ret,
    }
    srcstream = _php_stream_open_wrapper_ex(
        src,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        src_flags | 0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ctx,
    );
    if php_zend_type_core::ptr_is_absent(srcstream.is_null()) {
        return ret;
    }
    deststream = _php_stream_open_wrapper_ex(
        dest,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ctx,
    );
    if php_zend_type_core::ptr_is_present(deststream.is_null()) {
        ret = _php_stream_copy_to_stream_ex(
            srcstream,
            deststream,
            -(1 as ::core::ffi::c_int) as size_t,
            ::core::ptr::null_mut::<size_t>(),
        );
    }
    _php_stream_free(srcstream, PHP_STREAM_FREE_CLOSE);
    if php_zend_type_core::ptr_is_present(deststream.is_null()) {
        _php_stream_free(deststream, PHP_STREAM_FREE_CLOSE);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fread(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut len: zend_long = 0;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 2 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_73: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_73 = 11052029508375673978;
            } else {
                current_block_73 = 26972500619410423;
            }
        } else {
            current_block_73 = 26972500619410423;
        }
        match current_block_73 {
            11052029508375673978 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_73 = 11052029508375673978;
                        } else {
                            current_block_73 = 7990025728955927862;
                        }
                    } else {
                        current_block_73 = 7990025728955927862;
                    }
                    match current_block_73 {
                        11052029508375673978 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut len,
                                &raw mut _dummy,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::value_is_nonpositive(len) {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    str = php_stream_read_to_str(stream, len as size_t);
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        zval_ptr_dtor_str(return_value as *mut zval);
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_1: *mut zval = return_value;
    let mut __s: *mut zend_string = str;
    (*__z_1).value.str_0 = __s as *mut zend_string;
    (*__z_1).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
}
unsafe extern "C" fn php_fgetcsv_lookup_trailing_spaces(
    mut ptr: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *const ::core::ffi::c_char {
    let mut inc_len: ::core::ffi::c_int = 0;
    let mut last_chars: [::core::ffi::c_uchar; 2] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    while php_zend_type_core::value_is_positive(len) {
        inc_len = if *ptr as ::core::ffi::c_int == '\0' as i32 {
            1 as ::core::ffi::c_int
        } else {
            mblen(ptr, len)
        };
        match inc_len {
            -2 | -1 => {
                inc_len = 1 as ::core::ffi::c_int;
                ({
                    let mut __x: ::core::ffi::c_int =
                        mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t)
                            as ::core::ffi::c_int;
                });
            }
            0 => {
                break;
            }
            1 | _ => {
                last_chars[0 as ::core::ffi::c_int as usize] =
                    last_chars[1 as ::core::ffi::c_int as usize];
                last_chars[1 as ::core::ffi::c_int as usize] = *ptr as ::core::ffi::c_uchar;
            }
        }
        ptr = ptr.offset(inc_len as isize);
        len = len.wrapping_sub(inc_len as size_t);
    }
    's_77: {
        match last_chars[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int {
            10 => {
                if last_chars[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\r' as i32
                {
                    return ptr.offset(-(2 as ::core::ffi::c_int as isize));
                }
            }
            13 => {}
            _ => {
                break 's_77;
            }
        }
        return ptr.offset(-(1 as ::core::ffi::c_int as isize));
    }
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn php_csv_handle_escape_argument(
    mut escape_str: *const zend_string,
    mut arg_num: uint32_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(escape_str.is_null()) {
        if (*escape_str).len > 1 as size_t {
            zend_argument_value_error(
                arg_num,
                b"must be empty or a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return PHP_CSV_ESCAPE_ERROR;
        }
        if (*escape_str).len < 1 as size_t {
            return PHP_CSV_NO_ESCAPE;
        } else {
            return *(&raw const (*escape_str).val as *const ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_int;
        }
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_DEPRECATED,
            b"the $escape parameter must be provided as its default value will change\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return PHP_CSV_ESCAPE_ERROR;
        }
        return '\\' as i32 as ::core::ffi::c_uchar as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zif_fputcsv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut delimiter: ::core::ffi::c_char = ',' as i32 as ::core::ffi::c_char;
    let mut enclosure: ::core::ffi::c_char = '"' as i32 as ::core::ffi::c_char;
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut fields: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ret: ssize_t = 0;
    let mut delimiter_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut enclosure_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut escape_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut delimiter_str_len: size_t = 0 as size_t;
    let mut enclosure_str_len: size_t = 0 as size_t;
    let mut eol_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 6 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_190: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_190 = 9974864727789713748;
            } else {
                current_block_190 = 1109700713171191020;
            }
        } else {
            current_block_190 = 1109700713171191020;
        }
        match current_block_190 {
            9974864727789713748 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_190 = 9974864727789713748;
                        } else {
                            current_block_190 = 1724319918354933278;
                        }
                    } else {
                        current_block_190 = 1724319918354933278;
                    }
                    match current_block_190 {
                        9974864727789713748 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array(
                                _arg,
                                &raw mut fields,
                                0 as ::core::ffi::c_int != 0,
                                0 as ::core::ffi::c_int != 0,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_190 = 9974864727789713748;
                                    } else {
                                        current_block_190 = 3879520548144599102;
                                    }
                                } else {
                                    current_block_190 = 3879520548144599102;
                                }
                                match current_block_190 {
                                    9974864727789713748 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut delimiter_str,
                                            &raw mut delimiter_str_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_190 = 9974864727789713748;
                                                } else {
                                                    current_block_190 = 8656139126282042408;
                                                }
                                            } else {
                                                current_block_190 = 8656139126282042408;
                                            }
                                            match current_block_190 {
                                                9974864727789713748 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_string(
                                                        _arg,
                                                        &raw mut enclosure_str,
                                                        &raw mut enclosure_str_len,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_STRING_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_190 =
                                                                    9974864727789713748;
                                                            } else {
                                                                current_block_190 =
                                                                    850175865728824115;
                                                            }
                                                        } else {
                                                            current_block_190 = 850175865728824115;
                                                        }
                                                        match current_block_190 {
                                                            9974864727789713748 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_str(
                                                                    _arg,
                                                                    &raw mut escape_str,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                )
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long
                                                                    != 0
                                                                {
                                                                    _expected_type = (if 0
                                                                        as ::core::ffi::c_int
                                                                        != 0
                                                                    {
                                                                        Z_EXPECTED_STRING_OR_NULL
                                                                            as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_STRING
                                                                            as ::core::ffi::c_int
                                                                    })
                                                                        as zend_expected_type;
                                                                    _error_code =
                                                                        ZPP_ERROR_WRONG_ARG;
                                                                } else {
                                                                    _i = _i.wrapping_add(1);
                                                                    if _optional {
                                                                        if (_i > _num_args)
                                                                            as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long
                                                                            != 0
                                                                        {
                                                                            current_block_190 =
                                                                                9974864727789713748;
                                                                        } else {
                                                                            current_block_190 = 14217554310789445237;
                                                                        }
                                                                    } else {
                                                                        current_block_190 =
                                                                            14217554310789445237;
                                                                    }
                                                                    match current_block_190 {
                                                                        9974864727789713748 => {}
                                                                        _ => {
                                                                            _real_arg =
                                                                                _real_arg.offset(1);
                                                                            _arg = _real_arg;
                                                                            if !zend_parse_arg_str(
                                                                                _arg,
                                                                                &raw mut eol_str,
                                                                                1 as ::core::ffi::c_int != 0,
                                                                                _i,
                                                                            ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                                            {
                                                                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                                                    Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                                                                } else {
                                                                                    Z_EXPECTED_STRING as ::core::ffi::c_int
                                                                                }) as zend_expected_type;
                                                                                _error_code = ZPP_ERROR_WRONG_ARG;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(delimiter_str.is_null()) {
        if php_zend_type_core::value_is_not_one(delimiter_str_len) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        delimiter = *delimiter_str;
    }
    if php_zend_type_core::ptr_is_present(enclosure_str.is_null()) {
        if php_zend_type_core::value_is_not_one(enclosure_str_len) {
            zend_argument_value_error(
                4 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        enclosure = *enclosure_str;
    }
    let mut escape_char: ::core::ffi::c_int =
        php_csv_handle_escape_argument(escape_str, 5 as uint32_t);
    if escape_char == PHP_CSV_ESCAPE_ERROR {
        return;
    }
    ret = php_fputcsv(stream, fields, delimiter, enclosure, escape_char, eol_str);
    if php_zend_type_core::value_is_negative(ret) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    let mut __z_5: *mut zval = return_value;
    (*__z_5).value.lval = ret as zend_long;
    (*__z_5).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_fputcsv(
    mut stream: *mut php_stream,
    mut fields: *mut zval,
    mut delimiter: ::core::ffi::c_char,
    mut enclosure: ::core::ffi::c_char,
    mut escape_char: ::core::ffi::c_int,
    mut eol_str: *mut zend_string,
) -> ssize_t {
    let mut count: uint32_t = 0;
    let mut i: uint32_t = 0 as uint32_t;
    let mut ret: size_t = 0;
    let mut field_tmp: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut csvline: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    count = zend_hash_num_elements((*fields).value.arr);
    let mut __ht: *const HashTable = (*fields).value.arr;
    let mut _count: uint32_t = (*__ht).nNumUsed;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            field_tmp = _z;
            let mut tmp_field_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut field_str: *mut zend_string =
                zval_get_tmp_string(field_tmp as *mut zval, &raw mut tmp_field_str);
            if !memchr(
                &raw mut (*field_str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                delimiter as ::core::ffi::c_int,
                (*field_str).len,
            )
            .is_null()
                || !memchr(
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    enclosure as ::core::ffi::c_int,
                    (*field_str).len,
                )
                .is_null()
                || escape_char != PHP_CSV_NO_ESCAPE
                    && !memchr(
                        &raw mut (*field_str).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        escape_char,
                        (*field_str).len,
                    )
                    .is_null()
                || !memchr(
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    '\n' as i32,
                    (*field_str).len,
                )
                .is_null()
                || !memchr(
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    '\r' as i32,
                    (*field_str).len,
                )
                .is_null()
                || !memchr(
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    '\t' as i32,
                    (*field_str).len,
                )
                .is_null()
                || !memchr(
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ' ' as i32,
                    (*field_str).len,
                )
                .is_null()
            {
                let mut ch: *mut ::core::ffi::c_char =
                    &raw mut (*field_str).val as *mut ::core::ffi::c_char;
                let mut end: *mut ::core::ffi::c_char = ch.offset((*field_str).len as isize);
                let mut escaped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                smart_str_appendc(&raw mut csvline, enclosure);
                while ch < end {
                    if escape_char != PHP_CSV_NO_ESCAPE && *ch as ::core::ffi::c_int == escape_char
                    {
                        escaped = 1 as ::core::ffi::c_int;
                    } else if php_zend_type_core::value_is_zero(escaped)
                        && *ch as ::core::ffi::c_int == enclosure as ::core::ffi::c_int
                    {
                        smart_str_appendc(&raw mut csvline, enclosure);
                    } else {
                        escaped = 0 as ::core::ffi::c_int;
                    }
                    smart_str_appendc(&raw mut csvline, *ch);
                    ch = ch.offset(1);
                }
                smart_str_appendc(&raw mut csvline, enclosure);
            } else {
                smart_str_append(&raw mut csvline, field_str);
            }
            i = i.wrapping_add(1);
            if i != count {
                smart_str_appendl(&raw mut csvline, &raw mut delimiter, 1 as size_t);
            }
            zend_tmp_string_release(tmp_field_str);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::ptr_is_present(eol_str.is_null()) {
        smart_str_append(&raw mut csvline, eol_str);
    } else {
        smart_str_appendc(&raw mut csvline, '\n' as i32 as ::core::ffi::c_char);
    }
    smart_str_0(&raw mut csvline);
    ret = _php_stream_write(
        stream,
        &raw mut (*csvline.s).val as *mut ::core::ffi::c_char,
        (*csvline.s).len,
    ) as size_t;
    smart_str_free(&raw mut csvline);
    return ret as ssize_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fgetcsv(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut delimiter: ::core::ffi::c_char = ',' as i32 as ::core::ffi::c_char;
    let mut enclosure: ::core::ffi::c_char = '"' as i32 as ::core::ffi::c_char;
    let mut len: zend_long = 0 as zend_long;
    let mut buf_len: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut len_is_null: bool = 1 as ::core::ffi::c_int != 0;
    let mut delimiter_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut delimiter_str_len: size_t = 0 as size_t;
    let mut enclosure_str: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut enclosure_str_len: size_t = 0 as size_t;
    let mut escape_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 5 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_161: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_161 = 3297745280902459415;
            } else {
                current_block_161 = 11194104282611034094;
            }
        } else {
            current_block_161 = 11194104282611034094;
        }
        match current_block_161 {
            3297745280902459415 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !php_stream_zend_parse_arg_into_stream(
                    _arg,
                    &raw mut stream,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _error_code = ZPP_ERROR_FAILURE;
                    if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null()) {
                        _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                            Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                        } else {
                            Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                        }) as zend_expected_type;
                        _error_code = ZPP_ERROR_WRONG_ARG;
                    }
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_161 = 3297745280902459415;
                        } else {
                            current_block_161 = 12829669402821218572;
                        }
                    } else {
                        current_block_161 = 12829669402821218572;
                    }
                    match current_block_161 {
                        3297745280902459415 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut len,
                                &raw mut len_is_null,
                                1 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_LONG as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_161 = 3297745280902459415;
                                    } else {
                                        current_block_161 = 14294131666767243020;
                                    }
                                } else {
                                    current_block_161 = 14294131666767243020;
                                }
                                match current_block_161 {
                                    3297745280902459415 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_string(
                                            _arg,
                                            &raw mut delimiter_str,
                                            &raw mut delimiter_str_len,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        } else {
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                if (_i > _num_args) as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    current_block_161 = 3297745280902459415;
                                                } else {
                                                    current_block_161 = 1677945370889843322;
                                                }
                                            } else {
                                                current_block_161 = 1677945370889843322;
                                            }
                                            match current_block_161 {
                                                3297745280902459415 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_string(
                                                        _arg,
                                                        &raw mut enclosure_str,
                                                        &raw mut enclosure_str_len,
                                                        0 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    )
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_long
                                                        != 0
                                                    {
                                                        _expected_type = (if 0 as ::core::ffi::c_int
                                                            != 0
                                                        {
                                                            Z_EXPECTED_STRING_OR_NULL
                                                                as ::core::ffi::c_int
                                                        } else {
                                                            Z_EXPECTED_STRING as ::core::ffi::c_int
                                                        })
                                                            as zend_expected_type;
                                                        _error_code = ZPP_ERROR_WRONG_ARG;
                                                    } else {
                                                        _i = _i.wrapping_add(1);
                                                        if _optional {
                                                            if (_i > _num_args)
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                current_block_161 =
                                                                    3297745280902459415;
                                                            } else {
                                                                current_block_161 =
                                                                    10661265453436690952;
                                                            }
                                                        } else {
                                                            current_block_161 =
                                                                10661265453436690952;
                                                        }
                                                        match current_block_161 {
                                                            3297745280902459415 => {}
                                                            _ => {
                                                                _real_arg = _real_arg.offset(1);
                                                                _arg = _real_arg;
                                                                if !zend_parse_arg_str(
                                                                    _arg,
                                                                    &raw mut escape_str,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                    _i,
                                                                )
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_long
                                                                    != 0
                                                                {
                                                                    _expected_type = (if 0
                                                                        as ::core::ffi::c_int
                                                                        != 0
                                                                    {
                                                                        Z_EXPECTED_STRING_OR_NULL
                                                                            as ::core::ffi::c_int
                                                                    } else {
                                                                        Z_EXPECTED_STRING
                                                                            as ::core::ffi::c_int
                                                                    })
                                                                        as zend_expected_type;
                                                                    _error_code =
                                                                        ZPP_ERROR_WRONG_ARG;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if php_zend_type_core::ptr_is_present(delimiter_str.is_null()) {
        if php_zend_type_core::value_is_not_one(delimiter_str_len) {
            zend_argument_value_error(
                3 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        delimiter = *delimiter_str.offset(0 as ::core::ffi::c_int as isize);
    }
    if php_zend_type_core::ptr_is_present(enclosure_str.is_null()) {
        if php_zend_type_core::value_is_not_one(enclosure_str_len) {
            zend_argument_value_error(
                4 as uint32_t,
                b"must be a single character\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        enclosure = *enclosure_str.offset(0 as ::core::ffi::c_int as isize);
    }
    let mut escape_char: ::core::ffi::c_int =
        php_csv_handle_escape_argument(escape_str, 5 as uint32_t);
    if escape_char == PHP_CSV_ESCAPE_ERROR {
        return;
    }
    if len_is_null as ::core::ffi::c_int != 0 || php_zend_type_core::value_is_zero(len) {
        len = -(1 as ::core::ffi::c_int) as zend_long;
    } else if php_zend_type_core::value_is_negative(len) || len > ZEND_LONG_MAX as zend_long - 1 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be between 0 and %lld\0" as *const u8 as *const ::core::ffi::c_char,
            ZEND_LONG_MAX - 1,
        );
        return;
    }
    if php_zend_type_core::value_is_negative(len) {
        buf = _php_stream_get_line(
            stream,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as size_t,
            &raw mut buf_len,
        );
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        buf = (if 0 != 0 {
            if len + 1 as zend_long <= 8 as zend_long {
                _emalloc_8()
            } else if len + 1 as zend_long <= 16 as zend_long {
                _emalloc_16()
            } else if len + 1 as zend_long <= 24 as zend_long {
                _emalloc_24()
            } else if len + 1 as zend_long <= 32 as zend_long {
                _emalloc_32()
            } else if len + 1 as zend_long <= 40 as zend_long {
                _emalloc_40()
            } else if len + 1 as zend_long <= 48 as zend_long {
                _emalloc_48()
            } else if len + 1 as zend_long <= 56 as zend_long {
                _emalloc_56()
            } else if len + 1 as zend_long <= 64 as zend_long {
                _emalloc_64()
            } else if len + 1 as zend_long <= 80 as zend_long {
                _emalloc_80()
            } else if len + 1 as zend_long <= 96 as zend_long {
                _emalloc_96()
            } else if len + 1 as zend_long <= 112 as zend_long {
                _emalloc_112()
            } else if len + 1 as zend_long <= 128 as zend_long {
                _emalloc_128()
            } else if len + 1 as zend_long <= 160 as zend_long {
                _emalloc_160()
            } else if len + 1 as zend_long <= 192 as zend_long {
                _emalloc_192()
            } else if len + 1 as zend_long <= 224 as zend_long {
                _emalloc_224()
            } else if len + 1 as zend_long <= 256 as zend_long {
                _emalloc_256()
            } else if len + 1 as zend_long <= 320 as zend_long {
                _emalloc_320()
            } else if len + 1 as zend_long <= 384 as zend_long {
                _emalloc_384()
            } else if len + 1 as zend_long <= 448 as zend_long {
                _emalloc_448()
            } else if len + 1 as zend_long <= 512 as zend_long {
                _emalloc_512()
            } else if len + 1 as zend_long <= 640 as zend_long {
                _emalloc_640()
            } else if len + 1 as zend_long <= 768 as zend_long {
                _emalloc_768()
            } else if len + 1 as zend_long <= 896 as zend_long {
                _emalloc_896()
            } else if len + 1 as zend_long <= 1024 as zend_long {
                _emalloc_1024()
            } else if len + 1 as zend_long <= 1280 as zend_long {
                _emalloc_1280()
            } else if len + 1 as zend_long <= 1536 as zend_long {
                _emalloc_1536()
            } else if len + 1 as zend_long <= 1792 as zend_long {
                _emalloc_1792()
            } else if len + 1 as zend_long <= 2048 as zend_long {
                _emalloc_2048()
            } else if len + 1 as zend_long <= 2560 as zend_long {
                _emalloc_2560()
            } else if len + 1 as zend_long <= 3072 as zend_long {
                _emalloc_3072()
            } else if (len + 1 as zend_long) as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large((len + 1 as zend_long) as size_t)
            } else {
                _emalloc_huge((len + 1 as zend_long) as size_t)
            }
        } else {
            _emalloc((len + 1 as zend_long) as size_t)
        }) as *mut ::core::ffi::c_char;
        if _php_stream_get_line(
            stream,
            buf,
            (len + 1 as zend_long) as size_t,
            &raw mut buf_len,
        )
        .is_null()
        {
            _efree(buf as *mut ::core::ffi::c_void);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    }
    let mut values: *mut HashTable =
        php_fgetcsv(stream, delimiter, enclosure, escape_char, buf_len, buf);
    if php_zend_type_core::ptr_is_absent(values.is_null()) {
        values = php_bc_fgetcsv_empty_line();
    }
    let mut __arr_4: *mut zend_array = values as *mut zend_array;
    let mut __z_4: *mut zval = return_value;
    (*__z_4).value.arr = __arr_4 as *mut zend_array;
    (*__z_4).u1.type_info = IS_ARRAY_EX as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn php_bc_fgetcsv_empty_line() -> *mut HashTable {
    let mut values: *mut HashTable = if 0 != 0 {
        if 1 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(1 as uint32_t)
        }
    } else {
        _zend_new_array(1 as uint32_t)
    };
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.u1.type_info = IS_NULL as uint32_t;
    zend_hash_next_index_insert(values, &raw mut tmp);
    return values;
}
#[no_mangle]
pub unsafe extern "C" fn php_fgetcsv(
    mut stream: *mut php_stream,
    mut delimiter: ::core::ffi::c_char,
    mut enclosure: ::core::ffi::c_char,
    mut escape_char: ::core::ffi::c_int,
    mut buf_len: size_t,
    mut buf: *mut ::core::ffi::c_char,
) -> *mut HashTable {
    let mut current_block: u64;
    let mut temp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut line_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut limit: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp_len: size_t = 0;
    let mut line_end_len: size_t = 0;
    let mut inc_len: ::core::ffi::c_int = 0;
    let mut first_field: bool = php_zend_type_core::value_is_nonzero(true_0);
    ({
        let mut __x: ::core::ffi::c_int =
            mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t) as ::core::ffi::c_int;
    });
    bptr = buf;
    limit = php_fgetcsv_lookup_trailing_spaces(buf, buf_len) as *mut ::core::ffi::c_char;
    line_end = limit;
    line_end_len = buf_len.wrapping_sub(limit.offset_from(buf) as ::core::ffi::c_long as size_t);
    temp_len = buf_len;
    temp = (if 0 != 0 {
        if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if temp_len
            .wrapping_add(line_end_len)
            .wrapping_add(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                temp_len
                    .wrapping_add(line_end_len)
                    .wrapping_add(1 as size_t),
            )
        } else {
            _emalloc_huge(
                temp_len
                    .wrapping_add(line_end_len)
                    .wrapping_add(1 as size_t),
            )
        }
    } else {
        _emalloc(
            temp_len
                .wrapping_add(line_end_len)
                .wrapping_add(1 as size_t),
        )
    }) as *mut ::core::ffi::c_char;
    let mut values: *mut HashTable = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0()
        } else {
            _zend_new_array(0 as uint32_t)
        }
    } else {
        _zend_new_array(0 as uint32_t)
    };
    loop {
        let mut comp_end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut hunk_begin: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut tptr: *mut ::core::ffi::c_char = temp;
        if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            break;
        }
        inc_len = if bptr < limit {
            if *bptr as ::core::ffi::c_int == '\0' as i32 {
                1 as ::core::ffi::c_int
            } else {
                mblen(
                    bptr,
                    limit.offset_from(bptr) as ::core::ffi::c_long as size_t,
                )
            }
        } else {
            0 as ::core::ffi::c_int
        };
        if inc_len == 1 as ::core::ffi::c_int {
            let mut tmp: *mut ::core::ffi::c_char = bptr;
            while *tmp as ::core::ffi::c_int != delimiter as ::core::ffi::c_int
                && *(*__ctype_b_loc())
                    .offset(*tmp as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
            {
                tmp = tmp.offset(1);
            }
            if *tmp as ::core::ffi::c_int == enclosure as ::core::ffi::c_int && tmp < limit {
                bptr = tmp;
            }
        }
        if php_zend_type_core::value_is_nonzero(first_field as ::core::ffi::c_int) && bptr == line_end {
            zend_array_destroy(values);
            values = ::core::ptr::null_mut::<HashTable>();
            break;
        } else {
            first_field = php_zend_type_core::value_is_nonzero(false_0);
            if inc_len != 0 as ::core::ffi::c_int
                && *bptr as ::core::ffi::c_int == enclosure as ::core::ffi::c_int
            {
                let mut state: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                bptr = bptr.offset(1);
                hunk_begin = bptr;
                loop {
                    match inc_len {
                        0 => match state {
                            2 => {
                                current_block = 18432460458700543373;
                                match current_block {
                                    18432460458700543373 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            (bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                - 1 as ::core::ffi::c_long)
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                        break;
                                    }
                                    5990418512739231054 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                    }
                                    _ => {}
                                }
                                if hunk_begin != line_end {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                }
                                tptr = zend_mempcpy(
                                    tptr as *mut ::core::ffi::c_void,
                                    line_end as *const ::core::ffi::c_void,
                                    line_end_len,
                                )
                                    as *mut ::core::ffi::c_char;
                                if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                                    if bptr > limit {
                                        if hunk_begin == bptr {
                                            hunk_begin = hunk_begin.offset(-1);
                                        }
                                        bptr = bptr.offset(-1);
                                    }
                                    break;
                                } else {
                                    let mut new_len: size_t = 0;
                                    let mut new_buf: *mut ::core::ffi::c_char =
                                        _php_stream_get_line(
                                            stream,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            0 as size_t,
                                            &raw mut new_len,
                                        );
                                    if php_zend_type_core::ptr_is_absent(new_buf.is_null()) {
                                        if bptr > limit {
                                            if hunk_begin == bptr {
                                                hunk_begin = hunk_begin.offset(-1);
                                            }
                                            bptr = bptr.offset(-1);
                                        }
                                        break;
                                    } else {
                                        temp_len = temp_len.wrapping_add(new_len);
                                        let mut new_temp: *mut ::core::ffi::c_char =
                                            _erealloc(temp as *mut ::core::ffi::c_void, temp_len)
                                                as *mut ::core::ffi::c_char;
                                        tptr = new_temp
                                            .offset(tptr.offset_from(temp) as ::core::ffi::c_long
                                                as size_t
                                                as isize);
                                        temp = new_temp;
                                        _efree(buf as *mut ::core::ffi::c_void);
                                        buf_len = new_len;
                                        buf = new_buf;
                                        bptr = buf;
                                        hunk_begin = buf;
                                        limit = php_fgetcsv_lookup_trailing_spaces(buf, buf_len)
                                            as *mut ::core::ffi::c_char;
                                        line_end = limit;
                                        line_end_len = buf_len.wrapping_sub(limit.offset_from(buf)
                                            as ::core::ffi::c_long
                                            as size_t);
                                        state = 0 as ::core::ffi::c_int;
                                    }
                                }
                                current_block = 576355610076403033;
                            }
                            1 => {
                                current_block = 5990418512739231054;
                                match current_block {
                                    18432460458700543373 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            (bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                - 1 as ::core::ffi::c_long)
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                        break;
                                    }
                                    5990418512739231054 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                    }
                                    _ => {}
                                }
                                if hunk_begin != line_end {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                }
                                tptr = zend_mempcpy(
                                    tptr as *mut ::core::ffi::c_void,
                                    line_end as *const ::core::ffi::c_void,
                                    line_end_len,
                                )
                                    as *mut ::core::ffi::c_char;
                                if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                                    if bptr > limit {
                                        if hunk_begin == bptr {
                                            hunk_begin = hunk_begin.offset(-1);
                                        }
                                        bptr = bptr.offset(-1);
                                    }
                                    break;
                                } else {
                                    let mut new_len: size_t = 0;
                                    let mut new_buf: *mut ::core::ffi::c_char =
                                        _php_stream_get_line(
                                            stream,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            0 as size_t,
                                            &raw mut new_len,
                                        );
                                    if php_zend_type_core::ptr_is_absent(new_buf.is_null()) {
                                        if bptr > limit {
                                            if hunk_begin == bptr {
                                                hunk_begin = hunk_begin.offset(-1);
                                            }
                                            bptr = bptr.offset(-1);
                                        }
                                        break;
                                    } else {
                                        temp_len = temp_len.wrapping_add(new_len);
                                        let mut new_temp: *mut ::core::ffi::c_char =
                                            _erealloc(temp as *mut ::core::ffi::c_void, temp_len)
                                                as *mut ::core::ffi::c_char;
                                        tptr = new_temp
                                            .offset(tptr.offset_from(temp) as ::core::ffi::c_long
                                                as size_t
                                                as isize);
                                        temp = new_temp;
                                        _efree(buf as *mut ::core::ffi::c_void);
                                        buf_len = new_len;
                                        buf = new_buf;
                                        bptr = buf;
                                        hunk_begin = buf;
                                        limit = php_fgetcsv_lookup_trailing_spaces(buf, buf_len)
                                            as *mut ::core::ffi::c_char;
                                        line_end = limit;
                                        line_end_len = buf_len.wrapping_sub(limit.offset_from(buf)
                                            as ::core::ffi::c_long
                                            as size_t);
                                        state = 0 as ::core::ffi::c_int;
                                    }
                                }
                                current_block = 576355610076403033;
                            }
                            0 => {
                                current_block = 4775909272756257391;
                                match current_block {
                                    18432460458700543373 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            (bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                - 1 as ::core::ffi::c_long)
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                        break;
                                    }
                                    5990418512739231054 => {
                                        tptr = zend_mempcpy(
                                            tptr as *mut ::core::ffi::c_void,
                                            hunk_begin as *const ::core::ffi::c_void,
                                            bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                                as size_t,
                                        )
                                            as *mut ::core::ffi::c_char;
                                        hunk_begin = bptr;
                                    }
                                    _ => {}
                                }
                                if hunk_begin != line_end {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                }
                                tptr = zend_mempcpy(
                                    tptr as *mut ::core::ffi::c_void,
                                    line_end as *const ::core::ffi::c_void,
                                    line_end_len,
                                )
                                    as *mut ::core::ffi::c_char;
                                if php_zend_type_core::ptr_is_absent(stream.is_null()) {
                                    if bptr > limit {
                                        if hunk_begin == bptr {
                                            hunk_begin = hunk_begin.offset(-1);
                                        }
                                        bptr = bptr.offset(-1);
                                    }
                                    break;
                                } else {
                                    let mut new_len: size_t = 0;
                                    let mut new_buf: *mut ::core::ffi::c_char =
                                        _php_stream_get_line(
                                            stream,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                            0 as size_t,
                                            &raw mut new_len,
                                        );
                                    if php_zend_type_core::ptr_is_absent(new_buf.is_null()) {
                                        if bptr > limit {
                                            if hunk_begin == bptr {
                                                hunk_begin = hunk_begin.offset(-1);
                                            }
                                            bptr = bptr.offset(-1);
                                        }
                                        break;
                                    } else {
                                        temp_len = temp_len.wrapping_add(new_len);
                                        let mut new_temp: *mut ::core::ffi::c_char =
                                            _erealloc(temp as *mut ::core::ffi::c_void, temp_len)
                                                as *mut ::core::ffi::c_char;
                                        tptr = new_temp
                                            .offset(tptr.offset_from(temp) as ::core::ffi::c_long
                                                as size_t
                                                as isize);
                                        temp = new_temp;
                                        _efree(buf as *mut ::core::ffi::c_void);
                                        buf_len = new_len;
                                        buf = new_buf;
                                        bptr = buf;
                                        hunk_begin = buf;
                                        limit = php_fgetcsv_lookup_trailing_spaces(buf, buf_len)
                                            as *mut ::core::ffi::c_char;
                                        line_end = limit;
                                        line_end_len = buf_len.wrapping_sub(limit.offset_from(buf)
                                            as ::core::ffi::c_long
                                            as size_t);
                                        state = 0 as ::core::ffi::c_int;
                                    }
                                }
                                current_block = 576355610076403033;
                            }
                            _ => {
                                current_block = 576355610076403033;
                            }
                        },
                        -2 | -1 => {
                            ({
                                let mut __x: ::core::ffi::c_int =
                                    mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t)
                                        as ::core::ffi::c_int;
                            });
                            current_block = 12753477869917924659;
                        }
                        1 => {
                            current_block = 12753477869917924659;
                        }
                        _ => {
                            match state {
                                2 => {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        (bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            - 1 as ::core::ffi::c_long)
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                    break;
                                }
                                1 => {
                                    bptr = bptr.offset(inc_len as isize);
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                    state = 0 as ::core::ffi::c_int;
                                }
                                _ => {
                                    bptr = bptr.offset(inc_len as isize);
                                }
                            }
                            current_block = 576355610076403033;
                        }
                    }
                    match current_block {
                        12753477869917924659 => match state {
                            1 => {
                                bptr = bptr.offset(1);
                                state = 0 as ::core::ffi::c_int;
                            }
                            2 => {
                                if *bptr as ::core::ffi::c_int != enclosure as ::core::ffi::c_int {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        (bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            - 1 as ::core::ffi::c_long)
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    hunk_begin = bptr;
                                    break;
                                } else {
                                    tptr = zend_mempcpy(
                                        tptr as *mut ::core::ffi::c_void,
                                        hunk_begin as *const ::core::ffi::c_void,
                                        bptr.offset_from(hunk_begin) as ::core::ffi::c_long
                                            as size_t,
                                    )
                                        as *mut ::core::ffi::c_char;
                                    bptr = bptr.offset(1);
                                    hunk_begin = bptr;
                                    state = 0 as ::core::ffi::c_int;
                                }
                            }
                            _ => {
                                if *bptr as ::core::ffi::c_int == enclosure as ::core::ffi::c_int {
                                    state = 2 as ::core::ffi::c_int;
                                } else if escape_char != PHP_CSV_NO_ESCAPE
                                    && *bptr as ::core::ffi::c_int == escape_char
                                {
                                    state = 1 as ::core::ffi::c_int;
                                }
                                bptr = bptr.offset(1);
                            }
                        },
                        _ => {}
                    }
                    inc_len = if bptr < limit {
                        if *bptr as ::core::ffi::c_int == '\0' as i32 {
                            1 as ::core::ffi::c_int
                        } else {
                            mblen(
                                bptr,
                                limit.offset_from(bptr) as ::core::ffi::c_long as size_t,
                            )
                        }
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
                loop {
                    match inc_len {
                        0 => {
                            break;
                        }
                        -2 | -1 => {
                            inc_len = 1 as ::core::ffi::c_int;
                            ({
                                let mut __x: ::core::ffi::c_int =
                                    mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t)
                                        as ::core::ffi::c_int;
                            });
                            current_block = 6037888680620377455;
                        }
                        1 => {
                            current_block = 6037888680620377455;
                        }
                        _ => {
                            current_block = 6471821049853688503;
                        }
                    }
                    match current_block {
                        6037888680620377455 => {
                            if *bptr as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                                break;
                            }
                        }
                        _ => {}
                    }
                    bptr = bptr.offset(inc_len as isize);
                    inc_len = if bptr < limit {
                        if *bptr as ::core::ffi::c_int == '\0' as i32 {
                            1 as ::core::ffi::c_int
                        } else {
                            mblen(
                                bptr,
                                limit.offset_from(bptr) as ::core::ffi::c_long as size_t,
                            )
                        }
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
                tptr = zend_mempcpy(
                    tptr as *mut ::core::ffi::c_void,
                    hunk_begin as *const ::core::ffi::c_void,
                    bptr.offset_from(hunk_begin) as ::core::ffi::c_long as size_t,
                ) as *mut ::core::ffi::c_char;
                bptr = bptr.offset(inc_len as isize);
                comp_end = tptr;
            } else {
                hunk_begin = bptr;
                loop {
                    match inc_len {
                        0 => {
                            break;
                        }
                        -2 | -1 => {
                            inc_len = 1 as ::core::ffi::c_int;
                            ({
                                let mut __x: ::core::ffi::c_int =
                                    mblen(::core::ptr::null::<::core::ffi::c_char>(), 0 as size_t)
                                        as ::core::ffi::c_int;
                            });
                            current_block = 15773684958626371099;
                        }
                        1 => {
                            current_block = 15773684958626371099;
                        }
                        _ => {
                            current_block = 7739940392431776979;
                        }
                    }
                    match current_block {
                        15773684958626371099 => {
                            if *bptr as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                                break;
                            }
                        }
                        _ => {}
                    }
                    bptr = bptr.offset(inc_len as isize);
                    inc_len = if bptr < limit {
                        if *bptr as ::core::ffi::c_int == '\0' as i32 {
                            1 as ::core::ffi::c_int
                        } else {
                            mblen(
                                bptr,
                                limit.offset_from(bptr) as ::core::ffi::c_long as size_t,
                            )
                        }
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
                tptr = zend_mempcpy(
                    tptr as *mut ::core::ffi::c_void,
                    hunk_begin as *const ::core::ffi::c_void,
                    bptr.offset_from(hunk_begin) as ::core::ffi::c_long as size_t,
                ) as *mut ::core::ffi::c_char;
                comp_end = php_fgetcsv_lookup_trailing_spaces(
                    temp,
                    tptr.offset_from(temp) as ::core::ffi::c_long as size_t,
                ) as *mut ::core::ffi::c_char;
                if *bptr as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                    bptr = bptr.offset(1);
                }
            }
            *comp_end = '\0' as i32 as ::core::ffi::c_char;
            let mut z_tmp: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut __z: *mut zval = &raw mut z_tmp;
            let mut __s: *mut zend_string = zend_string_init(
                temp,
                comp_end.offset_from(temp) as ::core::ffi::c_long as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
            zend_hash_next_index_insert(values, &raw mut z_tmp);
            if !(inc_len > 0 as ::core::ffi::c_int) {
                break;
            }
        }
    }
    _efree(temp as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        _efree(buf as *mut ::core::ffi::c_void);
    }
    return values;
}
#[no_mangle]
pub unsafe extern "C" fn zif_realpath(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename_len: size_t = 0;
    let mut resolved_path_buff: [::core::ffi::c_char; 4096] = [0; 4096];
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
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
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_41 = 12381812505308290051;
            } else {
                current_block_41 = 26972500619410423;
            }
        } else {
            current_block_41 = 26972500619410423;
        }
        match current_block_41 {
            12381812505308290051 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut filename,
                    &raw mut filename_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if !tsrm_realpath(
        filename,
        &raw mut resolved_path_buff as *mut ::core::ffi::c_char,
    )
    .is_null()
    {
        if php_check_open_basedir(&raw mut resolved_path_buff as *mut ::core::ffi::c_char) != 0 {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        let mut _s: *const ::core::ffi::c_char =
            &raw mut resolved_path_buff as *mut ::core::ffi::c_char;
        let mut __z_0: *mut zval = return_value;
        let mut __s: *mut zend_string =
            zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
        (*__z_0).value.str_0 = __s as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        return;
    } else {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    };
}
pub const PHP_META_HTML401_CHARS: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"-_.:\0") };
#[no_mangle]
pub unsafe extern "C" fn php_next_meta_token(
    mut md: *mut php_meta_tags_data,
) -> php_meta_tags_token {
    let mut ch: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut compliment: ::core::ffi::c_int = 0;
    let mut buff: [::core::ffi::c_char; 8193] = [0; 8193];
    memset(
        &raw mut buff as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (META_DEF_BUFSIZE + 1 as ::core::ffi::c_int) as size_t,
    );
    while php_zend_type_core::value_is_nonzero((*md).ulc)
        || !_php_stream_eof((*md).stream) && {
            ch = _php_stream_getc((*md).stream);
            php_zend_type_core::value_is_nonzero(ch)
        }
    {
        if _php_stream_eof((*md).stream) {
            break;
        }
        if php_zend_type_core::value_is_nonzero((*md).ulc) {
            ch = (*md).lc;
            (*md).ulc = 0 as ::core::ffi::c_int;
        }
        match ch {
            60 => return TOK_OPENTAG,
            62 => return TOK_CLOSETAG,
            61 => return TOK_EQUAL,
            47 => return TOK_SLASH,
            39 | 34 => {
                compliment = ch;
                (*md).token_len = 0 as ::core::ffi::c_int;
                while !_php_stream_eof((*md).stream)
                    && {
                        ch = _php_stream_getc((*md).stream);
                        php_zend_type_core::value_is_nonzero(ch)
                    }
                    && ch != compliment
                    && ch != '<' as i32
                    && ch != '>' as i32
                {
                    let fresh4 = (*md).token_len;
                    (*md).token_len = (*md).token_len + 1;
                    buff[fresh4 as usize] = ch as ::core::ffi::c_char;
                    if (*md).token_len == META_DEF_BUFSIZE {
                        break;
                    }
                }
                if ch == '<' as i32 || ch == '>' as i32 {
                    (*md).ulc = 1 as ::core::ffi::c_int;
                    (*md).lc = ch;
                }
                if php_zend_type_core::value_is_nonzero((*md).in_meta) {
                    (*md).token_data = (if 0 != 0 {
                        if (*md).token_len + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                            _emalloc_8()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 16 as ::core::ffi::c_int
                        {
                            _emalloc_16()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 24 as ::core::ffi::c_int
                        {
                            _emalloc_24()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 32 as ::core::ffi::c_int
                        {
                            _emalloc_32()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 40 as ::core::ffi::c_int
                        {
                            _emalloc_40()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 48 as ::core::ffi::c_int
                        {
                            _emalloc_48()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 56 as ::core::ffi::c_int
                        {
                            _emalloc_56()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 64 as ::core::ffi::c_int
                        {
                            _emalloc_64()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 80 as ::core::ffi::c_int
                        {
                            _emalloc_80()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 96 as ::core::ffi::c_int
                        {
                            _emalloc_96()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 112 as ::core::ffi::c_int
                        {
                            _emalloc_112()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 128 as ::core::ffi::c_int
                        {
                            _emalloc_128()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 160 as ::core::ffi::c_int
                        {
                            _emalloc_160()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 192 as ::core::ffi::c_int
                        {
                            _emalloc_192()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 224 as ::core::ffi::c_int
                        {
                            _emalloc_224()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 256 as ::core::ffi::c_int
                        {
                            _emalloc_256()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 320 as ::core::ffi::c_int
                        {
                            _emalloc_320()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 384 as ::core::ffi::c_int
                        {
                            _emalloc_384()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 448 as ::core::ffi::c_int
                        {
                            _emalloc_448()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 512 as ::core::ffi::c_int
                        {
                            _emalloc_512()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 640 as ::core::ffi::c_int
                        {
                            _emalloc_640()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 768 as ::core::ffi::c_int
                        {
                            _emalloc_768()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 896 as ::core::ffi::c_int
                        {
                            _emalloc_896()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1024 as ::core::ffi::c_int
                        {
                            _emalloc_1024()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1280 as ::core::ffi::c_int
                        {
                            _emalloc_1280()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1536 as ::core::ffi::c_int
                        {
                            _emalloc_1536()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1792 as ::core::ffi::c_int
                        {
                            _emalloc_1792()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 2048 as ::core::ffi::c_int
                        {
                            _emalloc_2048()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 2560 as ::core::ffi::c_int
                        {
                            _emalloc_2560()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 3072 as ::core::ffi::c_int
                        {
                            _emalloc_3072()
                        } else if ((*md).token_len + 1 as ::core::ffi::c_int) as size_t
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                        } else {
                            _emalloc_huge(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                        }
                    } else {
                        _emalloc(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                    }) as *mut ::core::ffi::c_char;
                    memcpy(
                        (*md).token_data as *mut ::core::ffi::c_void,
                        &raw mut buff as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        ((*md).token_len + 1 as ::core::ffi::c_int) as size_t,
                    );
                }
                return TOK_STRING;
            }
            10 | 13 | 9 => {}
            32 => return TOK_SPACE,
            _ => {
                if *(*__ctype_b_loc()).offset(ch as isize) as ::core::ffi::c_int
                    & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
                {
                    (*md).token_len = 0 as ::core::ffi::c_int;
                    let fresh5 = (*md).token_len;
                    (*md).token_len = (*md).token_len + 1;
                    buff[fresh5 as usize] = ch as ::core::ffi::c_char;
                    while !_php_stream_eof((*md).stream)
                        && {
                            ch = _php_stream_getc((*md).stream);
                            php_zend_type_core::value_is_nonzero(ch)
                        }
                        && (*(*__ctype_b_loc()).offset(ch as isize) as ::core::ffi::c_int
                            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int
                            != 0
                            || !strchr(PHP_META_HTML401_CHARS.as_ptr(), ch).is_null())
                    {
                        let fresh6 = (*md).token_len;
                        (*md).token_len = (*md).token_len + 1;
                        buff[fresh6 as usize] = ch as ::core::ffi::c_char;
                        if (*md).token_len == META_DEF_BUFSIZE {
                            break;
                        }
                    }
                    if *(*__ctype_b_loc()).offset(ch as isize) as ::core::ffi::c_int
                        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        == 0
                        && ch != '-' as i32
                    {
                        (*md).ulc = 1 as ::core::ffi::c_int;
                        (*md).lc = ch;
                    }
                    (*md).token_data = (if 0 != 0 {
                        if (*md).token_len + 1 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
                            _emalloc_8()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 16 as ::core::ffi::c_int
                        {
                            _emalloc_16()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 24 as ::core::ffi::c_int
                        {
                            _emalloc_24()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 32 as ::core::ffi::c_int
                        {
                            _emalloc_32()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 40 as ::core::ffi::c_int
                        {
                            _emalloc_40()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 48 as ::core::ffi::c_int
                        {
                            _emalloc_48()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 56 as ::core::ffi::c_int
                        {
                            _emalloc_56()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 64 as ::core::ffi::c_int
                        {
                            _emalloc_64()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 80 as ::core::ffi::c_int
                        {
                            _emalloc_80()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 96 as ::core::ffi::c_int
                        {
                            _emalloc_96()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 112 as ::core::ffi::c_int
                        {
                            _emalloc_112()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 128 as ::core::ffi::c_int
                        {
                            _emalloc_128()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 160 as ::core::ffi::c_int
                        {
                            _emalloc_160()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 192 as ::core::ffi::c_int
                        {
                            _emalloc_192()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 224 as ::core::ffi::c_int
                        {
                            _emalloc_224()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 256 as ::core::ffi::c_int
                        {
                            _emalloc_256()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 320 as ::core::ffi::c_int
                        {
                            _emalloc_320()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 384 as ::core::ffi::c_int
                        {
                            _emalloc_384()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 448 as ::core::ffi::c_int
                        {
                            _emalloc_448()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 512 as ::core::ffi::c_int
                        {
                            _emalloc_512()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 640 as ::core::ffi::c_int
                        {
                            _emalloc_640()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 768 as ::core::ffi::c_int
                        {
                            _emalloc_768()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 896 as ::core::ffi::c_int
                        {
                            _emalloc_896()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1024 as ::core::ffi::c_int
                        {
                            _emalloc_1024()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1280 as ::core::ffi::c_int
                        {
                            _emalloc_1280()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1536 as ::core::ffi::c_int
                        {
                            _emalloc_1536()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 1792 as ::core::ffi::c_int
                        {
                            _emalloc_1792()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 2048 as ::core::ffi::c_int
                        {
                            _emalloc_2048()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 2560 as ::core::ffi::c_int
                        {
                            _emalloc_2560()
                        } else if (*md).token_len + 1 as ::core::ffi::c_int
                            <= 3072 as ::core::ffi::c_int
                        {
                            _emalloc_3072()
                        } else if ((*md).token_len + 1 as ::core::ffi::c_int) as size_t
                            <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                        } else {
                            _emalloc_huge(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                        }
                    } else {
                        _emalloc(((*md).token_len + 1 as ::core::ffi::c_int) as size_t)
                    }) as *mut ::core::ffi::c_char;
                    memcpy(
                        (*md).token_data as *mut ::core::ffi::c_void,
                        &raw mut buff as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        ((*md).token_len + 1 as ::core::ffi::c_int) as size_t,
                    );
                    return TOK_ID;
                } else {
                    return TOK_OTHER;
                }
            }
        }
    }
    return TOK_EOF;
}
#[no_mangle]
pub unsafe extern "C" fn zif_fnmatch(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pattern_len: size_t = 0;
    let mut filename_len: size_t = 0;
    let mut flags: zend_long = 0 as zend_long;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        if _optional {
            if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                current_block_100 = 17372050596571538954;
            } else {
                current_block_100 = 26972500619410423;
            }
        } else {
            current_block_100 = 26972500619410423;
        }
        match current_block_100 {
            17372050596571538954 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_path(
                    _arg,
                    &raw mut pattern,
                    &raw mut pattern_len,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_PATH as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_100 = 17372050596571538954;
                        } else {
                            current_block_100 = 16738040538446813684;
                        }
                    } else {
                        current_block_100 = 16738040538446813684;
                    }
                    match current_block_100 {
                        17372050596571538954 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_path(
                                _arg,
                                &raw mut filename,
                                &raw mut filename_len,
                                0 as ::core::ffi::c_int != 0,
                                _i,
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                    Z_EXPECTED_PATH_OR_NULL as ::core::ffi::c_int
                                } else {
                                    Z_EXPECTED_PATH as ::core::ffi::c_int
                                })
                                    as zend_expected_type;
                                _error_code = ZPP_ERROR_WRONG_ARG;
                            } else {
                                _optional = 1 as ::core::ffi::c_int != 0;
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_100 = 17372050596571538954;
                                    } else {
                                        current_block_100 = 479107131381816815;
                                    }
                                } else {
                                    current_block_100 = 479107131381816815;
                                }
                                match current_block_100 {
                                    17372050596571538954 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        if !zend_parse_arg_long(
                                            _arg,
                                            &raw mut flags,
                                            &raw mut _dummy,
                                            0 as ::core::ffi::c_int != 0,
                                            _i,
                                        )
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                        {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_LONG_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_LONG as ::core::ffi::c_int
                                            })
                                                as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    if filename_len >= MAXPATHLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Filename exceeds the maximum allowed length of %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXPATHLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if pattern_len >= MAXPATHLEN as size_t {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Pattern exceeds the maximum allowed length of %d characters\0" as *const u8
                as *const ::core::ffi::c_char,
            MAXPATHLEN,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    (*return_value).u1.type_info = (if fnmatch(pattern, filename, flags as ::core::ffi::c_int) == 0
    {
        IS_TRUE
    } else {
        IS_FALSE
    }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_sys_get_temp_dir(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    if (php_zend_type_core::value_is_nonzero((*execute_data).This.u2.num_args)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        zend_wrong_parameters_none_error();
        return;
    }
    let mut _s: *const ::core::ffi::c_char =
        php_get_temporary_directory() as *mut ::core::ffi::c_char;
    let mut __z: *mut zval = return_value;
    let mut __s: *mut zend_string =
        zend_string_init(_s, strlen(_s), 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
}
pub const PHP_STREAM_FLAG_EOL_MAC: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_FCLOSE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn php_stream_zend_parse_arg_into_stream(
    mut arg: *mut zval,
    mut destination_stream_ptr: *mut *mut php_stream,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 9 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut res: *mut zend_resource = (*arg).value.res;
        if ((*res).type_0 == php_file_le_stream() || (*res).type_0 == php_file_le_pstream())
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            *destination_stream_ptr = (*res).ptr as *mut php_stream;
            return php_zend_type_core::value_is_nonzero(true_0);
        } else {
            zend_argument_type_error(
                arg_num,
                b"must be an open stream resource\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return php_zend_type_core::value_is_nonzero(false_0);
        }
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *destination_stream_ptr = ::core::ptr::null_mut::<php_stream>();
    } else {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    return php_zend_type_core::value_is_nonzero(true_0);
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_URL_STAT_IGNORE_OPEN_BASEDIR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_LOCKING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const PHP_STREAM_LOCK_SUPPORTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_TRUNCATE_API: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const PHP_STREAM_TRUNCATE_SUPPORTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_SYNC_API: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const PHP_STREAM_SYNC_SUPPORTED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_COPY_ALL: size_t = -(1 as ::core::ffi::c_int) as size_t;
pub const STREAM_DISABLE_OPEN_BASEDIR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LOCK_SH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_UN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_LOCK_UN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_FALLBACK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_EXPLICIT_DIR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ALWAYS: ::core::ffi::c_int =
    PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_FALLBACK | PHP_TMP_FILE_OPEN_BASEDIR_CHECK_ON_EXPLICIT_DIR;
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 2282051215308871140;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 2282051215308871140;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        2282051215308871140 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return php_zend_type_core::value_is_nonzero(true_0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_ex(
    mut dest: *mut smart_str,
    mut src: *const zend_string,
    mut persistent: bool,
) {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_append(mut dest: *mut smart_str, mut src: *const zend_string) {
    smart_str_append_ex(dest, src, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
pub const PHP_SOCK_CHUNK_SIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const PHP_CSV_NO_ESCAPE: ::core::ffi::c_int = EOF;
pub const PHP_CSV_ESCAPE_ERROR: ::core::ffi::c_int = -(500 as ::core::ffi::c_int);
pub const META_DEF_BUFSIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const PHP_FILE_USE_INCLUDE_PATH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_FILE_IGNORE_NEW_LINES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_FILE_SKIP_EMPTY_LINES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_FILE_APPEND: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const PHP_FILE_NO_DEFAULT_CONTEXT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const SCAN_ERROR_EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SCAN_ERROR_INVALID_FORMAT: ::core::ffi::c_int = SCAN_ERROR_EOF - 1 as ::core::ffi::c_int;
pub const SCAN_ERROR_WRONG_PARAM_COUNT: ::core::ffi::c_int =
    SCAN_ERROR_INVALID_FORMAT - 1 as ::core::ffi::c_int;
pub const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_add_global_constant_attribute(
    mut c: *mut zend_constant,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    let mut flags: uint32_t = (if (*c).value.u2.constant_flags >> 8 as ::core::ffi::c_int
        == PHP_USER_CONSTANT as uint32_t
    {
        0 as ::core::ffi::c_int
    } else {
        ZEND_ATTRIBUTE_PERSISTENT
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*c).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
}
pub unsafe extern "C" fn register_file_symbols(mut module_number: ::core::ffi::c_int) {
    zend_register_long_constant(
        b"SEEK_SET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SEEK_CUR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"SEEK_END\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LOCK_SH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LOCK_EX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LOCK_UN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"LOCK_NB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_CONNECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_AUTH_REQUIRED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        3 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_AUTH_RESULT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t).wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_MIME_TYPE_IS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_FILE_SIZE_IS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        5 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_REDIRECTED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        6 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_PROGRESS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t).wrapping_sub(1 as size_t),
        7 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_FAILURE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        9 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_COMPLETED\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t).wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_RESOLVE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_SEVERITY_INFO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_SEVERITY_WARN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_NOTIFY_SEVERITY_ERR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_FILTER_READ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        0x1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_FILTER_WRITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        0x2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_FILTER_ALL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CLIENT_PERSISTENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CLIENT_ASYNC_CONNECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CLIENT_CONNECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_ANY_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_ANY_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv2_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv2_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv3_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv3_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv23_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv23_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLS_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLS_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_0_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_1_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_2_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_3_CLIENT as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_ANY_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_ANY_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv2_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv2_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv3_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv3_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_SSLv23_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv23_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLS_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLS_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_0_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_0_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_1_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_1_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_2_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_2_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_METHOD_TLSv1_3_SERVER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_3_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_PROTO_SSLv3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_SSLv3_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_PROTO_TLSv1_0\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_0_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_PROTO_TLSv1_1\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_1_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_PROTO_TLSv1_2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_2_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_CRYPTO_PROTO_TLSv1_3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_CRYPTO_METHOD_TLSv1_3_SERVER as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SHUT_RD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_SHUT_RD as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SHUT_WR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_SHUT_WR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SHUT_RDWR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_SHUT_RDWR as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_PF_INET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        2 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_PF_INET6\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        10 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_PF_UNIX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t).wrapping_sub(1 as size_t),
        1 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IPPROTO_IP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        IPPROTO_IP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IPPROTO_TCP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        IPPROTO_TCP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IPPROTO_UDP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        IPPROTO_UDP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IPPROTO_ICMP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t).wrapping_sub(1 as size_t),
        IPPROTO_ICMP as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_IPPROTO_RAW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        IPPROTO_RAW as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SOCK_STREAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        SOCK_STREAM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SOCK_DGRAM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t).wrapping_sub(1 as size_t),
        SOCK_DGRAM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SOCK_RAW\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        SOCK_RAW as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SOCK_SEQPACKET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        SOCK_SEQPACKET as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SOCK_RDM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t).wrapping_sub(1 as size_t),
        SOCK_RDM as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_PEEK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_PEEK as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_OOB\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        STREAM_OOB as ::core::ffi::c_int as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SERVER_BIND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t).wrapping_sub(1 as size_t),
        4 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"STREAM_SERVER_LISTEN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        8 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FILE_USE_INCLUDE_PATH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FILE_IGNORE_NEW_LINES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FILE_SKIP_EMPTY_LINES\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FILE_APPEND\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FILE_NO_DEFAULT_CONTEXT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut const_FILE_TEXT: *mut zend_constant = zend_register_long_constant(
        b"FILE_TEXT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        module_number,
    );
    let mut const_FILE_BINARY: *mut zend_constant = zend_register_long_constant(
        b"FILE_BINARY\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t).wrapping_sub(1 as size_t),
        0 as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FNM_NOESCAPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FNM_PATHNAME\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FNM_PERIOD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    zend_register_long_constant(
        b"FNM_CASEFOLD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as size_t).wrapping_sub(1 as size_t),
        ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) as zend_long,
        (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int,
        module_number,
    );
    let mut attribute_Deprecated_const_FILE_TEXT_0: *mut zend_attribute =
        zend_add_global_constant_attribute(
            const_FILE_TEXT,
            *zend_known_strings
                .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
                as *mut zend_string,
            2 as uint32_t,
        );
    let mut __z: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_FILE_TEXT_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .value;
    let mut __s: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_1 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh0 = (*(&raw mut (*attribute_Deprecated_const_FILE_TEXT_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_const_FILE_TEXT_0_arg1_str: *mut zend_string = zend_string_init(
        b"as the constant has no effect\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"as the constant has no effect\0" as *const u8 as *const ::core::ffi::c_char),
        1 as ::core::ffi::c_int != 0,
    )
        as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attribute_Deprecated_const_FILE_TEXT_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .value;
    let mut __s_0: *mut zend_string = attribute_Deprecated_const_FILE_TEXT_0_arg1_str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh1 = (*(&raw mut (*attribute_Deprecated_const_FILE_TEXT_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh1 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut attribute_Deprecated_const_FILE_BINARY_0: *mut zend_attribute =
        zend_add_global_constant_attribute(
            const_FILE_BINARY,
            *zend_known_strings
                .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
                as *mut zend_string,
            2 as uint32_t,
        );
    let mut __z_1: *mut zval =
        &raw mut (*(&raw mut (*attribute_Deprecated_const_FILE_BINARY_0).args
            as *mut zend_attribute_arg)
            .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_1: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_8_DOT_1 as ::core::ffi::c_int as isize)
        as *mut zend_string;
    (*__z_1).value.str_0 = __s_1 as *mut zend_string;
    (*__z_1).u1.type_info =
        (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_1).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    let ref mut fresh2 = (*(&raw mut (*attribute_Deprecated_const_FILE_BINARY_0).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
    .name;
    *fresh2 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_2: *mut zval =
        &raw mut (*(&raw mut (*attribute_Deprecated_const_FILE_BINARY_0).args
            as *mut zend_attribute_arg)
            .offset(1 as ::core::ffi::c_int as isize))
        .value;
    let mut __s_2: *mut zend_string = attribute_Deprecated_const_FILE_TEXT_0_arg1_str;
    (*__z_2).value.str_0 = __s_2 as *mut zend_string;
    if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_2).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        (*__z_2).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_2).gc);
        (*__z_2).u1.type_info = IS_STRING_EX as uint32_t;
    }
    let ref mut fresh3 = (*(&raw mut (*attribute_Deprecated_const_FILE_BINARY_0).args
        as *mut zend_attribute_arg)
        .offset(1 as ::core::ffi::c_int as isize))
    .name;
    *fresh3 = *zend_known_strings.offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize)
        as *mut zend_string;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_1: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_DEPRECATED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_long;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"user_agent\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut file_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"from\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg1: 40 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut file_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            displayer: None,
            value_length: (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"default_socket_timeout\0" as *const u8 as *const ::core::ffi::c_char,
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
            mh_arg2: &raw mut file_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"60\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: None,
            value_length: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint32_t,
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"auto_detect_line_endings\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                OnUpdateAutoDetectLineEndings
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
            mh_arg2: &raw mut file_globals as *mut ::core::ffi::c_void,
            mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            value: b"0\0" as *const u8 as *const ::core::ffi::c_char,
            displayer: Some(
                zend_ini_boolean_displayer_cb
                    as unsafe extern "C" fn(*mut zend_ini_entry, ::core::ffi::c_int) -> (),
            ),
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
