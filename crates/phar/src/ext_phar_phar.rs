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
pub struct php_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn time(__timer: *mut time_t) -> time_t;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    static mut zend_stream_open_function: Option<
        unsafe extern "C" fn(*mut zend_file_handle) -> zend_result,
    >;
    static mut zend_resolve_path: Option<
        unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    >;
    static mut zend_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >;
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
    fn zend_ini_boolean_displayer_cb(
        ini_entry: *mut zend_ini_entry,
        type_0: ::core::ffi::c_int,
    );
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn zend_strndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_stream_init_filename_ex(
        handle: *mut zend_file_handle,
        filename: *mut zend_string,
    );
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
    static zend_toupper_map: [::core::ffi::c_uchar; 256];
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_init_rsrc_list();
    fn zend_get_constant_str(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut zval;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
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
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_tell(stream: *const php_stream) -> zend_off_t;
    fn _php_stream_read(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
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
    fn _php_stream_stat_path(
        path: *const ::core::ffi::c_char,
        flags: ::core::ffi::c_int,
        ssb: *mut php_stream_statbuf,
        context: *mut php_stream_context,
    ) -> ::core::ffi::c_int;
    fn _php_stream_copy_to_stream_ex(
        src: *mut php_stream,
        dest: *mut php_stream,
        maxlen: size_t,
        len: *mut size_t,
    ) -> zend_result;
    fn php_register_url_stream_wrapper(
        protocol: *const ::core::ffi::c_char,
        wrapper: *const php_stream_wrapper,
    ) -> zend_result;
    fn php_unregister_url_stream_wrapper(
        protocol: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    fn _php_stream_filter_append(
        chain: *mut php_stream_filter_chain,
        filter: *mut php_stream_filter,
    );
    fn _php_stream_filter_flush(
        filter: *mut php_stream_filter,
        finish: bool,
    ) -> zend_result;
    fn php_stream_filter_remove(
        filter: *mut php_stream_filter,
        call_dtor: bool,
    ) -> *mut php_stream_filter;
    fn php_stream_filter_free(filter: *mut php_stream_filter);
    fn php_stream_filter_create(
        filtername: *const ::core::ffi::c_char,
        filterparams: *mut zval,
        persistent: uint8_t,
    ) -> *mut php_stream_filter;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_clean(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_graceful_reverse_destroy(ht: *mut HashTable);
    fn zend_hash_apply(ht: *mut HashTable, apply_func: apply_func_t);
    fn zend_hash_apply_with_argument(
        ht: *mut HashTable,
        apply_func: apply_func_arg_t,
        _: *mut ::core::ffi::c_void,
    );
    fn zend_hash_del(ht: *mut HashTable, key: *mut zend_string) -> zend_result;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn phar_object_init();
    fn phar_free_alias(
        phar: *mut phar_archive_data,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
    ) -> zend_result;
    fn phar_get_archive(
        archive: *mut *mut phar_archive_data,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_verify_signature(
        fp: *mut php_stream,
        end_of_phar: size_t,
        sig_type: uint32_t,
        sig: *mut ::core::ffi::c_char,
        sig_len: size_t,
        fname: *mut ::core::ffi::c_char,
        signature: *mut *mut ::core::ffi::c_char,
        signature_len: *mut size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_create_signature(
        phar: *mut phar_archive_data,
        fp: *mut php_stream,
        signature: *mut *mut ::core::ffi::c_char,
        signature_length: *mut size_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_compress_filter(
        entry: *mut phar_entry_info,
        return_unknown: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn phar_add_virtual_dirs(
        phar: *mut phar_archive_data,
        filename: *mut ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn phar_find_in_include_path(
        file: *mut zend_string,
        pphar: *mut *mut phar_archive_data,
    ) -> *mut zend_string;
    fn phar_open_jit(
        phar: *mut phar_archive_data,
        entry: *mut phar_entry_info,
        error: *mut *mut ::core::ffi::c_char,
    ) -> *mut phar_entry_info;
    fn phar_seek_efp(
        entry: *mut phar_entry_info,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
        position: zend_off_t,
        follow_links: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn phar_get_efp(
        entry: *mut phar_entry_info,
        follow_links: ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn phar_open_archive_fp(phar: *mut phar_archive_data) -> zend_result;
    fn phar_is_tar(
        buf: *mut ::core::ffi::c_char,
        fname: *mut ::core::ffi::c_char,
    ) -> bool;
    fn phar_parse_tarfile(
        fp: *mut php_stream,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        pphar: *mut *mut phar_archive_data,
        compression: uint32_t,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_open_or_create_tar(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        is_data: ::core::ffi::c_int,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn phar_tar_flush(
        phar: *mut phar_archive_data,
        user_stub: *mut zend_string,
        is_default_stub: bool,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_parse_zipfile(
        fp: *mut php_stream,
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_open_or_create_zip(
        fname: *mut ::core::ffi::c_char,
        fname_len: size_t,
        alias: *mut ::core::ffi::c_char,
        alias_len: size_t,
        is_data: ::core::ffi::c_int,
        options: uint32_t,
        pphar: *mut *mut phar_archive_data,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn phar_zip_flush(
        archive: *mut phar_archive_data,
        user_stub: *mut zend_string,
        is_default_stub: bool,
        error: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static php_stream_phar_wrapper: php_stream_wrapper;
    static mut sapi_module: sapi_module_struct;
    fn phar_release_functions();
    fn phar_intercept_functions_init();
    fn phar_intercept_functions_shutdown();
    fn phar_save_orig_functions();
    fn phar_restore_orig_functions();
    fn php_crc32_stream_bulk_update(
        crc: *mut uint32_t,
        fp: *mut php_stream,
        nr: size_t,
    ) -> zend_result;
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn php_var_serialize(
        buf: *mut smart_str,
        struc: *mut zval,
        data: *mut php_serialize_data_t,
    );
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    fn php_unserialize_with_options(
        return_value: *mut zval,
        buf: *const ::core::ffi::c_char,
        buf_len: size_t,
        options: *mut HashTable,
        function_name: *const ::core::ffi::c_char,
    );
    fn php_stristr(
        s: *const ::core::ffi::c_char,
        t: *const ::core::ffi::c_char,
        s_len: size_t,
        t_len: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn php_info_print_table_row(num_cols: ::core::ffi::c_int, ...);
    fn php_info_print_table_start();
    fn php_info_print_table_end();
    fn php_info_print_box_start(bg: ::core::ffi::c_int);
    fn php_info_print_box_end();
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
pub type zend_string_init_interned_func_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string,
>;
pub type apply_func_t = Option<unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int>;
pub type apply_func_arg_t = Option<
    unsafe extern "C" fn(*mut zval, *mut ::core::ffi::c_void) -> ::core::ffi::c_int,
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
pub type zend_module_dep = _zend_module_dep;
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
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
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
pub struct _phar_zip_file_header {
    pub signature: [::core::ffi::c_char; 4],
    pub zipversion: [::core::ffi::c_char; 2],
    pub flags: [::core::ffi::c_char; 2],
    pub compressed: [::core::ffi::c_char; 2],
    pub timestamp: [::core::ffi::c_char; 2],
    pub datestamp: [::core::ffi::c_char; 2],
    pub crc32: [::core::ffi::c_char; 4],
    pub compsize: [::core::ffi::c_char; 4],
    pub uncompsize: [::core::ffi::c_char; 4],
    pub filename_len: [::core::ffi::c_char; 2],
    pub extra_len: [::core::ffi::c_char; 2],
}
pub type phar_zip_file_header = _phar_zip_file_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_zip_file_datadesc {
    pub signature: [::core::ffi::c_char; 4],
    pub crc32: [::core::ffi::c_char; 4],
    pub compsize: [::core::ffi::c_char; 4],
    pub uncompsize: [::core::ffi::c_char; 4],
}
pub type phar_zip_data_desc = _phar_zip_file_datadesc;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_fp {
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub manifest: *mut phar_entry_fp_info,
}
pub type phar_entry_fp_info = _phar_entry_fp_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_fp_info {
    pub fp_type: phar_fp_type,
    pub offset: zend_long,
}
pub type phar_fp_type = ::core::ffi::c_uint;
pub const PHAR_TMP: phar_fp_type = 3;
pub const PHAR_MOD: phar_fp_type = 2;
pub const PHAR_UFP: phar_fp_type = 1;
pub const PHAR_FP: phar_fp_type = 0;
pub type phar_entry_fp = _phar_entry_fp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_archive_data {
    pub fname: *mut ::core::ffi::c_char,
    pub fname_len: uint32_t,
    pub ext: *mut ::core::ffi::c_char,
    pub ext_len: uint32_t,
    pub alias: *mut ::core::ffi::c_char,
    pub alias_len: uint32_t,
    pub version: [::core::ffi::c_char; 12],
    pub halt_offset: size_t,
    pub manifest: HashTable,
    pub virtual_dirs: HashTable,
    pub mounted_dirs: HashTable,
    pub flags: uint32_t,
    pub min_timestamp: uint32_t,
    pub max_timestamp: uint32_t,
    pub fp: *mut php_stream,
    pub ufp: *mut php_stream,
    pub fp_refs: *mut HashTable,
    pub refcount: ::core::ffi::c_int,
    pub sig_flags: uint32_t,
    pub sig_len: uint32_t,
    pub signature: *mut ::core::ffi::c_char,
    pub metadata_tracker: phar_metadata_tracker,
    pub phar_pos: uint32_t,
    pub is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 2],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_archive_data {
    pub fn is_temporary_alias(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_temporary_alias(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_writeable(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_writeable(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_brandnew(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_brandnew(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn donotflush(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_donotflush(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_data(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_data(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_temporary_alias_is_modified_is_writeable_is_brandnew_donotflush_is_zip_is_tar_is_data_is_persistent = bits.to_le_bytes();
    }
}
pub type phar_metadata_tracker = _phar_metadata_tracker;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_metadata_tracker {
    pub val: zval,
    pub str_0: *mut zend_string,
}
pub type phar_archive_data = _phar_archive_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phar_globals {
    pub phar_persist_map: HashTable,
    pub phar_fname_map: HashTable,
    pub cached_fp: *mut phar_entry_fp,
    pub phar_alias_map: HashTable,
    pub phar_SERVER_mung_list: ::core::ffi::c_int,
    pub cache_list: *mut ::core::ffi::c_char,
    pub readonly: bool,
    pub manifest_cached: bool,
    pub persist: bool,
    pub has_zlib: bool,
    pub has_bz2: bool,
    pub readonly_orig: bool,
    pub require_hash_orig: bool,
    pub intercepted: bool,
    pub request_init: bool,
    pub require_hash: bool,
    pub request_done: bool,
    pub request_ends: bool,
    pub orig_fopen: zif_handler,
    pub orig_file_get_contents: zif_handler,
    pub orig_is_file: zif_handler,
    pub orig_is_link: zif_handler,
    pub orig_is_dir: zif_handler,
    pub orig_opendir: zif_handler,
    pub orig_file_exists: zif_handler,
    pub orig_fileperms: zif_handler,
    pub orig_fileinode: zif_handler,
    pub orig_filesize: zif_handler,
    pub orig_fileowner: zif_handler,
    pub orig_filegroup: zif_handler,
    pub orig_fileatime: zif_handler,
    pub orig_filemtime: zif_handler,
    pub orig_filectime: zif_handler,
    pub orig_filetype: zif_handler,
    pub orig_is_writable: zif_handler,
    pub orig_is_readable: zif_handler,
    pub orig_is_executable: zif_handler,
    pub orig_lstat: zif_handler,
    pub orig_readfile: zif_handler,
    pub orig_stat: zif_handler,
    pub cwd: *mut ::core::ffi::c_char,
    pub cwd_len: uint32_t,
    pub cwd_init: bool,
    pub openssl_privatekey: *mut zend_string,
    pub last_phar_name: *mut ::core::ffi::c_char,
    pub last_phar_name_len: uint32_t,
    pub last_alias: *mut ::core::ffi::c_char,
    pub last_alias_len: uint32_t,
    pub last_phar: *mut phar_archive_data,
    pub mime_types: HashTable,
}
pub type zend_phar_globals = _zend_phar_globals;
pub type phar_entry_info = _phar_entry_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_info {
    pub uncompressed_filesize: uint32_t,
    pub timestamp: uint32_t,
    pub compressed_filesize: uint32_t,
    pub crc32: uint32_t,
    pub flags: uint32_t,
    pub old_flags: uint32_t,
    pub metadata_tracker: phar_metadata_tracker,
    pub filename: *mut zend_string,
    pub fp_type: phar_fp_type,
    pub offset_abs: zend_long,
    pub offset: zend_long,
    pub header_offset: zend_long,
    pub fp: *mut php_stream,
    pub cfp: *mut php_stream,
    pub fp_refcount: ::core::ffi::c_int,
    pub fileinfo_lock_count: ::core::ffi::c_uint,
    pub tmp: *mut ::core::ffi::c_char,
    pub phar: *mut phar_archive_data,
    pub link: *mut ::core::ffi::c_char,
    pub tar_type: ::core::ffi::c_char,
    pub manifest_pos: uint32_t,
    pub inode: ::core::ffi::c_ushort,
    pub is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [u8; 2],
    pub c2rust_padding: [u8; 4],
}
// Hand-written bitfield accessors (round 509): c2rust-bitfields derive dropped, layout mirrors C.
impl _phar_entry_info {
    pub fn is_crc_checked(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 0) & 1) as u32
    }
    pub fn set_is_crc_checked(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_modified(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 1) & 1) as u32
    }
    pub fn set_is_modified(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_deleted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 2) & 1) as u32
    }
    pub fn set_is_deleted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 3) & 1) as u32
    }
    pub fn set_is_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_mounted(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 4) & 1) as u32
    }
    pub fn set_is_mounted(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_temp_dir(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 5) & 1) as u32
    }
    pub fn set_is_temp_dir(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_tar(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 6) & 1) as u32
    }
    pub fn set_is_tar(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_zip(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 7) & 1) as u32
    }
    pub fn set_is_zip(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
    pub fn is_persistent(&self) -> u32 {
        ((u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent) >> 8) & 1) as u32
    }
    pub fn set_is_persistent(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_mime_type {
    pub mime: *mut ::core::ffi::c_char,
    pub len: uint32_t,
    pub type_0: ::core::ffi::c_char,
}
pub type phar_mime_type = _phar_mime_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phar_entry_data {
    pub phar: *mut phar_archive_data,
    pub fp: *mut php_stream,
    pub position: zend_off_t,
    pub zero: zend_off_t,
    pub internal_file: *mut phar_entry_info,
}
pub type phar_entry_data = _phar_entry_data;
pub type php_serialize_data_t = *mut php_serialize_data;
pub type sapi_module_struct = _sapi_module_struct;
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
pub const SIZE_MAX: size_t = size_t::MAX;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const ZEND_MODULE_API_NO: ::core::ffi::c_int = 20250925 as ::core::ffi::c_int;
pub const USING_ZTS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MODULE_DEP_REQUIRED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MODULE_DEP_OPTIONAL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_INI_STAGE_STARTUP: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn zend_char_has_nul_byte(
    mut s: *const ::core::ffi::c_char,
    mut known_length: size_t,
) -> bool {
    return known_length != strlen(s);
}
#[inline(always)]
unsafe extern "C" fn zend_strnieq(
    mut ptr1: *const ::core::ffi::c_char,
    mut ptr2: *const ::core::ffi::c_char,
    mut num: size_t,
) -> bool {
    let mut end: *const ::core::ffi::c_char = ptr1.offset(num as isize);
    while ptr1 < end {
        let fresh0 = ptr1;
        ptr1 = ptr1.offset(1);
        let fresh1 = ptr2;
        ptr2 = ptr2.offset(1);
        if zend_tolower_map[*fresh0 as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_int
            != zend_tolower_map[*fresh1 as ::core::ffi::c_uchar as usize]
                as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_memnistr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if (php_zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return haystack;
    }
    if (needle_len > end.offset_from(haystack) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let first_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let first_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let mut p_lower: *const ::core::ffi::c_char = memchr(
        haystack as *const ::core::ffi::c_void,
        first_lower as ::core::ffi::c_int,
        end.offset_from(haystack) as ::core::ffi::c_long as size_t,
    ) as *const ::core::ffi::c_char;
    let mut p_upper: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if first_lower as ::core::ffi::c_int != first_upper as ::core::ffi::c_int {
        let mut upper_search_length: size_t = (if php_zend_type_core::value_is_one(needle_len)
            && php_zend_type_core::ptr_is_present(p_lower.is_null())
        {
            p_lower.offset_from(haystack) as ::core::ffi::c_long
        } else {
            end.offset_from(haystack) as ::core::ffi::c_long
        }) as size_t;
        p_upper = memchr(
            haystack as *const ::core::ffi::c_void,
            first_upper as ::core::ffi::c_int,
            upper_search_length,
        ) as *const ::core::ffi::c_char;
    }
    let mut p: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_absent(p_upper.is_null())
        || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper
    {
        p_lower
    } else {
        p_upper
    };
    if php_zend_type_core::value_is_one(needle_len) {
        return p;
    }
    let needle_end_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    let needle_end_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    end = end.offset(-(needle_len as isize));
    while php_zend_type_core::ptr_is_present(p.is_null()) && p <= end {
        if needle_end_lower as ::core::ffi::c_int
            == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
            || needle_end_upper as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int
        {
            if zend_strnieq(
                needle.offset(1 as ::core::ffi::c_int as isize),
                p.offset(1 as ::core::ffi::c_int as isize),
                needle_len.wrapping_sub(2 as size_t),
            ) {
                return p;
            }
        }
        if p_lower == p {
            p_lower = memchr(
                p_lower.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_lower as ::core::ffi::c_int,
                end.offset_from(p_lower) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        if p_upper == p {
            p_upper = memchr(
                p_upper.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_upper as ::core::ffi::c_int,
                end.offset_from(p_upper) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        p = if php_zend_type_core::ptr_is_absent(p_upper.is_null()) || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper {
            p_lower
        } else {
            p_upper
        };
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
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
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
unsafe extern "C" fn zend_string_dup(
    mut s: *mut zend_string,
    mut persistent: bool,
) -> *mut zend_string {
    if php_zend_type_core::flags_any_set(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return s
    } else {
        return zend_string_init(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            (*s).len,
            persistent,
        )
    };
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
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HASH_FLAG_UNINITIALIZED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_KEEP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_HASH_APPLY_REMOVE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_exists(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> bool {
    return !zend_hash_index_find(ht, h).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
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
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_ptr(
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
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_add_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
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
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_add_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t != 0
        {
            __zend_malloc(size)
        } else if 0 != 0 {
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
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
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
pub const S_IFDIR: ::core::ffi::c_int = __S_IFDIR;
pub const DEFAULT_DIR_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const PHP_PHAR_API_VERSION: [::core::ffi::c_char; 6] = unsafe {
    ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"1.1.1\0")
};
pub const PHAR_API_VERSION: ::core::ffi::c_int = 0x1110 as ::core::ffi::c_int;
pub const PHAR_API_VERSION_NODIR: ::core::ffi::c_int = 0x1100 as ::core::ffi::c_int;
pub const PHAR_API_MIN_DIR: ::core::ffi::c_int = 0x1110 as ::core::ffi::c_int;
pub const PHAR_API_MIN_READ: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHAR_API_VER_MASK: ::core::ffi::c_int = 0xfff0 as ::core::ffi::c_int;
pub const PHAR_HDR_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_HDR_SIGNATURE: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSION_MASK: ::core::ffi::c_int = 0xf00000
    as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_GZ: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const PHAR_FILE_COMPRESSED_BZ2: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const PHAR_SIG_MD5: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHAR_SIG_SHA1: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHAR_SIG_SHA256: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const PHAR_SIG_SHA512: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHAR_SIG_OPENSSL: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHAR_SIG_OPENSSL_SHA256: ::core::ffi::c_int = 0x11 as ::core::ffi::c_int;
pub const PHAR_SIG_OPENSSL_SHA512: ::core::ffi::c_int = 0x12 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSION_MASK: ::core::ffi::c_int = 0xf000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_GZ: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHAR_ENT_COMPRESSED_BZ2: uint32_t = 8192 as uint32_t;
pub const PHAR_ENT_PERM_DEF_DIR: ::core::ffi::c_int = 0x1ff as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn phar_get_entrypfp(
    mut entry: *const phar_entry_info,
) -> *mut php_stream {
    if (*entry).is_persistent() == 0 {
        return (*(*entry).phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*(*entry).phar).phar_pos as isize)).fp;
}
#[inline]
unsafe extern "C" fn phar_get_pharfp(
    mut phar: *const phar_archive_data,
) -> *mut php_stream {
    if (*phar).is_persistent() == 0 {
        return (*phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp;
}
#[inline]
unsafe extern "C" fn phar_validate_alias(
    mut alias: *const ::core::ffi::c_char,
    mut alias_len: size_t,
) -> bool {
    return !(!memchr(alias as *const ::core::ffi::c_void, '/' as i32, alias_len)
        .is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\\' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ':' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ';' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\n' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\r' as i32, alias_len)
            .is_null());
}
#[inline]
unsafe extern "C" fn phar_set_inode(mut entry: *mut phar_entry_info) {
    let mut tmp: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut tmp_len: size_t = 0;
    let mut len1: size_t = 0;
    let mut len2: size_t = 0;
    tmp_len = if (4096 as size_t)
        < (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    {
        4096 as size_t
    } else {
        (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    };
    len1 = if ((*(*entry).phar).fname_len as size_t) < tmp_len {
        (*(*entry).phar).fname_len as size_t
    } else {
        tmp_len
    };
    if !(*(*entry).phar).fname.is_null() {
        memcpy(
            &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (*(*entry).phar).fname as *const ::core::ffi::c_void,
            len1,
        );
    }
    len2 = if tmp_len.wrapping_sub(len1) < (*(*entry).filename).len {
        tmp_len.wrapping_sub(len1)
    } else {
        (*(*entry).filename).len
    };
    memcpy(
        (&raw mut tmp as *mut ::core::ffi::c_char).offset(len1 as isize)
            as *mut ::core::ffi::c_void,
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        len2,
    );
    (*entry).inode = zend_hash_func(&raw mut tmp as *mut ::core::ffi::c_char, tmp_len)
        as ::core::ffi::c_ushort;
}
#[inline]
unsafe extern "C" fn phar_entry_can_remove(mut entry: *mut phar_entry_info) -> bool {
    return (*entry).fp_refcount == 0 as ::core::ffi::c_int
        && (*entry).fileinfo_lock_count == 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub static mut phar_globals: zend_phar_globals = _zend_phar_globals {
    phar_persist_map: _zend_array {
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
    phar_fname_map: _zend_array {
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
    cached_fp: ::core::ptr::null::<phar_entry_fp>() as *mut phar_entry_fp,
    phar_alias_map: _zend_array {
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
    phar_SERVER_mung_list: 0,
    cache_list: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    readonly: false,
    manifest_cached: false,
    persist: false,
    has_zlib: false,
    has_bz2: false,
    readonly_orig: false,
    require_hash_orig: false,
    intercepted: false,
    request_init: false,
    require_hash: false,
    request_done: false,
    request_ends: false,
    orig_fopen: None,
    orig_file_get_contents: None,
    orig_is_file: None,
    orig_is_link: None,
    orig_is_dir: None,
    orig_opendir: None,
    orig_file_exists: None,
    orig_fileperms: None,
    orig_fileinode: None,
    orig_filesize: None,
    orig_fileowner: None,
    orig_filegroup: None,
    orig_fileatime: None,
    orig_filemtime: None,
    orig_filectime: None,
    orig_filetype: None,
    orig_is_writable: None,
    orig_is_readable: None,
    orig_is_executable: None,
    orig_lstat: None,
    orig_readfile: None,
    orig_stat: None,
    cwd: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    cwd_len: 0,
    cwd_init: false,
    openssl_privatekey: ::core::ptr::null::<zend_string>() as *mut zend_string,
    last_phar_name: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    last_phar_name_len: 0,
    last_alias: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    last_alias_len: 0,
    last_phar: ::core::ptr::null::<phar_archive_data>() as *mut phar_archive_data,
    mime_types: _zend_array {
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
};
static mut phar_save_resolve_path: Option<
    unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
> = None;
unsafe extern "C" fn phar_set_writeable_bit(
    mut zv: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut keep: bool = *(argument as *mut bool);
    let mut phar: *mut phar_archive_data = (*zv).value.ptr as *mut phar_archive_data;
    if (*phar).is_data() == 0 {
        (*phar).set_is_writeable(!keep as ::core::ffi::c_int as uint32_t as uint32_t);
    }
    return ZEND_HASH_APPLY_KEEP;
}
#[no_mangle]
pub unsafe extern "C" fn phar_ini_modify_handler(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut old: bool = false;
    let mut ini: bool = false;
    if (*(*entry).name).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize)
    {
        old = phar_globals.readonly_orig;
    } else {
        old = phar_globals.require_hash_orig;
    }
    ini = zend_ini_parse_bool(new_value);
    if stage == ZEND_INI_STAGE_STARTUP {
        if (*(*entry).name).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize)
        {
            phar_globals.readonly_orig = ini;
        } else {
            phar_globals.require_hash_orig = ini;
        }
    } else if old as ::core::ffi::c_int != 0 && !ini {
        return FAILURE as ::core::ffi::c_int
    }
    if (*(*entry).name).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize)
    {
        phar_globals.readonly = ini;
        if phar_globals.request_init as ::core::ffi::c_int != 0
            && php_zend_type_core::flags_are_clear(phar_globals.phar_fname_map.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
        {
            zend_hash_apply_with_argument(
                &raw mut phar_globals.phar_fname_map,
                Some(
                    phar_set_writeable_bit
                        as unsafe extern "C" fn(
                            *mut zval,
                            *mut ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut ini as *mut ::core::ffi::c_void,
            );
        }
    } else {
        phar_globals.require_hash = ini;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut cached_phars: HashTable = _zend_array {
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
#[no_mangle]
pub static mut cached_alias: HashTable = _zend_array {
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
unsafe extern "C" fn phar_split_cache_list() {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut lasts: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ds: [::core::ffi::c_char; 2] = [0; 2];
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    let mut i: uint32_t = 0 as uint32_t;
    if php_zend_type_core::ptr_is_absent(phar_globals.cache_list.is_null())
        || *phar_globals.cache_list.offset(0 as ::core::ffi::c_int as isize) == 0
    {
        return;
    }
    ds[0 as ::core::ffi::c_int as usize] = DEFAULT_DIR_SEPARATOR as ::core::ffi::c_char;
    ds[1 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    tmp = _estrdup(phar_globals.cache_list);
    phar_globals.request_init = 1 as ::core::ffi::c_int != 0;
    zend_init_rsrc_list();
    executor_globals.regular_list.nNextFreeElement = 1 as zend_long;
    phar_globals.has_bz2 = zend_hash_str_exists(
        &raw mut module_registry,
        b"bz2\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    phar_globals.has_zlib = zend_hash_str_exists(
        &raw mut module_registry,
        b"zlib\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    _zend_hash_init(
        &raw mut cached_phars,
        ::core::mem::size_of::<*mut phar_archive_data>() as uint32_t,
        Some(destroy_phar_data as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut cached_alias,
        ::core::mem::size_of::<*mut phar_archive_data>() as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phar_globals.phar_fname_map,
        ::core::mem::size_of::<*mut phar_archive_data>() as uint32_t,
        Some(destroy_phar_data as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut phar_globals.phar_alias_map,
        ::core::mem::size_of::<*mut phar_archive_data>() as uint32_t,
        None,
        1 as ::core::ffi::c_int != 0,
    );
    phar_globals.manifest_cached = 1 as ::core::ffi::c_int != 0;
    phar_globals.persist = 1 as ::core::ffi::c_int != 0;
    key = strtok_r(tmp, &raw mut ds as *mut ::core::ffi::c_char, &raw mut lasts);
    while php_zend_type_core::ptr_is_present(key.is_null()) {
        let mut len: size_t = 0;
        end = strchr(key, DEFAULT_DIR_SEPARATOR);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            len = end.offset_from(key) as ::core::ffi::c_long as size_t;
        } else {
            len = strlen(key);
        }
        if SUCCESS as ::core::ffi::c_int
            == phar_open_from_filename(
                key,
                len,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as size_t,
                0 as uint32_t,
                &raw mut phar,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            ) as ::core::ffi::c_int
        {
            let fresh4 = i;
            i = i.wrapping_add(1);
            (*phar).phar_pos = fresh4;
            _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
            (*phar).fp = ::core::ptr::null_mut::<php_stream>();
        } else {
            phar_globals.persist = 0 as ::core::ffi::c_int != 0;
            phar_globals.manifest_cached = 0 as ::core::ffi::c_int != 0;
            _efree(tmp as *mut ::core::ffi::c_void);
            zend_hash_destroy(&raw mut phar_globals.phar_fname_map);
            phar_globals.phar_fname_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
            zend_hash_destroy(&raw mut phar_globals.phar_alias_map);
            phar_globals.phar_alias_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
            zend_hash_destroy(&raw mut cached_phars);
            zend_hash_destroy(&raw mut cached_alias);
            zend_hash_graceful_reverse_destroy(&raw mut executor_globals.regular_list);
            memset(
                &raw mut executor_globals.regular_list as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
            phar_globals.request_init = 0 as ::core::ffi::c_int != 0;
            return;
        }
        key = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            &raw mut ds as *mut ::core::ffi::c_char,
            &raw mut lasts,
        );
    }
    phar_globals.persist = 0 as ::core::ffi::c_int != 0;
    phar_globals.request_init = 0 as ::core::ffi::c_int != 0;
    zend_hash_destroy(&raw mut cached_phars);
    zend_hash_destroy(&raw mut cached_alias);
    cached_phars = phar_globals.phar_fname_map;
    cached_alias = phar_globals.phar_alias_map;
    phar_globals.phar_fname_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    phar_globals.phar_alias_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    zend_hash_graceful_reverse_destroy(&raw mut executor_globals.regular_list);
    memset(
        &raw mut executor_globals.regular_list as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<HashTable>() as size_t,
    );
    _efree(tmp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phar_ini_cache_list(
    mut entry: *mut zend_ini_entry,
    mut new_value: *mut zend_string,
    mut mh_arg1: *mut ::core::ffi::c_void,
    mut mh_arg2: *mut ::core::ffi::c_void,
    mut mh_arg3: *mut ::core::ffi::c_void,
    mut stage: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    phar_globals.cache_list = &raw mut (*new_value).val as *mut ::core::ffi::c_char;
    if stage == ZEND_INI_STAGE_STARTUP {
        phar_split_cache_list();
    }
    return SUCCESS as ::core::ffi::c_int;
}
pub static mut ini_entries: [zend_ini_entry_def; 4] = [_zend_ini_entry_def {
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
}; 4];
#[no_mangle]
pub unsafe extern "C" fn phar_destroy_phar_data(mut phar: *mut phar_archive_data) {
    if php_zend_type_core::ptr_is_present((*phar).alias.is_null()) && (*phar).alias != (*phar).fname {
        if (*phar).is_persistent() as ::core::ffi::c_int != 0 {
            free((*phar).alias as *mut ::core::ffi::c_void);
        } else {
            _efree((*phar).alias as *mut ::core::ffi::c_void);
        };
        (*phar).alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*phar).fname.is_null()) {
        if (*phar).is_persistent() as ::core::ffi::c_int != 0 {
            free((*phar).fname as *mut ::core::ffi::c_void);
        } else {
            _efree((*phar).fname as *mut ::core::ffi::c_void);
        };
        (*phar).fname = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*phar).signature.is_null()) {
        if (*phar).is_persistent() as ::core::ffi::c_int != 0 {
            free((*phar).signature as *mut ::core::ffi::c_void);
        } else {
            _efree((*phar).signature as *mut ::core::ffi::c_void);
        };
        (*phar).signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::flags_are_clear((*phar).manifest.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t) {
        zend_hash_destroy(&raw mut (*phar).manifest);
        (*phar).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    }
    if php_zend_type_core::flags_are_clear((*phar).mounted_dirs.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
    {
        zend_hash_destroy(&raw mut (*phar).mounted_dirs);
        (*phar).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    }
    if php_zend_type_core::flags_are_clear((*phar).virtual_dirs.u.flags, HASH_FLAG_UNINITIALIZED as uint32_t)
    {
        zend_hash_destroy(&raw mut (*phar).virtual_dirs);
        (*phar).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    }
    phar_metadata_tracker_free(
        &raw mut (*phar).metadata_tracker,
        (*phar).is_persistent() != 0,
    );
    if php_zend_type_core::ptr_is_present((*phar).fp_refs.is_null()) {
        let mut key: zend_ulong = 0;
        let mut __ht: *const HashTable = (*phar).fp_refs;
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
        while php_zend_type_core::value_is_positive(_count) {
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
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                key = __h;
                let mut stream: *mut php_stream = key as uintptr_t as *mut php_stream;
                if stream != (*phar).fp && stream != (*phar).ufp {
                    _php_stream_free(stream, PHP_STREAM_FREE_CLOSE);
                }
            }
            _count = _count.wrapping_sub(1);
        }
        zend_hash_destroy((*phar).fp_refs);
        if 0 != 0 {
            if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
                _efree_8((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
                _efree_16((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
                _efree_24((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
                _efree_32((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
                _efree_40((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
                _efree_48((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
                _efree_56((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
                _efree_64((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
                _efree_80((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
                _efree_96((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
                _efree_112((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
                _efree_128((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
                _efree_160((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
                _efree_192((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
                _efree_224((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
                _efree_256((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
                _efree_320((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
                _efree_384((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
                _efree_448((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
                _efree_512((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
                _efree_640((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
                _efree_768((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
                _efree_896((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
                _efree_1024((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
                _efree_1280((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
                _efree_1536((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
                _efree_1792((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
                _efree_2048((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
                _efree_2560((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
                _efree_3072((*phar).fp_refs as *mut ::core::ffi::c_void);
            } else if ::core::mem::size_of::<HashTable>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _efree_large(
                    (*phar).fp_refs as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            } else {
                _efree_huge(
                    (*phar).fp_refs as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<HashTable>() as size_t,
                );
            }
        } else {
            _efree((*phar).fp_refs as *mut ::core::ffi::c_void);
        }
        (*phar).fp_refs = ::core::ptr::null_mut::<HashTable>();
    }
    if php_zend_type_core::ptr_is_present((*phar).fp.is_null()) {
        _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
        (*phar).fp = ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present((*phar).ufp.is_null()) {
        _php_stream_free((*phar).ufp, PHP_STREAM_FREE_CLOSE);
        (*phar).ufp = ::core::ptr::null_mut::<php_stream>();
    }
    if (*phar).is_persistent() as ::core::ffi::c_int != 0 {
        free(phar as *mut ::core::ffi::c_void);
    } else {
        _efree(phar as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_archive_delref(mut phar: *mut phar_archive_data) -> bool {
    if (*phar).is_persistent() != 0 {
        return 0 as ::core::ffi::c_int != 0;
    }
    (*phar).refcount -= 1;
    if (*phar).refcount < 0 as ::core::ffi::c_int {
        if phar_globals.request_done as ::core::ffi::c_int != 0
            || zend_hash_str_del(
                &raw mut phar_globals.phar_fname_map,
                (*phar).fname,
                (*phar).fname_len as size_t,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
        {
            phar_destroy_phar_data(phar);
        }
        return 1 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::value_is_zero((*phar).refcount) {
        phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
        phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
        phar_globals.last_phar_name = phar_globals.last_alias;
        let mut remove_fname_cache: bool = zend_hash_num_elements(
            &raw mut (*phar).manifest,
        ) == 0;
        if php_zend_type_core::ptr_is_present((*phar).fp.is_null())
            && (php_zend_type_core::flags_are_clear((*phar).flags, PHAR_FILE_COMPRESSION_MASK as uint32_t)
                || php_zend_type_core::ptr_is_absent((*phar).alias.is_null()))
        {
            _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
            (*phar).fp = ::core::ptr::null_mut::<php_stream>();
            remove_fname_cache = (remove_fname_cache as uint32_t
                | (*phar).flags & PHAR_FILE_COMPRESSION_MASK as uint32_t) != 0;
        }
        if remove_fname_cache as ::core::ffi::c_int != 0 && !phar_globals.request_ends {
            if zend_hash_str_del(
                &raw mut phar_globals.phar_fname_map,
                (*phar).fname,
                (*phar).fname_len as size_t,
            ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
            {
                phar_destroy_phar_data(phar);
            }
            return 1 as ::core::ffi::c_int != 0;
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn destroy_phar_data_only(mut zv: *mut zval) {
    let mut phar_data: *mut phar_archive_data = (*zv).value.ptr
        as *mut phar_archive_data;
    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null())
        || {
            (*phar_data).refcount -= 1;
            (*phar_data).refcount < 0 as ::core::ffi::c_int
        }
    {
        phar_destroy_phar_data(phar_data);
    }
}
unsafe extern "C" fn phar_unalias_apply(
    mut zv: *mut zval,
    mut argument: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return if (*zv).value.ptr == argument {
        ZEND_HASH_APPLY_REMOVE
    } else {
        ZEND_HASH_APPLY_KEEP
    };
}
unsafe extern "C" fn phar_tmpclose_apply(mut zv: *mut zval) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    if (*entry).fp_type as ::core::ffi::c_uint
        != PHAR_TMP as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ZEND_HASH_APPLY_KEEP;
    }
    if php_zend_type_core::ptr_is_present((*entry).fp.is_null()) && php_zend_type_core::value_is_zero((*entry).fp_refcount) {
        _php_stream_free((*entry).fp, PHP_STREAM_FREE_CLOSE);
        (*entry).fp = ::core::ptr::null_mut::<php_stream>();
    }
    return ZEND_HASH_APPLY_KEEP;
}
unsafe extern "C" fn destroy_phar_data(mut zv: *mut zval) {
    let mut phar_data: *mut phar_archive_data = (*zv).value.ptr
        as *mut phar_archive_data;
    if phar_globals.request_ends {
        zend_hash_apply(
            &raw mut (*phar_data).manifest,
            Some(
                phar_tmpclose_apply
                    as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
            ),
        );
        destroy_phar_data_only(zv);
        return;
    }
    zend_hash_apply_with_argument(
        &raw mut phar_globals.phar_alias_map,
        Some(
            phar_unalias_apply
                as unsafe extern "C" fn(
                    *mut zval,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        phar_data as *mut ::core::ffi::c_void,
    );
    (*phar_data).refcount -= 1;
    if (*phar_data).refcount < 0 as ::core::ffi::c_int {
        phar_destroy_phar_data(phar_data);
    }
}
#[no_mangle]
pub unsafe extern "C" fn destroy_phar_manifest_entry_int(
    mut entry: *mut phar_entry_info,
) {
    if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
        _php_stream_free((*entry).cfp, PHP_STREAM_FREE_CLOSE);
        (*entry).cfp = ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::ptr_is_present((*entry).fp.is_null()) {
        _php_stream_free((*entry).fp, PHP_STREAM_FREE_CLOSE);
        (*entry).fp = ::core::ptr::null_mut::<php_stream>();
    }
    phar_metadata_tracker_free(
        &raw mut (*entry).metadata_tracker,
        (*entry).is_persistent() != 0,
    );
    zend_string_release_ex(
        (*entry).filename as *mut zend_string,
        (*entry).is_persistent() != 0,
    );
    if php_zend_type_core::ptr_is_present((*entry).link.is_null()) {
        if (*entry).is_persistent() as ::core::ffi::c_int != 0 {
            free((*entry).link as *mut ::core::ffi::c_void);
        } else {
            _efree((*entry).link as *mut ::core::ffi::c_void);
        };
        (*entry).link = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*entry).tmp.is_null()) {
        if (*entry).is_persistent() as ::core::ffi::c_int != 0 {
            free((*entry).tmp as *mut ::core::ffi::c_void);
        } else {
            _efree((*entry).tmp as *mut ::core::ffi::c_void);
        };
        (*entry).tmp = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn destroy_phar_manifest_entry(mut zv: *mut zval) {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    destroy_phar_manifest_entry_int(entry);
    if (*entry).is_persistent() as ::core::ffi::c_int != 0 {
        free(entry as *mut ::core::ffi::c_void);
    } else {
        _efree(entry as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_fp_addref(
    mut phar: *mut phar_archive_data,
    mut fp: *mut php_stream,
) {
    let mut count: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if php_zend_type_core::ptr_is_absent((*phar).fp_refs.is_null()) {
        (*phar).fp_refs = (if 0 != 0 {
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
            (*phar).fp_refs,
            2 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
    }
    count = zend_hash_index_find((*phar).fp_refs, fp as uintptr_t as zend_ulong)
        as *mut zval;
    if php_zend_type_core::ptr_is_present(count.is_null()) {
        (*count).value.lval += 1;
    } else {
        let mut __z: *mut zval = &raw mut tmp;
        (*__z).value.lval = 1 as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        zend_hash_index_add_new(
            (*phar).fp_refs,
            fp as uintptr_t as zend_ulong,
            &raw mut tmp,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_fp_in_use(
    mut phar: *const phar_archive_data,
    mut fp: *const php_stream,
) -> bool {
    return php_zend_type_core::ptr_is_present((*phar).fp_refs.is_null())
        && zend_hash_index_exists((*phar).fp_refs, fp as uintptr_t as zend_ulong)
            as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn phar_entry_data_release_fp(mut idata: *mut phar_entry_data) {
    let mut phar: *mut phar_archive_data = (*idata).phar;
    let mut fp: *mut php_stream = (*idata).fp;
    let mut count: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        return;
    }
    count = (if php_zend_type_core::ptr_is_present((*phar).fp_refs.is_null()) {
        zend_hash_index_find((*phar).fp_refs, fp as uintptr_t as zend_ulong)
    } else {
        ::core::ptr::null_mut::<zval>()
    }) as *mut zval;
    if php_zend_type_core::ptr_is_present(count.is_null()) {
        (*count).value.lval -= 1;
        if php_zend_type_core::value_is_positive((*count).value.lval) {
            return;
        }
        zend_hash_index_del((*phar).fp_refs, fp as uintptr_t as zend_ulong);
        if fp != (*phar).fp && fp != (*phar).ufp {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        return;
    }
    if fp != (*phar).fp && fp != (*phar).ufp && fp != (*(*idata).internal_file).fp {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phar_entry_delref(mut idata: *mut phar_entry_data) {
    if php_zend_type_core::ptr_is_present((*idata).internal_file.is_null())
        && (*(*idata).internal_file).is_persistent() == 0
    {
        (*(*idata).internal_file).fp_refcount -= 1;
        if (*(*idata).internal_file).fp_refcount < 0 as ::core::ffi::c_int {
            (*(*idata).internal_file).fp_refcount = 0 as ::core::ffi::c_int;
        }
        phar_entry_data_release_fp(idata);
        if (*(*idata).internal_file).is_temp_dir() != 0 {
            destroy_phar_manifest_entry_int((*idata).internal_file);
            _efree((*idata).internal_file as *mut ::core::ffi::c_void);
        }
    }
    phar_archive_delref((*idata).phar);
    _efree(idata as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phar_entry_remove(
    mut idata: *mut phar_entry_data,
    mut error: *mut *mut ::core::ffi::c_char,
) {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    phar = (*idata).phar;
    if (*(*idata).internal_file).fp_refcount < 2 as ::core::ffi::c_int
        && (*(*idata).internal_file).fileinfo_lock_count == 0 as ::core::ffi::c_uint
    {
        phar_entry_data_release_fp(idata);
        zend_hash_del(
            &raw mut (*(*idata).phar).manifest,
            (*(*idata).internal_file).filename as *mut zend_string,
        );
        (*(*idata).phar).refcount -= 1;
        _efree(idata as *mut ::core::ffi::c_void);
    } else {
        (*(*idata).internal_file).set_is_deleted(1 as uint32_t as uint32_t);
        phar_entry_delref(idata);
    }
    if (*phar).donotflush() == 0 {
        phar_flush(phar, error);
    }
}
unsafe extern "C" fn phar_open_parsed_phar(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut is_data: bool,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if SUCCESS as ::core::ffi::c_int
        == phar_get_archive(&raw mut phar, fname, fname_len, alias, alias_len, error)
            as ::core::ffi::c_int
        && (php_zend_type_core::ptr_is_present(alias.is_null()) && fname_len == (*phar).fname_len as size_t
            && strncmp(fname, (*phar).fname, fname_len) == 0 || php_zend_type_core::ptr_is_absent(alias.is_null()))
    {
        let mut stub: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
        if !is_data {
            if php_zend_type_core::value_is_zero((*phar).halt_offset) && (*phar).is_brandnew() == 0
                && ((*phar).is_tar() as ::core::ffi::c_int != 0
                    || (*phar).is_zip() as ::core::ffi::c_int != 0)
            {
                if phar_globals.readonly as ::core::ffi::c_int != 0
                    && {
                        stub = zend_hash_str_find_ptr(
                            &raw mut (*phar).manifest,
                            b".phar/stub.php\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 15]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) as *mut phar_entry_info;
                        php_zend_type_core::ptr_is_absent(stub.is_null())
                    }
                {
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"'%s' is not a phar archive. Use PharData::__construct() for a standard zip or tar archive\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
            }
        }
        if php_zend_type_core::ptr_is_present(pphar.is_null()) {
            *pphar = phar;
        }
        return SUCCESS;
    } else {
        if php_zend_type_core::ptr_is_present(pphar.is_null()) {
            *pphar = ::core::ptr::null_mut::<phar_archive_data>();
        }
        if php_zend_type_core::ptr_is_present(phar.is_null()) && php_zend_type_core::ptr_is_present(error.is_null())
            && php_zend_type_core::flags_are_clear(options, REPORT_ERRORS as uint32_t)
        {
            _efree(*error as *mut ::core::ffi::c_void);
            *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_try_ensure_has_serialized_data(
    mut tracker: *mut phar_metadata_tracker,
    mut persistent: bool,
) {
    let mut metadata_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    let mut metadata_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if php_zend_type_core::ptr_is_present((*tracker).str_0.is_null())
        || zval_get_type(&raw mut (*tracker).val) as ::core::ffi::c_int == IS_UNDEF
    {
        return;
    }
    metadata_hash = php_var_serialize_init();
    php_var_serialize(
        &raw mut metadata_str,
        &raw mut (*tracker).val,
        &raw mut metadata_hash,
    );
    php_var_serialize_destroy(metadata_hash);
    if php_zend_type_core::ptr_is_absent(metadata_str.s.is_null()) {
        return;
    }
    (*tracker).str_0 = metadata_str.s;
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_unserialize_or_copy(
    mut tracker: *mut phar_metadata_tracker,
    mut metadata: *mut zval,
    mut persistent: bool,
    mut unserialize_options: *mut HashTable,
    mut method_name: *const ::core::ffi::c_char,
) -> zend_result {
    let has_unserialize_options: bool = php_zend_type_core::ptr_is_present(unserialize_options.is_null())
        && zend_hash_num_elements(unserialize_options) > 0 as uint32_t;
    if zval_get_type(&raw mut (*tracker).val) as ::core::ffi::c_int == IS_UNDEF
        || has_unserialize_options as ::core::ffi::c_int != 0
    {
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return FAILURE;
        }
        let mut start: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        (*metadata).u1.type_info = IS_NULL as uint32_t;
        start = &raw mut (*(*tracker).str_0).val as *mut ::core::ffi::c_char;
        php_unserialize_with_options(
            metadata,
            start,
            (*(*tracker).str_0).len,
            unserialize_options,
            method_name,
        );
        if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            zval_ptr_dtor(metadata as *mut zval);
            (*metadata).u1.type_info = IS_UNDEF as uint32_t;
            return FAILURE;
        }
        return SUCCESS;
    } else {
        let mut _z1: *mut zval = metadata;
        let mut _z2: *const zval = &raw mut (*tracker).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_has_data(
    mut tracker: *const phar_metadata_tracker,
    mut persistent: bool,
) -> bool {
    return !(zval_get_type(&raw const (*tracker).val) as ::core::ffi::c_int == IS_UNDEF)
        || php_zend_type_core::ptr_is_present((*tracker).str_0.is_null());
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_free(
    mut tracker: *mut phar_metadata_tracker,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*tracker).str_0.is_null()) {
        zend_string_release((*tracker).str_0 as *mut zend_string);
        (*tracker).str_0 = ::core::ptr::null_mut::<zend_string>();
    }
    if !(zval_get_type(&raw mut (*tracker).val) as ::core::ffi::c_int == IS_UNDEF) {
        let mut zval_copy: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut _z1: *mut zval = &raw mut zval_copy;
        let mut _z2: *const zval = &raw mut (*tracker).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        (*tracker).val.u1.type_info = IS_UNDEF as uint32_t;
        zval_ptr_dtor(&raw mut zval_copy);
    }
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_copy(
    mut dest: *mut phar_metadata_tracker,
    mut source: *const phar_metadata_tracker,
    mut persistent: bool,
) {
    phar_metadata_tracker_free(dest, persistent);
    if !(zval_get_type(&raw const (*source).val) as ::core::ffi::c_int == IS_UNDEF) {
        let mut _z1: *mut zval = &raw mut (*dest).val;
        let mut _z2: *const zval = &raw const (*source).val;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
    }
    if php_zend_type_core::ptr_is_present((*source).str_0.is_null()) {
        (*dest).str_0 = zend_string_copy((*source).str_0 as *mut zend_string)
            as *mut zend_string;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phar_metadata_tracker_clone(
    mut tracker: *mut phar_metadata_tracker,
) {
    let mut _pz: *mut zval = &raw mut (*tracker).val;
    if (*_pz).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        zval_addref_p(_pz as *mut zval);
    }
    if php_zend_type_core::ptr_is_present((*tracker).str_0.is_null()) {
        (*tracker).str_0 = zend_string_dup(
            (*tracker).str_0 as *mut zend_string,
            false_0 != 0,
        ) as *mut zend_string;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phar_parse_metadata_lazy(
    mut buffer: *const ::core::ffi::c_char,
    mut tracker: *mut phar_metadata_tracker,
    mut zip_metadata_len: uint32_t,
    mut persistent: bool,
) {
    phar_metadata_tracker_free(tracker, persistent);
    if php_zend_type_core::value_is_nonzero(zip_metadata_len) {
        (*tracker).str_0 = zend_string_init(
            buffer,
            zip_metadata_len as size_t,
            persistent,
        ) as *mut zend_string;
    }
}
pub const MANIFEST_FIXED_LEN: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
unsafe extern "C" fn phar_parse_pharfile(
    mut fp: *mut php_stream,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut halt_offset: zend_long,
    mut pphar: *mut *mut phar_archive_data,
    mut compression: uint32_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut b32: [::core::ffi::c_char; 4] = [0; 4];
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut endbuffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut savebuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut mydata: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut entry: phar_entry_info = _phar_entry_info {
        uncompressed_filesize: 0,
        timestamp: 0,
        compressed_filesize: 0,
        crc32: 0,
        flags: 0,
        old_flags: 0,
        metadata_tracker: _phar_metadata_tracker {
            val: _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            },
            str_0: ::core::ptr::null_mut::<zend_string>(),
        },
        filename: ::core::ptr::null_mut::<zend_string>(),
        fp_type: PHAR_FP,
        offset_abs: 0,
        offset: 0,
        header_offset: 0,
        fp: ::core::ptr::null_mut::<php_stream>(),
        cfp: ::core::ptr::null_mut::<php_stream>(),
        fp_refcount: 0,
        fileinfo_lock_count: 0,
        tmp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        phar: ::core::ptr::null_mut::<phar_archive_data>(),
        link: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        tar_type: 0,
        manifest_pos: 0,
        inode: 0,
        is_crc_checked_is_modified_is_deleted_is_dir_is_mounted_is_temp_dir_is_tar_is_zip_is_persistent: [0; 2],
        c2rust_padding: [0; 4],
    };
    let mut manifest_len: uint32_t = 0;
    let mut manifest_count: uint32_t = 0;
    let mut manifest_flags: uint32_t = 0;
    let mut manifest_index: uint32_t = 0;
    let mut tmp_len: uint32_t = 0;
    let mut sig_flags: uint32_t = 0;
    let mut manifest_ver: uint16_t = 0;
    let mut len: uint32_t = 0;
    let mut offset: zend_long = 0;
    let mut sig_len: size_t = 0;
    let mut register_alias: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut temp_alias: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut signature: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(pphar.is_null()) {
        *pphar = ::core::ptr::null_mut::<phar_archive_data>();
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if -(1 as ::core::ffi::c_int)
        == _php_stream_seek(fp, halt_offset as zend_off_t, 0 as ::core::ffi::c_int)
    {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"cannot seek to __HALT_COMPILER(); location in phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    buffer = &raw mut b32 as *mut ::core::ffi::c_char;
    if 3 as ssize_t != _php_stream_read(fp, buffer, 3 as size_t) {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest at stub end)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    if (*buffer as ::core::ffi::c_int == ' ' as i32
        || *buffer as ::core::ffi::c_int == '\n' as i32)
        && *buffer.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '?' as i32
        && *buffer.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '>' as i32
    {
        let mut nextchar: ::core::ffi::c_int = 0;
        halt_offset += 3 as zend_long;
        nextchar = _php_stream_getc(fp);
        if EOF == nextchar {
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"internal corruption of phar \"%s\" (truncated manifest at stub end)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        if nextchar as ::core::ffi::c_char as ::core::ffi::c_int == '\r' as i32 {
            nextchar = _php_stream_getc(fp);
            if EOF == nextchar
                || nextchar as ::core::ffi::c_char as ::core::ffi::c_int != '\n' as i32
            {
                if php_zend_type_core::ptr_is_present(fp.is_null()) {
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"internal corruption of phar \"%s\" (truncated manifest at stub end)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            }
            halt_offset += 1;
        }
        if nextchar as ::core::ffi::c_char as ::core::ffi::c_int == '\n' as i32 {
            halt_offset += 1;
        }
    }
    if -(1 as ::core::ffi::c_int)
        == _php_stream_seek(fp, halt_offset as zend_off_t, 0 as ::core::ffi::c_int)
    {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"cannot seek to __HALT_COMPILER(); location in phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    buffer = &raw mut b32 as *mut ::core::ffi::c_char;
    if 4 as ssize_t != _php_stream_read(fp, buffer, 4 as size_t) {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest at manifest length)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    memcpy(
        &raw mut manifest_len as *mut ::core::ffi::c_void,
        buffer as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
    if manifest_len
        > (1048576 as ::core::ffi::c_int * 100 as ::core::ffi::c_int) as uint32_t
    {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"manifest cannot be larger than 100 MB in phar \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    buffer = (if 0 != 0 {
        if manifest_len <= 8 as uint32_t {
            _emalloc_8()
        } else if manifest_len <= 16 as uint32_t {
            _emalloc_16()
        } else if manifest_len <= 24 as uint32_t {
            _emalloc_24()
        } else if manifest_len <= 32 as uint32_t {
            _emalloc_32()
        } else if manifest_len <= 40 as uint32_t {
            _emalloc_40()
        } else if manifest_len <= 48 as uint32_t {
            _emalloc_48()
        } else if manifest_len <= 56 as uint32_t {
            _emalloc_56()
        } else if manifest_len <= 64 as uint32_t {
            _emalloc_64()
        } else if manifest_len <= 80 as uint32_t {
            _emalloc_80()
        } else if manifest_len <= 96 as uint32_t {
            _emalloc_96()
        } else if manifest_len <= 112 as uint32_t {
            _emalloc_112()
        } else if manifest_len <= 128 as uint32_t {
            _emalloc_128()
        } else if manifest_len <= 160 as uint32_t {
            _emalloc_160()
        } else if manifest_len <= 192 as uint32_t {
            _emalloc_192()
        } else if manifest_len <= 224 as uint32_t {
            _emalloc_224()
        } else if manifest_len <= 256 as uint32_t {
            _emalloc_256()
        } else if manifest_len <= 320 as uint32_t {
            _emalloc_320()
        } else if manifest_len <= 384 as uint32_t {
            _emalloc_384()
        } else if manifest_len <= 448 as uint32_t {
            _emalloc_448()
        } else if manifest_len <= 512 as uint32_t {
            _emalloc_512()
        } else if manifest_len <= 640 as uint32_t {
            _emalloc_640()
        } else if manifest_len <= 768 as uint32_t {
            _emalloc_768()
        } else if manifest_len <= 896 as uint32_t {
            _emalloc_896()
        } else if manifest_len <= 1024 as uint32_t {
            _emalloc_1024()
        } else if manifest_len <= 1280 as uint32_t {
            _emalloc_1280()
        } else if manifest_len <= 1536 as uint32_t {
            _emalloc_1536()
        } else if manifest_len <= 1792 as uint32_t {
            _emalloc_1792()
        } else if manifest_len <= 2048 as uint32_t {
            _emalloc_2048()
        } else if manifest_len <= 2560 as uint32_t {
            _emalloc_2560()
        } else if manifest_len <= 3072 as uint32_t {
            _emalloc_3072()
        } else if manifest_len as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(manifest_len as size_t)
        } else {
            _emalloc_huge(manifest_len as size_t)
        }
    } else {
        _emalloc(manifest_len as size_t)
    }) as *mut ::core::ffi::c_char;
    savebuf = buffer;
    endbuffer = buffer.offset(manifest_len as isize);
    if manifest_len < MANIFEST_FIXED_LEN as uint32_t
        || manifest_len as ssize_t
            != _php_stream_read(fp, buffer, manifest_len as size_t)
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    if (buffer.offset(4 as ::core::ffi::c_int as isize) > endbuffer)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    memcpy(
        &raw mut manifest_count as *mut ::core::ffi::c_void,
        buffer as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
    if php_zend_type_core::value_is_zero(manifest_count) {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"in phar \"%s\", manifest claims to have zero entries.  Phars must have at least 1 entry\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    manifest_ver = (((*buffer.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_uchar as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        + *buffer.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int) as uint16_t;
    buffer = buffer.offset(2 as ::core::ffi::c_int as isize);
    if manifest_ver as ::core::ffi::c_int & PHAR_API_VER_MASK < PHAR_API_MIN_READ {
        _efree(savebuf as *mut ::core::ffi::c_void);
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar \"%s\" is API version %1.u.%1.u.%1.u, and cannot be processed\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
                manifest_ver as ::core::ffi::c_int >> 12 as ::core::ffi::c_int,
                manifest_ver as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                    & 0xf as ::core::ffi::c_int,
                manifest_ver as ::core::ffi::c_int >> 4 as ::core::ffi::c_int
                    & 0xf as ::core::ffi::c_int,
            );
        }
        return FAILURE;
    }
    if (buffer.offset(4 as ::core::ffi::c_int as isize) > endbuffer)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    memcpy(
        &raw mut manifest_flags as *mut ::core::ffi::c_void,
        buffer as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
    manifest_flags &= !PHAR_HDR_COMPRESSION_MASK as uint32_t;
    manifest_flags &= !PHAR_FILE_COMPRESSION_MASK as uint32_t;
    manifest_flags |= compression;
    if php_zend_type_core::flags_any_set(manifest_flags, PHAR_HDR_SIGNATURE as uint32_t) {
        let mut sig_buf: [::core::ffi::c_char; 8] = [0; 8];
        let mut sig_ptr: *mut ::core::ffi::c_char = &raw mut sig_buf
            as *mut ::core::ffi::c_char;
        let mut read_len: zend_off_t = 0;
        let mut end_of_phar: size_t = 0;
        if -(1 as ::core::ffi::c_int)
            == _php_stream_seek(
                fp,
                -(8 as ::core::ffi::c_int) as zend_off_t,
                2 as ::core::ffi::c_int,
            )
            || {
                read_len = _php_stream_tell(fp);
                read_len < 20 as zend_off_t
            }
            || 8 as ssize_t
                != _php_stream_read(
                    fp,
                    &raw mut sig_buf as *mut ::core::ffi::c_char,
                    8 as size_t,
                )
            || memcmp(
                (&raw mut sig_buf as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                b"GBMB\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) != 0
        {
            _efree(savebuf as *mut ::core::ffi::c_void);
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"phar \"%s\" has a broken signature\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        memcpy(
            &raw mut sig_flags as *mut ::core::ffi::c_void,
            sig_ptr as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        sig_ptr = sig_ptr.offset(4 as ::core::ffi::c_int as isize);
        match sig_flags {
            18 | 17 | 16 => {
                let mut signature_len: uint32_t = 0;
                let mut sig: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                let mut whence: zend_off_t = 0;
                if -(1 as ::core::ffi::c_int)
                    == _php_stream_seek(
                        fp,
                        -(12 as ::core::ffi::c_int) as zend_off_t,
                        1 as ::core::ffi::c_int,
                    )
                    || 4 as ssize_t
                        != _php_stream_read(
                            fp,
                            &raw mut sig_buf as *mut ::core::ffi::c_char,
                            4 as size_t,
                        )
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" openssl signature length could not be read\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                sig_ptr = &raw mut sig_buf as *mut ::core::ffi::c_char;
                memcpy(
                    &raw mut signature_len as *mut ::core::ffi::c_void,
                    sig_ptr as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint32_t>() as size_t,
                );
                sig_ptr = sig_ptr.offset(4 as ::core::ffi::c_int as isize);
                sig = (if 0 != 0 {
                    if signature_len <= 8 as uint32_t {
                        _emalloc_8()
                    } else if signature_len <= 16 as uint32_t {
                        _emalloc_16()
                    } else if signature_len <= 24 as uint32_t {
                        _emalloc_24()
                    } else if signature_len <= 32 as uint32_t {
                        _emalloc_32()
                    } else if signature_len <= 40 as uint32_t {
                        _emalloc_40()
                    } else if signature_len <= 48 as uint32_t {
                        _emalloc_48()
                    } else if signature_len <= 56 as uint32_t {
                        _emalloc_56()
                    } else if signature_len <= 64 as uint32_t {
                        _emalloc_64()
                    } else if signature_len <= 80 as uint32_t {
                        _emalloc_80()
                    } else if signature_len <= 96 as uint32_t {
                        _emalloc_96()
                    } else if signature_len <= 112 as uint32_t {
                        _emalloc_112()
                    } else if signature_len <= 128 as uint32_t {
                        _emalloc_128()
                    } else if signature_len <= 160 as uint32_t {
                        _emalloc_160()
                    } else if signature_len <= 192 as uint32_t {
                        _emalloc_192()
                    } else if signature_len <= 224 as uint32_t {
                        _emalloc_224()
                    } else if signature_len <= 256 as uint32_t {
                        _emalloc_256()
                    } else if signature_len <= 320 as uint32_t {
                        _emalloc_320()
                    } else if signature_len <= 384 as uint32_t {
                        _emalloc_384()
                    } else if signature_len <= 448 as uint32_t {
                        _emalloc_448()
                    } else if signature_len <= 512 as uint32_t {
                        _emalloc_512()
                    } else if signature_len <= 640 as uint32_t {
                        _emalloc_640()
                    } else if signature_len <= 768 as uint32_t {
                        _emalloc_768()
                    } else if signature_len <= 896 as uint32_t {
                        _emalloc_896()
                    } else if signature_len <= 1024 as uint32_t {
                        _emalloc_1024()
                    } else if signature_len <= 1280 as uint32_t {
                        _emalloc_1280()
                    } else if signature_len <= 1536 as uint32_t {
                        _emalloc_1536()
                    } else if signature_len <= 1792 as uint32_t {
                        _emalloc_1792()
                    } else if signature_len <= 2048 as uint32_t {
                        _emalloc_2048()
                    } else if signature_len <= 2560 as uint32_t {
                        _emalloc_2560()
                    } else if signature_len <= 3072 as uint32_t {
                        _emalloc_3072()
                    } else if signature_len as size_t <= ZEND_MM_MAX_LARGE_SIZE {
                        _emalloc_large(signature_len as size_t)
                    } else {
                        _emalloc_huge(signature_len as size_t)
                    }
                } else {
                    _emalloc(signature_len as size_t)
                }) as *mut ::core::ffi::c_char;
                whence = signature_len.wrapping_add(4 as uint32_t) as zend_off_t;
                whence = -whence;
                if -(1 as ::core::ffi::c_int)
                    == _php_stream_seek(fp, whence, 1 as ::core::ffi::c_int)
                    || {
                        end_of_phar = _php_stream_tell(fp) as size_t;
                        php_zend_type_core::value_is_zero(end_of_phar)
                    }
                    || signature_len as ssize_t
                        != _php_stream_read(fp, sig, signature_len as size_t)
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _efree(sig as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" openssl signature could not be read\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        fp,
                        end_of_phar,
                        sig_flags,
                        sig,
                        signature_len as size_t,
                        fname,
                        &raw mut signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _efree(sig as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut save: *mut ::core::ffi::c_char = *error;
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" openssl signature could not be verified: %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                            *error,
                        );
                        _efree(save as *mut ::core::ffi::c_void);
                    }
                    return FAILURE;
                }
                _efree(sig as *mut ::core::ffi::c_void);
            }
            4 => {
                let mut digest: [::core::ffi::c_uchar; 64] = [0; 64];
                _php_stream_seek(
                    fp,
                    -(8 as ::core::ffi::c_int + 64 as ::core::ffi::c_int) as zend_off_t,
                    2 as ::core::ffi::c_int,
                );
                read_len = _php_stream_tell(fp);
                if _php_stream_read(
                    fp,
                    &raw mut digest as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as size_t,
                ) as usize
                    != ::core::mem::size_of::<[::core::ffi::c_uchar; 64]>() as usize
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" has a broken signature\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        fp,
                        read_len as size_t,
                        PHAR_SIG_SHA512 as uint32_t,
                        &raw mut digest as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_char,
                        64 as size_t,
                        fname,
                        &raw mut signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut save_0: *mut ::core::ffi::c_char = *error;
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" SHA512 signature could not be verified: %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                            *error,
                        );
                        _efree(save_0 as *mut ::core::ffi::c_void);
                    }
                    return FAILURE;
                }
            }
            3 => {
                let mut digest_0: [::core::ffi::c_uchar; 32] = [0; 32];
                _php_stream_seek(
                    fp,
                    -(8 as ::core::ffi::c_int + 32 as ::core::ffi::c_int) as zend_off_t,
                    2 as ::core::ffi::c_int,
                );
                read_len = _php_stream_tell(fp);
                if _php_stream_read(
                    fp,
                    &raw mut digest_0 as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as size_t,
                ) as usize
                    != ::core::mem::size_of::<[::core::ffi::c_uchar; 32]>() as usize
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" has a broken signature\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        fp,
                        read_len as size_t,
                        PHAR_SIG_SHA256 as uint32_t,
                        &raw mut digest_0 as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_char,
                        32 as size_t,
                        fname,
                        &raw mut signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut save_1: *mut ::core::ffi::c_char = *error;
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" SHA256 signature could not be verified: %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                            *error,
                        );
                        _efree(save_1 as *mut ::core::ffi::c_void);
                    }
                    return FAILURE;
                }
            }
            2 => {
                let mut digest_1: [::core::ffi::c_uchar; 20] = [0; 20];
                _php_stream_seek(
                    fp,
                    -(8 as ::core::ffi::c_int + 20 as ::core::ffi::c_int) as zend_off_t,
                    2 as ::core::ffi::c_int,
                );
                read_len = _php_stream_tell(fp);
                if _php_stream_read(
                    fp,
                    &raw mut digest_1 as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 20]>() as size_t,
                ) as usize
                    != ::core::mem::size_of::<[::core::ffi::c_uchar; 20]>() as usize
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" has a broken signature\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        fp,
                        read_len as size_t,
                        PHAR_SIG_SHA1 as uint32_t,
                        &raw mut digest_1 as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_char,
                        20 as size_t,
                        fname,
                        &raw mut signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut save_2: *mut ::core::ffi::c_char = *error;
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" SHA1 signature could not be verified: %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                            *error,
                        );
                        _efree(save_2 as *mut ::core::ffi::c_void);
                    }
                    return FAILURE;
                }
            }
            1 => {
                let mut digest_2: [::core::ffi::c_uchar; 16] = [0; 16];
                _php_stream_seek(
                    fp,
                    -(8 as ::core::ffi::c_int + 16 as ::core::ffi::c_int) as zend_off_t,
                    2 as ::core::ffi::c_int,
                );
                read_len = _php_stream_tell(fp);
                if _php_stream_read(
                    fp,
                    &raw mut digest_2 as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
                ) as usize
                    != ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" has a broken signature\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                if FAILURE as ::core::ffi::c_int
                    == phar_verify_signature(
                        fp,
                        read_len as size_t,
                        PHAR_SIG_MD5 as uint32_t,
                        &raw mut digest_2 as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_char,
                        16 as size_t,
                        fname,
                        &raw mut signature,
                        &raw mut sig_len,
                        error,
                    ) as ::core::ffi::c_int
                {
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        let mut save_3: *mut ::core::ffi::c_char = *error;
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"phar \"%s\" MD5 signature could not be verified: %s\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                            *error,
                        );
                        _efree(save_3 as *mut ::core::ffi::c_void);
                    }
                    return FAILURE;
                }
            }
            _ => {
                _efree(savebuf as *mut ::core::ffi::c_void);
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"phar \"%s\" has a broken or unsupported signature\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            }
        }
    } else if phar_globals.require_hash {
        _efree(savebuf as *mut ::core::ffi::c_void);
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar \"%s\" does not have a signature\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    } else {
        sig_flags = 0 as uint32_t;
        sig_len = 0 as size_t;
    }
    if (buffer.offset(4 as ::core::ffi::c_int as isize) > endbuffer)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    memcpy(
        &raw mut tmp_len as *mut ::core::ffi::c_void,
        buffer as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
    if buffer.offset(tmp_len as isize) > endbuffer {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (buffer overrun)\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    if manifest_len < (MANIFEST_FIXED_LEN as uint32_t).wrapping_add(tmp_len) {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::value_is_nonzero(tmp_len) {
        if php_zend_type_core::ptr_is_present(alias.is_null()) && php_zend_type_core::value_is_nonzero(alias_len)
            && (alias_len != tmp_len as size_t
                || strncmp(alias, buffer, tmp_len as size_t) != 0)
        {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                _efree(signature as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"cannot load phar \"%s\" with implicit alias \"%.*s\" under different alias \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                    tmp_len,
                    buffer,
                    alias,
                );
            }
            _efree(savebuf as *mut ::core::ffi::c_void);
            return FAILURE;
        }
        alias_len = tmp_len as size_t;
        alias = buffer;
        buffer = buffer.offset(tmp_len as isize);
        register_alias = 1 as ::core::ffi::c_int;
    } else if php_zend_type_core::value_is_zero(alias_len) || php_zend_type_core::ptr_is_absent(alias.is_null()) {
        alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
        alias_len = 0 as size_t;
        register_alias = 0 as ::core::ffi::c_int;
    } else if php_zend_type_core::value_is_nonzero(alias_len) {
        register_alias = 1 as ::core::ffi::c_int;
        temp_alias = 1 as ::core::ffi::c_int;
    }
    if manifest_count
        > manifest_len
            .wrapping_sub(MANIFEST_FIXED_LEN as uint32_t)
            .wrapping_sub(tmp_len)
            .wrapping_div(
                (5 as ::core::ffi::c_int * 4 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int) as uint32_t,
            )
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (too many manifest entries for size of manifest)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    mydata = (if phar_globals.persist as ::core::ffi::c_int != 0 {
        __zend_calloc(1 as size_t, ::core::mem::size_of::<phar_archive_data>() as size_t)
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<phar_archive_data>() as size_t)
    }) as *mut phar_archive_data;
    (*mydata).set_is_persistent(phar_globals.persist as uint32_t as uint32_t);
    (*mydata).manifest.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*mydata).mounted_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*mydata).virtual_dirs.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    if (buffer.offset(4 as ::core::ffi::c_int as isize) > endbuffer)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    memcpy(
        &raw mut len as *mut ::core::ffi::c_void,
        buffer as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
    buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
    if (*mydata).is_persistent() != 0 {
        if php_zend_type_core::value_is_zero(len) {
            if (buffer.offset(4 as ::core::ffi::c_int as isize) > endbuffer)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                _efree(savebuf as *mut ::core::ffi::c_void);
                if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                    phar_destroy_phar_data(mydata);
                }
                if php_zend_type_core::ptr_is_present(signature.is_null()) {
                    if phar_globals.persist as ::core::ffi::c_int != 0 {
                        free(signature as *mut ::core::ffi::c_void);
                    } else {
                        _efree(signature as *mut ::core::ffi::c_void);
                    };
                }
                if php_zend_type_core::ptr_is_present(fp.is_null()) {
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"internal corruption of phar \"%s\" (truncated manifest header)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            }
            memcpy(
                &raw mut len as *mut ::core::ffi::c_void,
                buffer as *const ::core::ffi::c_void,
                ::core::mem::size_of::<uint32_t>() as size_t,
            );
            buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        }
    }
    if len as size_t > endbuffer.offset_from(buffer) as ::core::ffi::c_long as size_t {
        _efree(savebuf as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(mydata.is_null()) {
            phar_destroy_phar_data(mydata);
        }
        if php_zend_type_core::ptr_is_present(signature.is_null()) {
            if phar_globals.persist as ::core::ffi::c_int != 0 {
                free(signature as *mut ::core::ffi::c_void);
            } else {
                _efree(signature as *mut ::core::ffi::c_void);
            };
        }
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal corruption of phar \"%s\" (trying to read past buffer end)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    phar_parse_metadata_lazy(
        buffer,
        &raw mut (*mydata).metadata_tracker,
        len,
        (*mydata).is_persistent() != 0,
    );
    buffer = buffer.offset(len as isize);
    _zend_hash_init(
        &raw mut (*mydata).manifest,
        manifest_count,
        Some(destroy_phar_manifest_entry as unsafe extern "C" fn(*mut zval) -> ()),
        (*mydata).is_persistent() != 0,
    );
    _zend_hash_init(
        &raw mut (*mydata).mounted_dirs,
        5 as uint32_t,
        None,
        (*mydata).is_persistent() != 0,
    );
    _zend_hash_init(
        &raw mut (*mydata).virtual_dirs,
        manifest_count.wrapping_mul(2 as uint32_t),
        None,
        (*mydata).is_persistent() != 0,
    );
    (*mydata).fname = if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
        zend_strndup(fname, fname_len)
    } else {
        _estrndup(fname, fname_len)
    };
    (*mydata).fname_len = fname_len as uint32_t;
    offset = halt_offset + manifest_len as zend_long + 4 as zend_long;
    memset(
        &raw mut entry as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<phar_entry_info>() as size_t,
    );
    entry.phar = mydata;
    entry.fp_type = PHAR_FP;
    entry.set_is_persistent((*mydata).is_persistent() as uint32_t);
    manifest_index = 0 as uint32_t;
    while manifest_index < manifest_count {
        if buffer.offset(28 as ::core::ffi::c_int as isize) > endbuffer {
            _efree(savebuf as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                phar_destroy_phar_data(mydata);
            }
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                if phar_globals.persist as ::core::ffi::c_int != 0 {
                    free(signature as *mut ::core::ffi::c_void);
                } else {
                    _efree(signature as *mut ::core::ffi::c_void);
                };
            }
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"internal corruption of phar \"%s\" (truncated manifest entry)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        let mut filename_len: uint32_t = 0;
        memcpy(
            &raw mut filename_len as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        if php_zend_type_core::value_is_zero(filename_len) {
            _efree(savebuf as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                phar_destroy_phar_data(mydata);
            }
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                if phar_globals.persist as ::core::ffi::c_int != 0 {
                    free(signature as *mut ::core::ffi::c_void);
                } else {
                    _efree(signature as *mut ::core::ffi::c_void);
                };
            }
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"zero-length filename encountered in phar \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        if entry.is_persistent() != 0 {
            entry.manifest_pos = manifest_index;
        }
        if filename_len as size_t
            > (endbuffer.offset_from(buffer) as ::core::ffi::c_long
                - 24 as ::core::ffi::c_long) as size_t
        {
            _efree(savebuf as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                phar_destroy_phar_data(mydata);
            }
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                if phar_globals.persist as ::core::ffi::c_int != 0 {
                    free(signature as *mut ::core::ffi::c_void);
                } else {
                    _efree(signature as *mut ::core::ffi::c_void);
                };
            }
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"internal corruption of phar \"%s\" (truncated manifest entry)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        if manifest_ver as ::core::ffi::c_int & PHAR_API_VER_MASK >= PHAR_API_MIN_DIR
            && *buffer.offset(filename_len.wrapping_sub(1 as uint32_t) as isize)
                as ::core::ffi::c_int == '/' as i32
        {
            entry.set_is_dir(1 as uint32_t as uint32_t);
        } else {
            entry.set_is_dir(0 as uint32_t as uint32_t);
        }
        phar_add_virtual_dirs(mydata, buffer, filename_len as size_t);
        let mut filename_raw: *const ::core::ffi::c_char = buffer;
        buffer = buffer.offset(filename_len as isize);
        memcpy(
            &raw mut entry.uncompressed_filesize as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        memcpy(
            &raw mut entry.timestamp as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        if offset == halt_offset + manifest_len as zend_long + 4 as zend_long {
            (*mydata).min_timestamp = entry.timestamp;
            (*mydata).max_timestamp = entry.timestamp;
        } else if (*mydata).min_timestamp > entry.timestamp {
            (*mydata).min_timestamp = entry.timestamp;
        } else if (*mydata).max_timestamp < entry.timestamp {
            (*mydata).max_timestamp = entry.timestamp;
        }
        memcpy(
            &raw mut entry.compressed_filesize as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        memcpy(
            &raw mut entry.crc32 as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        memcpy(
            &raw mut entry.flags as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        if entry.is_dir() != 0 {
            filename_len = filename_len.wrapping_sub(1);
            entry.flags |= PHAR_ENT_PERM_DEF_DIR as uint32_t;
        }
        entry.filename = zend_string_init(
            filename_raw,
            filename_len as size_t,
            entry.is_persistent() != 0,
        ) as *mut zend_string;
        entry.is_persistent() != 0;
        memcpy(
            &raw mut len as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint32_t>() as size_t,
        );
        buffer = buffer.offset(4 as ::core::ffi::c_int as isize);
        if len as size_t > endbuffer.offset_from(buffer) as ::core::ffi::c_long as size_t
        {
            zend_string_free(entry.filename as *mut zend_string);
            _efree(savebuf as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                phar_destroy_phar_data(mydata);
            }
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                if phar_globals.persist as ::core::ffi::c_int != 0 {
                    free(signature as *mut ::core::ffi::c_void);
                } else {
                    _efree(signature as *mut ::core::ffi::c_void);
                };
            }
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"internal corruption of phar \"%s\" (truncated manifest entry)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        entry.metadata_tracker.val.u1.type_info = IS_UNDEF as uint32_t;
        entry.metadata_tracker.str_0 = ::core::ptr::null_mut::<zend_string>();
        phar_parse_metadata_lazy(
            buffer,
            &raw mut entry.metadata_tracker,
            len,
            entry.is_persistent() != 0,
        );
        buffer = buffer.offset(len as isize);
        entry.offset_abs = offset;
        entry.offset = entry.offset_abs;
        offset += entry.compressed_filesize as zend_long;
        match entry.flags & PHAR_ENT_COMPRESSION_MASK as uint32_t {
            4096 => {
                if !phar_globals.has_zlib {
                    phar_metadata_tracker_free(
                        &raw mut entry.metadata_tracker,
                        entry.is_persistent() != 0,
                    );
                    zend_string_free(entry.filename as *mut zend_string);
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                        phar_destroy_phar_data(mydata);
                    }
                    if php_zend_type_core::ptr_is_present(signature.is_null()) {
                        if phar_globals.persist as ::core::ffi::c_int != 0 {
                            free(signature as *mut ::core::ffi::c_void);
                        } else {
                            _efree(signature as *mut ::core::ffi::c_void);
                        };
                    }
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"zlib extension is required for gz compressed .phar file \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
            }
            8192 => {
                if !phar_globals.has_bz2 {
                    phar_metadata_tracker_free(
                        &raw mut entry.metadata_tracker,
                        entry.is_persistent() != 0,
                    );
                    zend_string_free(entry.filename as *mut zend_string);
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                        phar_destroy_phar_data(mydata);
                    }
                    if php_zend_type_core::ptr_is_present(signature.is_null()) {
                        if phar_globals.persist as ::core::ffi::c_int != 0 {
                            free(signature as *mut ::core::ffi::c_void);
                        } else {
                            _efree(signature as *mut ::core::ffi::c_void);
                        };
                    }
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"bz2 extension is required for bzip2 compressed .phar file \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
            }
            _ => {
                if entry.uncompressed_filesize != entry.compressed_filesize {
                    phar_metadata_tracker_free(
                        &raw mut entry.metadata_tracker,
                        entry.is_persistent() != 0,
                    );
                    zend_string_free(entry.filename as *mut zend_string);
                    _efree(savebuf as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                        phar_destroy_phar_data(mydata);
                    }
                    if php_zend_type_core::ptr_is_present(signature.is_null()) {
                        if phar_globals.persist as ::core::ffi::c_int != 0 {
                            free(signature as *mut ::core::ffi::c_void);
                        } else {
                            _efree(signature as *mut ::core::ffi::c_void);
                        };
                    }
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"internal corruption of phar \"%s\" (compressed and uncompressed size does not match for uncompressed entry)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
            }
        }
        manifest_flags |= entry.flags & PHAR_ENT_COMPRESSION_MASK as uint32_t;
        entry
            .set_is_crc_checked(
                (if php_zend_type_core::flags_any_set(manifest_flags, PHAR_HDR_SIGNATURE as uint32_t) {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as uint32_t as uint32_t,
            );
        phar_set_inode(&raw mut entry);
        if (*mydata).is_persistent() != 0 {
            str = zend_string_init_interned
                .expect(
                    "non-null function pointer",
                )(
                &raw mut (*entry.filename).val as *mut ::core::ffi::c_char,
                (*entry.filename).len,
                1 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
        } else {
            str = entry.filename;
        }
        if zend_hash_add_mem(
                &raw mut (*mydata).manifest,
                str as *mut zend_string,
                &raw mut entry as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<phar_entry_info>() as size_t,
            )
            .is_null()
        {
            phar_metadata_tracker_free(
                &raw mut entry.metadata_tracker,
                entry.is_persistent() != 0,
            );
            zend_string_free(entry.filename as *mut zend_string);
        }
        if (*mydata).is_persistent() != 0 {
            zend_string_release(str as *mut zend_string);
        }
        manifest_index = manifest_index.wrapping_add(1);
    }
    ap_php_snprintf(
        &raw mut (*mydata).version as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
        b"%u.%u.%u\0" as *const u8 as *const ::core::ffi::c_char,
        manifest_ver as ::core::ffi::c_int >> 12 as ::core::ffi::c_int,
        manifest_ver as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
            & 0xf as ::core::ffi::c_int,
        manifest_ver as ::core::ffi::c_int >> 4 as ::core::ffi::c_int
            & 0xf as ::core::ffi::c_int,
    );
    (*mydata).halt_offset = halt_offset as size_t;
    (*mydata).flags = manifest_flags;
    endbuffer = strrchr((*mydata).fname, '/' as i32);
    if php_zend_type_core::ptr_is_present(endbuffer.is_null()) {
        (*mydata).ext = memchr(
            endbuffer as *const ::core::ffi::c_void,
            '.' as i32,
            (*mydata).fname.offset(fname_len as isize).offset_from(endbuffer)
                as ::core::ffi::c_long as size_t,
        ) as *mut ::core::ffi::c_char;
        if (*mydata).ext == endbuffer {
            (*mydata).ext = memchr(
                endbuffer.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                '.' as i32,
                ((*mydata).fname.offset(fname_len as isize).offset_from(endbuffer)
                    as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
            ) as *mut ::core::ffi::c_char;
        }
        if php_zend_type_core::ptr_is_present((*mydata).ext.is_null()) {
            (*mydata).ext_len = (*mydata)
                .fname
                .offset((*mydata).fname_len as isize)
                .offset_from((*mydata).ext) as ::core::ffi::c_long as uint32_t;
        }
    }
    (*mydata).alias = if php_zend_type_core::ptr_is_present(alias.is_null()) {
        if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
            zend_strndup(alias, alias_len)
        } else {
            _estrndup(alias, alias_len)
        }
    } else if (*mydata).is_persistent() as ::core::ffi::c_int != 0 {
        zend_strndup((*mydata).fname, fname_len)
    } else {
        _estrndup((*mydata).fname, fname_len)
    };
    (*mydata).alias_len = (if php_zend_type_core::ptr_is_present(alias.is_null()) { alias_len } else { fname_len })
        as uint32_t;
    (*mydata).sig_flags = sig_flags;
    (*mydata).fp = fp;
    (*mydata).sig_len = sig_len as uint32_t;
    (*mydata).signature = signature;
    phar_request_initialize();
    if php_zend_type_core::value_is_nonzero(register_alias) {
        let mut fd_ptr: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        (*mydata).set_is_temporary_alias(temp_alias as uint32_t as uint32_t);
        if !phar_validate_alias((*mydata).alias, (*mydata).alias_len as size_t) {
            signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
            fp = ::core::ptr::null_mut::<php_stream>();
            _efree(savebuf as *mut ::core::ffi::c_void);
            if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                phar_destroy_phar_data(mydata);
            }
            if php_zend_type_core::ptr_is_present(signature.is_null()) {
                if phar_globals.persist as ::core::ffi::c_int != 0 {
                    free(signature as *mut ::core::ffi::c_void);
                } else {
                    _efree(signature as *mut ::core::ffi::c_void);
                };
            }
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"Cannot open archive \"%s\", invalid alias\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        fd_ptr = zend_hash_str_find_ptr(
            &raw mut phar_globals.phar_alias_map,
            alias,
            alias_len,
        ) as *mut phar_archive_data;
        if php_zend_type_core::ptr_is_present(fd_ptr.is_null()) {
            if SUCCESS as ::core::ffi::c_int
                != phar_free_alias(fd_ptr, alias, alias_len) as ::core::ffi::c_int
            {
                signature = ::core::ptr::null_mut::<::core::ffi::c_char>();
                fp = ::core::ptr::null_mut::<php_stream>();
                _efree(savebuf as *mut ::core::ffi::c_void);
                if php_zend_type_core::ptr_is_present(mydata.is_null()) {
                    phar_destroy_phar_data(mydata);
                }
                if php_zend_type_core::ptr_is_present(signature.is_null()) {
                    if phar_globals.persist as ::core::ffi::c_int != 0 {
                        free(signature as *mut ::core::ffi::c_void);
                    } else {
                        _efree(signature as *mut ::core::ffi::c_void);
                    };
                }
                if php_zend_type_core::ptr_is_present(fp.is_null()) {
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"Cannot open archive \"%s\", alias is already in use by existing archive\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            }
        }
        if (*mydata).is_persistent() != 0 {
            str = zend_string_init_interned
                .expect(
                    "non-null function pointer",
                )(alias, alias_len, 1 as ::core::ffi::c_int != 0) as *mut zend_string;
        } else {
            str = zend_string_init(alias, alias_len, 0 as ::core::ffi::c_int != 0)
                as *mut zend_string;
        }
        zend_hash_add_ptr(
            &raw mut phar_globals.phar_alias_map,
            str as *mut zend_string,
            mydata as *mut ::core::ffi::c_void,
        );
        zend_string_release(str as *mut zend_string);
    } else {
        (*mydata).set_is_temporary_alias(1 as uint32_t as uint32_t);
    }
    if (*mydata).is_persistent() != 0 {
        str = zend_string_init_interned
            .expect(
                "non-null function pointer",
            )((*mydata).fname, fname_len, 1 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    } else {
        str = zend_string_init((*mydata).fname, fname_len, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    }
    zend_hash_add_ptr(
        &raw mut phar_globals.phar_fname_map,
        str as *mut zend_string,
        mydata as *mut ::core::ffi::c_void,
    );
    zend_string_release(str as *mut zend_string);
    _efree(savebuf as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(pphar.is_null()) {
        *pphar = mydata;
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_or_create_filename(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut is_data: bool,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut ext_str: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut z: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut my_error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ext_len: size_t = 0;
    let mut test: *mut *mut phar_archive_data = ::core::ptr::null_mut::<
        *mut phar_archive_data,
    >();
    let mut unused: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    test = &raw mut unused;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !(phar_detect_phar_fname_ext(
        fname,
        fname_len,
        &raw mut ext_str,
        &raw mut ext_len,
        !is_data as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int)
    {
        if FAILURE as ::core::ffi::c_int
            == phar_detect_phar_fname_ext(
                fname,
                fname_len,
                &raw mut ext_str,
                &raw mut ext_len,
                !is_data as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                if ext_len == -(2 as ::core::ffi::c_int) as size_t {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"Cannot create a phar archive from a URL like \"%s\". Phar objects can only be created from local files\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                } else {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"Cannot create phar '%s', file extension (or combination) not recognised or the directory does not exist\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
            }
            return FAILURE;
        }
    }
    if phar_open_parsed_phar(
        fname,
        fname_len,
        alias,
        alias_len,
        is_data,
        options,
        test,
        &raw mut my_error,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(pphar.is_null()) {
            *pphar = *test;
        }
        if (**test).is_data() as ::core::ffi::c_int != 0 && (**test).is_tar() == 0
            && (**test).is_zip() == 0
        {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"Cannot open '%s' as a PharData object. Use Phar::__construct() for executable archives\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        if phar_globals.readonly as ::core::ffi::c_int != 0 && (**test).is_data() == 0
            && ((**test).is_tar() as ::core::ffi::c_int != 0
                || (**test).is_zip() as ::core::ffi::c_int != 0)
        {
            let mut stub: *mut phar_entry_info = ::core::ptr::null_mut::<
                phar_entry_info,
            >();
            stub = zend_hash_str_find_ptr(
                &raw mut (**test).manifest,
                b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut phar_entry_info;
            if php_zend_type_core::ptr_is_absent(stub.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"'%s' is not a phar archive. Use PharData::__construct() for a standard zip or tar archive\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
                return FAILURE;
            }
        }
        if !phar_globals.readonly || (**test).is_data() as ::core::ffi::c_int != 0 {
            (**test).set_is_writeable(1 as uint32_t as uint32_t);
        }
        return SUCCESS;
    } else if php_zend_type_core::ptr_is_present(my_error.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            *error = my_error;
        } else {
            _efree(my_error as *mut ::core::ffi::c_void);
        }
        return FAILURE;
    }
    if ext_len > 3 as size_t
        && {
            z = memchr(ext_str as *const ::core::ffi::c_void, 'z' as i32, ext_len)
                as *const ::core::ffi::c_char;
            php_zend_type_core::ptr_is_present(z.is_null())
        }
        && ext_str.offset(ext_len as isize).offset_from(z) as ::core::ffi::c_long
            >= 2 as ::core::ffi::c_long
        && memcmp(
            z.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            b"ip\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            2 as size_t,
        ) == 0
    {
        return phar_open_or_create_zip(
            fname,
            fname_len,
            alias,
            alias_len,
            is_data as ::core::ffi::c_int,
            options,
            pphar,
            error,
        ) as zend_result;
    }
    if ext_len > 3 as size_t
        && {
            z = memchr(ext_str as *const ::core::ffi::c_void, 't' as i32, ext_len)
                as *const ::core::ffi::c_char;
            php_zend_type_core::ptr_is_present(z.is_null())
        }
        && ext_str.offset(ext_len as isize).offset_from(z) as ::core::ffi::c_long
            >= 2 as ::core::ffi::c_long
        && memcmp(
            z.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            b"ar\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            2 as size_t,
        ) == 0
    {
        return phar_open_or_create_tar(
            fname,
            fname_len,
            alias,
            alias_len,
            is_data as ::core::ffi::c_int,
            options,
            pphar,
            error,
        );
    }
    return phar_create_or_parse_filename(
        fname,
        fname_len,
        alias,
        alias_len,
        is_data,
        options,
        pphar,
        error,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phar_create_or_parse_filename(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut is_data: bool,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut mydata: *mut phar_archive_data = ::core::ptr::null_mut::<
        phar_archive_data,
    >();
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut actual: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(pphar.is_null()) {
        pphar = &raw mut mydata;
    }
    if php_check_open_basedir(fname) != 0 {
        return FAILURE;
    }
    fp = _php_stream_open_wrapper_ex(
        fname,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int | 0 as ::core::ffi::c_int,
        &raw mut actual,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        fname = &raw mut (*actual).val as *mut ::core::ffi::c_char;
        fname_len = (*actual).len;
    }
    if php_zend_type_core::ptr_is_present(fp.is_null()) {
        if phar_open_from_fp(
            fp,
            fname,
            fname_len,
            alias,
            alias_len,
            options,
            pphar,
            error,
        ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            if (**pphar).is_data() as ::core::ffi::c_int != 0 || !phar_globals.readonly {
                (**pphar).set_is_writeable(1 as uint32_t as uint32_t);
            }
            if php_zend_type_core::ptr_is_present(actual.is_null()) {
                zend_string_release_ex(
                    actual as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            return SUCCESS;
        } else {
            if php_zend_type_core::ptr_is_present(actual.is_null()) {
                zend_string_release_ex(
                    actual as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            return FAILURE;
        }
    }
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        zend_string_release_ex(actual as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    if phar_globals.readonly as ::core::ffi::c_int != 0 && !is_data {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS as uint32_t) {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"creating archive \"%s\" disabled by the php.ini setting phar.readonly\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
        }
        return FAILURE;
    }
    mydata = _ecalloc(1 as size_t, ::core::mem::size_of::<phar_archive_data>() as size_t)
        as *mut phar_archive_data;
    (*mydata).fname = expand_filepath(
        fname,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent((*mydata).fname.is_null()) {
        _efree(mydata as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    fname_len = strlen((*mydata).fname);
    p = strrchr((*mydata).fname, '/' as i32);
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        (*mydata).ext = memchr(
            p as *const ::core::ffi::c_void,
            '.' as i32,
            (*mydata).fname.offset(fname_len as isize).offset_from(p)
                as ::core::ffi::c_long as size_t,
        ) as *mut ::core::ffi::c_char;
        if (*mydata).ext == p {
            (*mydata).ext = memchr(
                p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                '.' as i32,
                ((*mydata).fname.offset(fname_len as isize).offset_from(p)
                    as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
            ) as *mut ::core::ffi::c_char;
        }
        if php_zend_type_core::ptr_is_present((*mydata).ext.is_null()) {
            (*mydata).ext_len = (*mydata)
                .fname
                .offset(fname_len as isize)
                .offset_from((*mydata).ext) as ::core::ffi::c_long as uint32_t;
        }
    }
    if php_zend_type_core::ptr_is_present(pphar.is_null()) {
        *pphar = mydata;
    }
    _zend_hash_init(
        &raw mut (*mydata).manifest,
        ::core::mem::size_of::<phar_entry_info>() as uint32_t,
        Some(destroy_phar_manifest_entry as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut (*mydata).mounted_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        0 as ::core::ffi::c_int != 0,
    );
    _zend_hash_init(
        &raw mut (*mydata).virtual_dirs,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as uint32_t,
        None,
        (*mydata).is_persistent() != 0,
    );
    (*mydata).fname_len = fname_len as uint32_t;
    ap_php_snprintf(
        &raw mut (*mydata).version as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_PHAR_API_VERSION.as_ptr(),
    );
    (*mydata)
        .set_is_temporary_alias(
            (if php_zend_type_core::ptr_is_present(alias.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as uint32_t as uint32_t,
        );
    (*mydata).fp = ::core::ptr::null_mut::<php_stream>();
    (*mydata).set_is_writeable(1 as uint32_t as uint32_t);
    (*mydata).set_is_brandnew(1 as uint32_t as uint32_t);
    phar_request_initialize();
    zend_hash_str_add_ptr(
        &raw mut phar_globals.phar_fname_map,
        (*mydata).fname,
        fname_len,
        mydata as *mut ::core::ffi::c_void,
    );
    if is_data {
        alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
        alias_len = 0 as size_t;
        (*mydata).set_is_data(1 as uint32_t as uint32_t);
        (*mydata).set_is_tar(1 as uint32_t as uint32_t);
    } else {
        let mut fd_ptr: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        if php_zend_type_core::ptr_is_present(alias.is_null())
            && {
                fd_ptr = zend_hash_str_find_ptr(
                    &raw mut phar_globals.phar_alias_map,
                    alias,
                    alias_len,
                ) as *mut phar_archive_data;
                php_zend_type_core::ptr_is_present(fd_ptr.is_null())
            }
        {
            if SUCCESS as ::core::ffi::c_int
                != phar_free_alias(fd_ptr, alias, alias_len) as ::core::ffi::c_int
            {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        4096 as size_t,
                        b"phar error: phar \"%s\" cannot set alias \"%s\", already in use by another phar archive\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*mydata).fname,
                        alias,
                    );
                }
                zend_hash_str_del(
                    &raw mut phar_globals.phar_fname_map,
                    (*mydata).fname,
                    fname_len,
                );
                if php_zend_type_core::ptr_is_present(pphar.is_null()) {
                    *pphar = ::core::ptr::null_mut::<phar_archive_data>();
                }
                return FAILURE;
            }
        }
        (*mydata).alias = if php_zend_type_core::ptr_is_present(alias.is_null()) {
            _estrndup(alias, alias_len)
        } else {
            _estrndup((*mydata).fname, fname_len)
        };
        (*mydata).alias_len = (if php_zend_type_core::ptr_is_present(alias.is_null()) { alias_len } else { fname_len })
            as uint32_t;
    }
    if php_zend_type_core::value_is_nonzero(alias_len) && php_zend_type_core::ptr_is_present(alias.is_null()) {
        if zend_hash_str_add_ptr(
                &raw mut phar_globals.phar_alias_map,
                alias,
                alias_len,
                mydata as *mut ::core::ffi::c_void,
            )
            .is_null()
        {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS as uint32_t) {
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"archive \"%s\" cannot be associated with alias \"%s\", already in use\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                        alias,
                    );
                }
            }
            zend_hash_str_del(
                &raw mut phar_globals.phar_fname_map,
                (*mydata).fname,
                fname_len,
            );
            if php_zend_type_core::ptr_is_present(pphar.is_null()) {
                *pphar = ::core::ptr::null_mut::<phar_archive_data>();
            }
            return FAILURE;
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_from_filename(
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut actual: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut is_data: bool = false_0 != 0;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if strstr(fname, b".phar\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        is_data = true_0 != 0;
    }
    if phar_open_parsed_phar(
        fname,
        fname_len,
        alias,
        alias_len,
        is_data,
        options,
        pphar,
        error,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS
    } else if php_zend_type_core::ptr_is_present(error.is_null()) && php_zend_type_core::ptr_is_present((*error).is_null()) {
        return FAILURE
    }
    if php_check_open_basedir(fname) != 0 {
        return FAILURE;
    }
    fp = _php_stream_open_wrapper_ex(
        fname,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int,
        &raw mut actual,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS as uint32_t) {
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"unable to open phar for reading \"%s\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    fname,
                );
            }
        }
        if php_zend_type_core::ptr_is_present(actual.is_null()) {
            zend_string_release_ex(
                actual as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        fname = &raw mut (*actual).val as *mut ::core::ffi::c_char;
        fname_len = (*actual).len;
    }
    let mut ret: zend_result = phar_open_from_fp(
        fp,
        fname,
        fname_len,
        alias,
        alias_len,
        options,
        pphar,
        error,
    );
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        zend_string_release_ex(actual as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    return ret;
}
unsafe extern "C" fn phar_open_from_fp(
    mut fp: *mut php_stream,
    mut fname: *mut ::core::ffi::c_char,
    mut fname_len: size_t,
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut options: uint32_t,
    mut pphar: *mut *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    static mut token: [::core::ffi::c_char; 19] = unsafe {
        ::core::mem::transmute::<
            [u8; 19],
            [::core::ffi::c_char; 19],
        >(*b"__HALT_COMPILER();\0")
    };
    static mut zip_magic: [::core::ffi::c_char; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"PK\x03\x04\0")
    };
    static mut gz_magic: [::core::ffi::c_char; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"\x1F\x8B\x08\0")
    };
    static mut bz_magic: [::core::ffi::c_char; 4] = unsafe {
        ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"BZh\0")
    };
    let mut pos: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut test: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut recursion_count: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let window_size: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
    let mut buffer: [::core::ffi::c_char; 1043] = [0; 1043];
    let readsize: zend_long = (::core::mem::size_of::<[::core::ffi::c_char; 1043]>()
        as usize)
        .wrapping_sub(::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
        as zend_long;
    let tokenlen: zend_long = (::core::mem::size_of::<[::core::ffi::c_char; 19]>()
        as usize)
        .wrapping_sub(1 as usize) as zend_long;
    let mut halt_offset: zend_long = 0;
    let mut got: ssize_t = 0;
    let mut compression: uint32_t = PHAR_FILE_COMPRESSED_NONE as uint32_t;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if -(1 as ::core::ffi::c_int) == _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET) {
        if php_zend_type_core::ptr_is_present(fp.is_null()) {
            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
        }
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"cannot rewind phar \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                fname,
            );
        }
        return FAILURE;
    }
    buffer[(::core::mem::size_of::<[::core::ffi::c_char; 1043]>() as usize)
        .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
    memset(
        &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        32 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t,
    );
    halt_offset = 0 as zend_long;
    while !_php_stream_eof(fp) {
        got = _php_stream_read(
            fp,
            (&raw mut buffer as *mut ::core::ffi::c_char).offset(tokenlen as isize),
            readsize as size_t,
        );
        if got < tokenlen as ssize_t {
            if php_zend_type_core::ptr_is_present(fp.is_null()) {
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
            }
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"internal corruption of phar \"%s\" (truncated entry)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fname,
                );
            }
            return FAILURE;
        }
        if php_zend_type_core::value_is_zero(test) && php_zend_type_core::value_is_nonzero(recursion_count) {
            test = '\u{1}' as i32 as ::core::ffi::c_char;
            pos = (&raw mut buffer as *mut ::core::ffi::c_char)
                .offset(tokenlen as isize);
            if memcmp(
                pos as *const ::core::ffi::c_void,
                &raw const gz_magic as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                3 as size_t,
            ) == 0
            {
                let mut err: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
                let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
                    php_stream_filter,
                >();
                let mut temp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                let mut filterparams: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                if !phar_globals.has_zlib {
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to decompress gzipped phar archive \"%s\" to temporary file, enable zlib extension in php.ini\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                temp = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
                if php_zend_type_core::ptr_is_absent(temp.is_null()) {
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to create temporary file for decompression of gzipped phar archive \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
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
                let mut __z: *mut zval = &raw mut filterparams;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                add_assoc_long_ex(
                    &raw mut filterparams,
                    b"window\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    (MAX_WBITS + 32 as ::core::ffi::c_int) as zend_long,
                );
                _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
                filter = php_stream_filter_create(
                    b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut filterparams,
                    (*fp).is_persistent() as uint8_t,
                );
                if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                    err = 1 as ::core::ffi::c_char;
                    add_assoc_long_ex(
                        &raw mut filterparams,
                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        MAX_WBITS as zend_long,
                    );
                    filter = php_stream_filter_create(
                        b"zlib.inflate\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut filterparams,
                        (*fp).is_persistent() as uint8_t,
                    );
                    zend_array_destroy(filterparams.value.arr as *mut HashTable);
                    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                        _php_stream_free(temp, PHP_STREAM_FREE_CLOSE);
                        if php_zend_type_core::ptr_is_present(fp.is_null()) {
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                0 as size_t,
                                b"unable to decompress gzipped phar archive \"%s\", ext/zlib is buggy in PHP versions older than 5.2.6\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                fname,
                            );
                        }
                        return FAILURE;
                    }
                } else {
                    zend_array_destroy(filterparams.value.arr as *mut HashTable);
                }
                _php_stream_filter_append(&raw mut (*temp).writefilters, filter);
                if SUCCESS as ::core::ffi::c_int
                    != _php_stream_copy_to_stream_ex(
                        fp,
                        temp,
                        -(1 as ::core::ffi::c_int) as size_t,
                        ::core::ptr::null_mut::<size_t>(),
                    ) as ::core::ffi::c_int
                {
                    php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                    if php_zend_type_core::value_is_nonzero(err) {
                        _php_stream_free(temp, PHP_STREAM_FREE_CLOSE);
                        if php_zend_type_core::ptr_is_present(fp.is_null()) {
                            _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                        }
                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                            zend_spprintf(
                                error,
                                0 as size_t,
                                b"unable to decompress gzipped phar archive \"%s\", ext/zlib is buggy in PHP versions older than 5.2.6\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                fname,
                            );
                        }
                        return FAILURE;
                    }
                    _php_stream_free(temp, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to decompress gzipped phar archive \"%s\" to temporary file\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                _php_stream_filter_flush(filter, 1 as ::core::ffi::c_int != 0);
                php_stream_filter_remove(filter, 1 as ::core::ffi::c_int != 0);
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                fp = temp;
                _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
                compression = PHAR_FILE_COMPRESSED_GZ as uint32_t;
                test = '\0' as i32 as ::core::ffi::c_char;
                recursion_count -= 1;
                if !(php_zend_type_core::value_is_zero(recursion_count)) {
                    continue;
                }
                if php_zend_type_core::ptr_is_present(fp.is_null()) {
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to decompress gzipped phar archive \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            } else if memcmp(
                pos as *const ::core::ffi::c_void,
                &raw const bz_magic as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                3 as size_t,
            ) == 0
            {
                let mut filter_0: *mut php_stream_filter = ::core::ptr::null_mut::<
                    php_stream_filter,
                >();
                let mut temp_0: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                if !phar_globals.has_bz2 {
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to decompress bzipped phar archive \"%s\" to temporary file, enable bz2 extension in php.ini\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                temp_0 = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
                if php_zend_type_core::ptr_is_absent(temp_0.is_null()) {
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to create temporary file for decompression of bzipped phar archive \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
                filter_0 = php_stream_filter_create(
                    b"bzip2.decompress\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null_mut::<zval>(),
                    (*fp).is_persistent() as uint8_t,
                );
                if php_zend_type_core::ptr_is_absent(filter_0.is_null()) {
                    _php_stream_free(temp_0, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to decompress bzipped phar archive \"%s\", filter creation failed\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                _php_stream_filter_append(&raw mut (*temp_0).writefilters, filter_0);
                if SUCCESS as ::core::ffi::c_int
                    != _php_stream_copy_to_stream_ex(
                        fp,
                        temp_0,
                        -(1 as ::core::ffi::c_int) as size_t,
                        ::core::ptr::null_mut::<size_t>(),
                    ) as ::core::ffi::c_int
                {
                    php_stream_filter_remove(filter_0, 1 as ::core::ffi::c_int != 0);
                    _php_stream_free(temp_0, PHP_STREAM_FREE_CLOSE);
                    if php_zend_type_core::ptr_is_present(fp.is_null()) {
                        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                    }
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to decompress bzipped phar archive \"%s\" to temporary file\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            fname,
                        );
                    }
                    return FAILURE;
                }
                _php_stream_filter_flush(filter_0, 1 as ::core::ffi::c_int != 0);
                php_stream_filter_remove(filter_0, 1 as ::core::ffi::c_int != 0);
                _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                fp = temp_0;
                _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
                compression = PHAR_FILE_COMPRESSED_BZ2 as uint32_t;
                test = '\0' as i32 as ::core::ffi::c_char;
                recursion_count -= 1;
                if !(php_zend_type_core::value_is_zero(recursion_count)) {
                    continue;
                }
                if php_zend_type_core::ptr_is_present(fp.is_null()) {
                    _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
                }
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to decompress bzipped phar archive \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                }
                return FAILURE;
            } else {
                if memcmp(
                    pos as *const ::core::ffi::c_void,
                    &raw const zip_magic as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
                {
                    _php_stream_seek(fp, 0 as zend_off_t, 2 as ::core::ffi::c_int);
                    return phar_parse_zipfile(
                        fp,
                        fname,
                        fname_len,
                        alias,
                        alias_len,
                        pphar,
                        error,
                    ) as zend_result;
                }
                if got >= 512 as ssize_t {
                    if phar_is_tar(pos as *mut ::core::ffi::c_char, fname) {
                        _php_stream_seek(fp, 0 as zend_off_t, SEEK_SET);
                        return phar_parse_tarfile(
                            fp,
                            fname,
                            fname_len,
                            alias,
                            alias_len,
                            pphar,
                            compression,
                            error,
                        );
                    }
                }
            }
        }
        if php_zend_type_core::value_is_positive(got)
            && {
                pos = zend_memnistr(
                    &raw mut buffer as *mut ::core::ffi::c_char,
                    &raw const token as *const ::core::ffi::c_char,
                    tokenlen as size_t,
                    (&raw mut buffer as *mut ::core::ffi::c_char)
                        .offset(got as isize)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize
                                as isize,
                        ),
                );
                php_zend_type_core::ptr_is_present(pos.is_null())
            }
        {
            halt_offset = (halt_offset as ::core::ffi::c_long
                + pos.offset_from(&raw mut buffer as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long) as zend_long;
            return phar_parse_pharfile(
                fp,
                fname,
                fname_len,
                alias,
                alias_len,
                halt_offset,
                pphar,
                compression,
                error,
            );
        }
        halt_offset = (halt_offset as ::core::ffi::c_long + got as ::core::ffi::c_long)
            as zend_long;
        memmove(
            &raw mut buffer as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (&raw mut buffer as *mut ::core::ffi::c_char).offset(window_size as isize)
                as *const ::core::ffi::c_void,
            tokenlen as size_t,
        );
    }
    if php_zend_type_core::ptr_is_present(fp.is_null()) {
        _php_stream_free(fp, PHP_STREAM_FREE_CLOSE);
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        zend_spprintf(
            error,
            0 as size_t,
            b"internal corruption of phar \"%s\" (__HALT_COMPILER(); not found)\0"
                as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
    }
    return FAILURE;
}
pub const MAX_WBITS: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
unsafe extern "C" fn phar_analyze_path(
    mut fname: *const ::core::ffi::c_char,
    mut ext: *const ::core::ffi::c_char,
    mut ext_len: size_t,
    mut for_create: ::core::ffi::c_int,
) -> zend_result {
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
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        },
    };
    let mut realpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut filename: *mut ::core::ffi::c_char = _estrndup(
        fname,
        (ext.offset_from(fname) as ::core::ffi::c_long as size_t).wrapping_add(ext_len),
    );
    realpath = expand_filepath(filename, ::core::ptr::null_mut::<::core::ffi::c_char>());
    if php_zend_type_core::ptr_is_present(realpath.is_null()) {
        if zend_hash_str_exists(
            &raw mut phar_globals.phar_fname_map,
            realpath,
            strlen(realpath),
        ) {
            _efree(realpath as *mut ::core::ffi::c_void);
            _efree(filename as *mut ::core::ffi::c_void);
            return SUCCESS;
        }
        if phar_globals.manifest_cached as ::core::ffi::c_int != 0
            && zend_hash_str_exists(&raw mut cached_phars, realpath, strlen(realpath))
                as ::core::ffi::c_int != 0
        {
            _efree(realpath as *mut ::core::ffi::c_void);
            _efree(filename as *mut ::core::ffi::c_void);
            return SUCCESS;
        }
        _efree(realpath as *mut ::core::ffi::c_void);
    }
    if SUCCESS as ::core::ffi::c_int
        == _php_stream_stat_path(
            filename,
            0 as ::core::ffi::c_int,
            &raw mut ssb,
            ::core::ptr::null_mut::<php_stream_context>(),
        )
    {
        _efree(filename as *mut ::core::ffi::c_void);
        if php_zend_type_core::flags_any_set(ssb.sb.st_mode, S_IFDIR as __mode_t) {
            return FAILURE;
        }
        if for_create == 1 as ::core::ffi::c_int {
            return FAILURE;
        }
        return SUCCESS;
    } else {
        let mut slash: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        if php_zend_type_core::value_is_zero(for_create) {
            _efree(filename as *mut ::core::ffi::c_void);
            return FAILURE;
        }
        slash = strrchr(filename, '/' as i32);
        if php_zend_type_core::ptr_is_present(slash.is_null()) {
            *slash = '\0' as i32 as ::core::ffi::c_char;
        }
        if SUCCESS as ::core::ffi::c_int
            != _php_stream_stat_path(
                filename,
                0 as ::core::ffi::c_int,
                &raw mut ssb,
                ::core::ptr::null_mut::<php_stream_context>(),
            )
        {
            if php_zend_type_core::ptr_is_absent(slash.is_null()) {
                realpath = expand_filepath(
                    filename,
                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                );
                if php_zend_type_core::ptr_is_absent(realpath.is_null()) {
                    _efree(filename as *mut ::core::ffi::c_void);
                    return FAILURE;
                }
                slash = strstr(realpath, filename);
                if php_zend_type_core::ptr_is_present(slash.is_null()) {
                    slash = slash
                        .offset(
                            (ext.offset_from(fname) as ::core::ffi::c_long as size_t)
                                .wrapping_add(ext_len) as isize,
                        );
                    *slash = '\0' as i32 as ::core::ffi::c_char;
                }
                slash = strrchr(realpath, '/' as i32);
                if php_zend_type_core::ptr_is_present(slash.is_null()) {
                    *slash = '\0' as i32 as ::core::ffi::c_char;
                } else {
                    _efree(realpath as *mut ::core::ffi::c_void);
                    _efree(filename as *mut ::core::ffi::c_void);
                    return FAILURE;
                }
                if SUCCESS as ::core::ffi::c_int
                    != _php_stream_stat_path(
                        realpath,
                        0 as ::core::ffi::c_int,
                        &raw mut ssb,
                        ::core::ptr::null_mut::<php_stream_context>(),
                    )
                {
                    _efree(realpath as *mut ::core::ffi::c_void);
                    _efree(filename as *mut ::core::ffi::c_void);
                    return FAILURE;
                }
                _efree(realpath as *mut ::core::ffi::c_void);
                if php_zend_type_core::flags_any_set(ssb.sb.st_mode, S_IFDIR as __mode_t) {
                    _efree(filename as *mut ::core::ffi::c_void);
                    return SUCCESS;
                }
            }
            _efree(filename as *mut ::core::ffi::c_void);
            return FAILURE;
        }
        _efree(filename as *mut ::core::ffi::c_void);
        if php_zend_type_core::flags_any_set(ssb.sb.st_mode, S_IFDIR as __mode_t) {
            return SUCCESS;
        }
        return FAILURE;
    };
}
unsafe extern "C" fn phar_check_str(
    mut fname: *const ::core::ffi::c_char,
    mut ext_str: *const ::core::ffi::c_char,
    mut ext_len: size_t,
    mut executable: ::core::ffi::c_int,
    mut for_create: ::core::ffi::c_int,
) -> zend_result {
    let mut pos: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if ext_len >= 50 as size_t {
        return FAILURE;
    }
    if executable == 1 as ::core::ffi::c_int {
        pos = strstr(ext_str, b".phar\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(pos.is_null())
            || pos != ext_str
                && *pos.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    == '/' as i32
            || ext_len
                .wrapping_sub(pos.offset_from(ext_str) as ::core::ffi::c_long as size_t)
                < 5 as size_t
            || {
                pos = pos.offset(5 as ::core::ffi::c_int as isize);
                php_zend_type_core::ptr_is_absent(pos.is_null())
            }
            || !(*pos as ::core::ffi::c_int == '\0' as i32
                || *pos as ::core::ffi::c_int == '/' as i32
                || *pos as ::core::ffi::c_int == '.' as i32)
        {
            return FAILURE;
        }
        return phar_analyze_path(fname, ext_str, ext_len, for_create);
    }
    if php_zend_type_core::value_is_zero(executable) {
        pos = strstr(ext_str, b".phar\0" as *const u8 as *const ::core::ffi::c_char);
        if !(php_zend_type_core::ptr_is_present(pos.is_null())
            && *pos.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                != '/' as i32
            && {
                pos = pos.offset(5 as ::core::ffi::c_int as isize);
                php_zend_type_core::ptr_is_present(pos.is_null())
            }
            && (*pos as ::core::ffi::c_int == '\0' as i32
                || *pos as ::core::ffi::c_int == '/' as i32
                || *pos as ::core::ffi::c_int == '.' as i32))
            && *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '.' as i32
            && *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '/' as i32
            && *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\0' as i32
        {
            return phar_analyze_path(fname, ext_str, ext_len, for_create);
        }
    } else if *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        != '.' as i32
        && *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '/' as i32
        && *ext_str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
    {
        return phar_analyze_path(fname, ext_str, ext_len, for_create)
    }
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn phar_detect_phar_fname_ext(
    mut filename: *const ::core::ffi::c_char,
    mut filename_len: size_t,
    mut ext_str: *mut *const ::core::ffi::c_char,
    mut ext_len: *mut size_t,
    mut executable: ::core::ffi::c_int,
    mut for_create: ::core::ffi::c_int,
    mut is_complete: ::core::ffi::c_int,
) -> zend_result {
    let mut current_block: u64;
    let mut pos: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut slash: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    *ext_str = ::core::ptr::null::<::core::ffi::c_char>();
    *ext_len = 0 as size_t;
    if filename_len <= 1 as size_t {
        return FAILURE;
    }
    phar_request_initialize();
    pos = memchr(filename as *const ::core::ffi::c_void, '/' as i32, filename_len)
        as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(pos.is_null()) && pos != filename {
        if *pos.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
            == ':' as i32
            && (pos.offset_from(filename) as ::core::ffi::c_long as size_t)
                < filename_len.wrapping_sub(1 as size_t)
            && *pos.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
        {
            *ext_len = -(2 as ::core::ffi::c_int) as size_t;
            *ext_str = ::core::ptr::null::<::core::ffi::c_char>();
            return FAILURE;
        }
        if zend_hash_str_exists(
            &raw mut phar_globals.phar_alias_map,
            filename as *mut ::core::ffi::c_char,
            pos.offset_from(filename) as ::core::ffi::c_long as size_t,
        ) {
            *ext_str = pos;
            *ext_len = -(1 as ::core::ffi::c_int) as size_t;
            return FAILURE;
        }
        if phar_globals.manifest_cached as ::core::ffi::c_int != 0
            && zend_hash_str_exists(
                &raw mut cached_alias,
                filename as *mut ::core::ffi::c_char,
                pos.offset_from(filename) as ::core::ffi::c_long as size_t,
            ) as ::core::ffi::c_int != 0
        {
            *ext_str = pos;
            *ext_len = -(1 as ::core::ffi::c_int) as size_t;
            return FAILURE;
        }
    }
    if zend_hash_num_elements(&raw mut phar_globals.phar_fname_map) != 0
        || phar_globals.manifest_cached as ::core::ffi::c_int != 0
    {
        let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<
            phar_archive_data,
        >();
        if php_zend_type_core::value_is_nonzero(is_complete) {
            pphar = zend_hash_str_find_ptr(
                &raw mut phar_globals.phar_fname_map,
                filename as *mut ::core::ffi::c_char,
                filename_len,
            ) as *mut phar_archive_data;
            if php_zend_type_core::ptr_is_present(pphar.is_null()) {
                *ext_str = filename
                    .offset(
                        filename_len.wrapping_sub((*pphar).ext_len as size_t) as isize,
                    );
                current_block = 17415735570104966931;
            } else if phar_globals.manifest_cached as ::core::ffi::c_int != 0
                && {
                    pphar = zend_hash_str_find_ptr(
                        &raw mut cached_phars,
                        filename as *mut ::core::ffi::c_char,
                        filename_len,
                    ) as *mut phar_archive_data;
                    php_zend_type_core::ptr_is_present(pphar.is_null())
                }
            {
                *ext_str = filename
                    .offset(
                        filename_len.wrapping_sub((*pphar).ext_len as size_t) as isize,
                    );
                current_block = 17415735570104966931;
            } else {
                current_block = 15594603006322722090;
            }
        } else {
            let mut str_key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut __ht: *const HashTable = &raw mut phar_globals.phar_fname_map;
            let mut _p: *mut Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end: *const Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset((*__ht).nNumUsed as isize);
            loop {
                if !(_p != _end as *mut Bucket) {
                    current_block = 9441801433784995173;
                    break;
                }
                let mut _z: *mut zval = &raw mut (*_p).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
                if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    str_key = (*_p).key as *mut zend_string;
                    pphar = (*_z).value.ptr as *mut phar_archive_data;
                    if !((*str_key).len > filename_len) {
                        if memcmp(
                            filename as *const ::core::ffi::c_void,
                            &raw mut (*str_key).val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*str_key).len,
                        ) == 0
                            && (filename_len == (*str_key).len
                                || *filename.offset((*str_key).len as isize)
                                    as ::core::ffi::c_int == '/' as i32
                                || *filename.offset((*str_key).len as isize)
                                    as ::core::ffi::c_int == '\0' as i32)
                        {
                            *ext_str = filename
                                .offset(
                                    (*str_key).len.wrapping_sub((*pphar).ext_len as size_t)
                                        as isize,
                                );
                            current_block = 17415735570104966931;
                            break;
                        }
                    }
                }
                _p = _p.offset(1);
            }
            match current_block {
                17415735570104966931 => {}
                _ => {
                    if phar_globals.manifest_cached {
                        let mut __ht_0: *const HashTable = &raw mut cached_phars;
                        let mut _p_0: *mut Bucket = (*__ht_0)
                            .c2rust_unnamed
                            .arData
                            .offset(0 as ::core::ffi::c_int as isize);
                        let mut _end_0: *const Bucket = (*__ht_0)
                            .c2rust_unnamed
                            .arData
                            .offset((*__ht_0).nNumUsed as isize);
                        loop {
                            if !(_p_0 != _end_0 as *mut Bucket) {
                                current_block = 15594603006322722090;
                                break;
                            }
                            let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                            if 0 as ::core::ffi::c_int != 0
                                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                            {
                                _z_0 = (*_z_0).value.zv as *mut zval;
                            }
                            if !((zval_get_type(_z_0) as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                as ::core::ffi::c_long != 0)
                            {
                                str_key = (*_p_0).key as *mut zend_string;
                                pphar = (*_z_0).value.ptr as *mut phar_archive_data;
                                if !((*str_key).len > filename_len) {
                                    if memcmp(
                                        filename as *const ::core::ffi::c_void,
                                        &raw mut (*str_key).val as *mut ::core::ffi::c_char
                                            as *const ::core::ffi::c_void,
                                        (*str_key).len,
                                    ) == 0
                                        && (filename_len == (*str_key).len
                                            || *filename.offset((*str_key).len as isize)
                                                as ::core::ffi::c_int == '/' as i32
                                            || *filename.offset((*str_key).len as isize)
                                                as ::core::ffi::c_int == '\0' as i32)
                                    {
                                        *ext_str = filename
                                            .offset(
                                                (*str_key).len.wrapping_sub((*pphar).ext_len as size_t)
                                                    as isize,
                                            );
                                        current_block = 17415735570104966931;
                                        break;
                                    }
                                }
                            }
                            _p_0 = _p_0.offset(1);
                        }
                    } else {
                        current_block = 15594603006322722090;
                    }
                }
            }
        }
        match current_block {
            15594603006322722090 => {}
            _ => {
                *ext_len = (*pphar).ext_len as size_t;
                if executable == 2 as ::core::ffi::c_int {
                    return SUCCESS;
                }
                if executable == 1 as ::core::ffi::c_int && (*pphar).is_data() == 0 {
                    return SUCCESS;
                }
                if php_zend_type_core::value_is_zero(executable) && (*pphar).is_data() as ::core::ffi::c_int != 0 {
                    return SUCCESS;
                }
                return FAILURE;
            }
        }
    }
    pos = memchr(
        filename.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        '.' as i32,
        filename_len,
    ) as *const ::core::ffi::c_char;
    loop {
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            return FAILURE;
        }
        while pos != filename
            && (*pos.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '/' as i32
                || *pos.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    == '\0' as i32)
        {
            pos = memchr(
                pos.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                '.' as i32,
                filename_len
                    .wrapping_sub(
                        pos.offset_from(filename) as ::core::ffi::c_long as size_t,
                    )
                    .wrapping_sub(1 as size_t),
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(pos.is_null()) {
                return FAILURE;
            }
        }
        slash = memchr(
            pos as *const ::core::ffi::c_void,
            '/' as i32,
            filename_len
                .wrapping_sub(pos.offset_from(filename) as ::core::ffi::c_long as size_t),
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(slash.is_null()) {
            *ext_str = pos;
            *ext_len = strlen(pos);
            return phar_check_str(filename, *ext_str, *ext_len, executable, for_create);
        }
        *ext_str = pos;
        *ext_len = slash.offset_from(pos) as ::core::ffi::c_long as size_t;
        if phar_check_str(filename, *ext_str, *ext_len, executable, for_create)
            as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
        {
            return SUCCESS;
        }
        pos = strchr(pos.offset(1 as ::core::ffi::c_int as isize), '.' as i32);
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            break;
        }
        *ext_str = ::core::ptr::null::<::core::ffi::c_char>();
        *ext_len = 0 as size_t;
    }
    return FAILURE;
}
unsafe extern "C" fn php_check_dots(
    mut element: *const ::core::ffi::c_char,
    mut n: size_t,
) -> bool {
    n = n.wrapping_sub(1);
    while n != SIZE_MAX as size_t {
        if *element.offset(n as isize) as ::core::ffi::c_int != '.' as i32 {
            return 1 as ::core::ffi::c_int != 0;
        }
        n = n.wrapping_sub(1);
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phar_fix_filepath(
    mut path: *mut ::core::ffi::c_char,
    mut new_len: *mut size_t,
    mut use_cwd: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut newpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut newpath_len: size_t = 0;
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tok: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptr_length: size_t = 0;
    let mut path_length: size_t = *new_len;
    if php_zend_type_core::value_is_nonzero(phar_globals.cwd_len) && php_zend_type_core::value_is_nonzero(use_cwd) && path_length > 2 as size_t
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '.' as i32
        && *path.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        newpath_len = phar_globals.cwd_len as size_t;
        newpath = (if 0 != 0 {
            if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 8 as size_t
            {
                _emalloc_8()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 16 as size_t
            {
                _emalloc_16()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 24 as size_t
            {
                _emalloc_24()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 32 as size_t
            {
                _emalloc_32()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 40 as size_t
            {
                _emalloc_40()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 48 as size_t
            {
                _emalloc_48()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 56 as size_t
            {
                _emalloc_56()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 64 as size_t
            {
                _emalloc_64()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 80 as size_t
            {
                _emalloc_80()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 96 as size_t
            {
                _emalloc_96()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 112 as size_t
            {
                _emalloc_112()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 128 as size_t
            {
                _emalloc_128()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 160 as size_t
            {
                _emalloc_160()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 192 as size_t
            {
                _emalloc_192()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 224 as size_t
            {
                _emalloc_224()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 256 as size_t
            {
                _emalloc_256()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 320 as size_t
            {
                _emalloc_320()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 384 as size_t
            {
                _emalloc_384()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 448 as size_t
            {
                _emalloc_448()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 512 as size_t
            {
                _emalloc_512()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 640 as size_t
            {
                _emalloc_640()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 768 as size_t
            {
                _emalloc_768()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 896 as size_t
            {
                _emalloc_896()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 1024 as size_t
            {
                _emalloc_1024()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 1280 as size_t
            {
                _emalloc_1280()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 1536 as size_t
            {
                _emalloc_1536()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 1792 as size_t
            {
                _emalloc_1792()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 2048 as size_t
            {
                _emalloc_2048()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 2560 as size_t
            {
                _emalloc_2560()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= 3072 as size_t
            {
                _emalloc_3072()
            } else if strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t),
                )
            } else {
                _emalloc_huge(
                    strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t),
                )
            }
        } else {
            _emalloc(strlen(path).wrapping_add(newpath_len).wrapping_add(1 as size_t))
        }) as *mut ::core::ffi::c_char;
        memcpy(
            newpath as *mut ::core::ffi::c_void,
            phar_globals.cwd as *const ::core::ffi::c_void,
            newpath_len,
        );
    } else {
        newpath = (if 0 != 0 {
            if strlen(path).wrapping_add(2 as size_t) <= 8 as size_t {
                _emalloc_8()
            } else if strlen(path).wrapping_add(2 as size_t) <= 16 as size_t {
                _emalloc_16()
            } else if strlen(path).wrapping_add(2 as size_t) <= 24 as size_t {
                _emalloc_24()
            } else if strlen(path).wrapping_add(2 as size_t) <= 32 as size_t {
                _emalloc_32()
            } else if strlen(path).wrapping_add(2 as size_t) <= 40 as size_t {
                _emalloc_40()
            } else if strlen(path).wrapping_add(2 as size_t) <= 48 as size_t {
                _emalloc_48()
            } else if strlen(path).wrapping_add(2 as size_t) <= 56 as size_t {
                _emalloc_56()
            } else if strlen(path).wrapping_add(2 as size_t) <= 64 as size_t {
                _emalloc_64()
            } else if strlen(path).wrapping_add(2 as size_t) <= 80 as size_t {
                _emalloc_80()
            } else if strlen(path).wrapping_add(2 as size_t) <= 96 as size_t {
                _emalloc_96()
            } else if strlen(path).wrapping_add(2 as size_t) <= 112 as size_t {
                _emalloc_112()
            } else if strlen(path).wrapping_add(2 as size_t) <= 128 as size_t {
                _emalloc_128()
            } else if strlen(path).wrapping_add(2 as size_t) <= 160 as size_t {
                _emalloc_160()
            } else if strlen(path).wrapping_add(2 as size_t) <= 192 as size_t {
                _emalloc_192()
            } else if strlen(path).wrapping_add(2 as size_t) <= 224 as size_t {
                _emalloc_224()
            } else if strlen(path).wrapping_add(2 as size_t) <= 256 as size_t {
                _emalloc_256()
            } else if strlen(path).wrapping_add(2 as size_t) <= 320 as size_t {
                _emalloc_320()
            } else if strlen(path).wrapping_add(2 as size_t) <= 384 as size_t {
                _emalloc_384()
            } else if strlen(path).wrapping_add(2 as size_t) <= 448 as size_t {
                _emalloc_448()
            } else if strlen(path).wrapping_add(2 as size_t) <= 512 as size_t {
                _emalloc_512()
            } else if strlen(path).wrapping_add(2 as size_t) <= 640 as size_t {
                _emalloc_640()
            } else if strlen(path).wrapping_add(2 as size_t) <= 768 as size_t {
                _emalloc_768()
            } else if strlen(path).wrapping_add(2 as size_t) <= 896 as size_t {
                _emalloc_896()
            } else if strlen(path).wrapping_add(2 as size_t) <= 1024 as size_t {
                _emalloc_1024()
            } else if strlen(path).wrapping_add(2 as size_t) <= 1280 as size_t {
                _emalloc_1280()
            } else if strlen(path).wrapping_add(2 as size_t) <= 1536 as size_t {
                _emalloc_1536()
            } else if strlen(path).wrapping_add(2 as size_t) <= 1792 as size_t {
                _emalloc_1792()
            } else if strlen(path).wrapping_add(2 as size_t) <= 2048 as size_t {
                _emalloc_2048()
            } else if strlen(path).wrapping_add(2 as size_t) <= 2560 as size_t {
                _emalloc_2560()
            } else if strlen(path).wrapping_add(2 as size_t) <= 3072 as size_t {
                _emalloc_3072()
            } else if strlen(path).wrapping_add(2 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(strlen(path).wrapping_add(2 as size_t))
            } else {
                _emalloc_huge(strlen(path).wrapping_add(2 as size_t))
            }
        } else {
            _emalloc(strlen(path).wrapping_add(2 as size_t))
        }) as *mut ::core::ffi::c_char;
        *newpath.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
            as ::core::ffi::c_char;
        newpath_len = 1 as size_t;
    }
    ptr = path;
    if *ptr as ::core::ffi::c_int == '/' as i32 {
        ptr = ptr.offset(1);
    }
    tok = ptr;
    loop {
        ptr = memchr(
            ptr as *const ::core::ffi::c_void,
            '/' as i32,
            path_length
                .wrapping_sub(ptr.offset_from(path) as ::core::ffi::c_long as size_t),
        ) as *mut ::core::ffi::c_char;
        if !(php_zend_type_core::ptr_is_present(ptr.is_null())
            && ptr.offset_from(tok) as ::core::ffi::c_long == 0 as ::core::ffi::c_long
            && *ptr as ::core::ffi::c_int == '/' as i32
            && {
                ptr = ptr.offset(1);
                php_zend_type_core::ptr_is_present(ptr.is_null())
            }
            && {
                tok = tok.offset(1);
                php_zend_type_core::ptr_is_present(tok.is_null())
            })
        {
            break;
        }
    }
    if php_zend_type_core::ptr_is_absent(ptr.is_null())
        && path_length
            .wrapping_sub(tok.offset_from(path) as ::core::ffi::c_long as size_t) != 0
    {
        match path_length
            .wrapping_sub(tok.offset_from(path) as ::core::ffi::c_long as size_t)
        {
            1 => {
                if *tok as ::core::ffi::c_int == '.' as i32 {
                    _efree(path as *mut ::core::ffi::c_void);
                    *new_len = 1 as size_t;
                    _efree(newpath as *mut ::core::ffi::c_void);
                    return _estrndup(
                        b"/\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                    );
                }
            }
            2 => {
                if *tok.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '.' as i32
                    && *tok.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '.' as i32
                {
                    _efree(path as *mut ::core::ffi::c_void);
                    *new_len = 1 as size_t;
                    _efree(newpath as *mut ::core::ffi::c_void);
                    return _estrndup(
                        b"/\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as size_t,
                    );
                }
            }
            _ => {}
        }
        _efree(newpath as *mut ::core::ffi::c_void);
        return path;
    }
    's_139: while php_zend_type_core::ptr_is_present(ptr.is_null()) {
        ptr_length = ptr.offset_from(tok) as ::core::ffi::c_long as size_t;
        loop {
            if ptr_length >= 2 as size_t && !php_check_dots(tok, ptr_length) {
                while newpath_len > 1 as size_t
                    && !(*newpath.offset(newpath_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int == '/' as i32)
                {
                    newpath_len = newpath_len.wrapping_sub(1);
                }
                if *newpath.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int != '/' as i32
                {
                    *newpath.offset(newpath_len as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                } else if newpath_len > 1 as size_t {
                    newpath_len = newpath_len.wrapping_sub(1);
                }
            } else if !(php_zend_type_core::value_is_one(ptr_length)
                && *tok.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '.' as i32)
            {
                if newpath_len > 1 as size_t {
                    let fresh3 = newpath_len;
                    newpath_len = newpath_len.wrapping_add(1);
                    *newpath.offset(fresh3 as isize) = '/' as i32 as ::core::ffi::c_char;
                    memcpy(
                        newpath.offset(newpath_len as isize) as *mut ::core::ffi::c_void,
                        tok as *const ::core::ffi::c_void,
                        ptr_length.wrapping_add(1 as size_t),
                    );
                } else {
                    memcpy(
                        newpath.offset(newpath_len as isize) as *mut ::core::ffi::c_void,
                        tok as *const ::core::ffi::c_void,
                        ptr_length.wrapping_add(1 as size_t),
                    );
                }
                newpath_len = newpath_len.wrapping_add(ptr_length);
            }
            if ptr == path.offset(path_length as isize) {
                break 's_139;
            }
            ptr = ptr.offset(1);
            tok = ptr;
            loop {
                ptr = memchr(
                    ptr as *const ::core::ffi::c_void,
                    '/' as i32,
                    path_length
                        .wrapping_sub(
                            ptr.offset_from(path) as ::core::ffi::c_long as size_t,
                        ),
                ) as *mut ::core::ffi::c_char;
                if !(php_zend_type_core::ptr_is_present(ptr.is_null())
                    && ptr.offset_from(tok) as ::core::ffi::c_long
                        == 0 as ::core::ffi::c_long
                    && *ptr as ::core::ffi::c_int == '/' as i32
                    && {
                        ptr = ptr.offset(1);
                        php_zend_type_core::ptr_is_present(ptr.is_null())
                    }
                    && {
                        tok = tok.offset(1);
                        php_zend_type_core::ptr_is_present(tok.is_null())
                    })
                {
                    break;
                }
            }
            if !(php_zend_type_core::ptr_is_absent(ptr.is_null())
                && path_length
                    .wrapping_sub(tok.offset_from(path) as ::core::ffi::c_long as size_t)
                    != 0)
            {
                break;
            }
            ptr_length = path_length
                .wrapping_sub(tok.offset_from(path) as ::core::ffi::c_long as size_t);
            ptr = path.offset(path_length as isize);
        }
    }
    _efree(path as *mut ::core::ffi::c_void);
    *new_len = newpath_len;
    *newpath.offset(newpath_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    return _erealloc(
        newpath as *mut ::core::ffi::c_void,
        newpath_len.wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn phar_split_fname(
    mut filename: *const ::core::ffi::c_char,
    mut filename_len: size_t,
    mut arch: *mut *mut ::core::ffi::c_char,
    mut arch_len: *mut size_t,
    mut entry: *mut *mut ::core::ffi::c_char,
    mut entry_len: *mut size_t,
    mut executable: ::core::ffi::c_int,
    mut for_create: ::core::ffi::c_int,
) -> zend_result {
    let mut ext_str: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ext_len: size_t = 0;
    if zend_char_has_nul_byte(filename, filename_len) {
        return FAILURE;
    }
    if strncasecmp(
        filename,
        b"phar://\0" as *const u8 as *const ::core::ffi::c_char,
        7 as size_t,
    ) == 0
    {
        filename = filename.offset(7 as ::core::ffi::c_int as isize);
        filename_len = filename_len.wrapping_sub(7 as size_t);
    }
    ext_len = 0 as size_t;
    if phar_detect_phar_fname_ext(
        filename,
        filename_len,
        &raw mut ext_str,
        &raw mut ext_len,
        executable,
        for_create,
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        if ext_len != -(1 as ::core::ffi::c_int) as size_t {
            if php_zend_type_core::ptr_is_absent(ext_str.is_null()) {
                *arch = filename as *mut ::core::ffi::c_char;
            }
            return FAILURE;
        }
        ext_len = 0 as size_t;
    }
    *arch_len = (ext_str.offset_from(filename) as ::core::ffi::c_long as size_t)
        .wrapping_add(ext_len);
    *arch = _estrndup(filename, *arch_len);
    if *ext_str.offset(ext_len as isize) != 0 {
        *entry_len = filename_len.wrapping_sub(*arch_len);
        *entry = _estrndup(ext_str.offset(ext_len as isize), *entry_len);
        *entry = phar_fix_filepath(*entry, entry_len, 0 as ::core::ffi::c_int);
    } else {
        *entry_len = 1 as size_t;
        *entry = _estrndup(
            b"/\0" as *const u8 as *const ::core::ffi::c_char,
            1 as size_t,
        );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_open_executed_filename(
    mut alias: *mut ::core::ffi::c_char,
    mut alias_len: size_t,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut fname: *mut zend_string = zend_get_executed_filename_ex();
    if php_zend_type_core::ptr_is_absent(fname.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"cannot initialize a phar outside of PHP execution\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    if phar_open_parsed_phar(
        &raw mut (*fname).val as *mut ::core::ffi::c_char,
        (*fname).len,
        alias,
        alias_len,
        0 as ::core::ffi::c_int != 0,
        REPORT_ERRORS as uint32_t,
        ::core::ptr::null_mut::<*mut phar_archive_data>(),
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        return SUCCESS;
    }
    if zend_get_constant_str(
            b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        .is_null()
    {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"__HALT_COMPILER(); must be declared in a phar\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return FAILURE;
    }
    if php_check_open_basedir(&raw mut (*fname).val as *mut ::core::ffi::c_char) != 0 {
        return FAILURE;
    }
    let mut actual: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    fp = _php_stream_open_wrapper_ex(
        &raw mut (*fname).val as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int
            | 0x8 as ::core::ffi::c_int,
        &raw mut actual,
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(fp.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"unable to open phar for reading \"%s\"\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*fname).val as *mut ::core::ffi::c_char,
            );
        }
        if php_zend_type_core::ptr_is_present(actual.is_null()) {
            zend_string_release_ex(
                actual as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        fname = actual;
    }
    let mut ret: zend_result = phar_open_from_fp(
        fp,
        &raw mut (*fname).val as *mut ::core::ffi::c_char,
        (*fname).len,
        alias,
        alias_len,
        REPORT_ERRORS as uint32_t,
        ::core::ptr::null_mut::<*mut phar_archive_data>(),
        error,
    );
    if php_zend_type_core::ptr_is_present(actual.is_null()) {
        zend_string_release_ex(actual as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn phar_postprocess_file(
    mut idata: *mut phar_entry_data,
    mut crc32: uint32_t,
    mut error: *mut *mut ::core::ffi::c_char,
    mut process_zip: ::core::ffi::c_int,
) -> zend_result {
    let mut fp: *mut php_stream = (*idata).fp;
    let mut entry: *mut phar_entry_info = (*idata).internal_file;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*entry).is_zip() as ::core::ffi::c_int != 0
        && process_zip > 0 as ::core::ffi::c_int
    {
        let mut local: phar_zip_file_header = _phar_zip_file_header {
            signature: [0; 4],
            zipversion: [0; 2],
            flags: [0; 2],
            compressed: [0; 2],
            timestamp: [0; 2],
            datestamp: [0; 2],
            crc32: [0; 4],
            compsize: [0; 4],
            uncompsize: [0; 4],
            filename_len: [0; 2],
            extra_len: [0; 2],
        };
        let mut desc: phar_zip_data_desc = _phar_zip_file_datadesc {
            signature: [0; 4],
            crc32: [0; 4],
            compsize: [0; 4],
            uncompsize: [0; 4],
        };
        if SUCCESS as ::core::ffi::c_int
            != phar_open_archive_fp((*idata).phar) as ::core::ffi::c_int
        {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: unable to open zip-based phar archive \"%s\" to verify local file header for file \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*idata).phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
            return FAILURE;
        }
        _php_stream_seek(
            phar_get_entrypfp((*idata).internal_file),
            (*entry).header_offset as zend_off_t,
            0 as ::core::ffi::c_int,
        );
        if ::core::mem::size_of::<phar_zip_file_header>() as usize
            != _php_stream_read(
                phar_get_entrypfp((*idata).internal_file),
                &raw mut local as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<phar_zip_file_header>() as size_t,
            ) as usize
        {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: internal corruption of zip-based phar \"%s\" (cannot read local file header for file \"%s\")\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*idata).phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
            return FAILURE;
        }
        if (local.flags[0 as ::core::ffi::c_int as usize] as uint16_t
            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
            | (local.flags[1 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int) as uint16_t as ::core::ffi::c_int
            & 0x8 as ::core::ffi::c_int == 0x8 as ::core::ffi::c_int
        {
            _php_stream_seek(
                phar_get_entrypfp((*idata).internal_file),
                ((*entry).header_offset as usize)
                    .wrapping_add(
                        ::core::mem::size_of::<phar_zip_file_header>() as usize,
                    )
                    .wrapping_add(
                        (local.filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                            | (local.filename_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as usize,
                    )
                    .wrapping_add(
                        (local.extra_len[0 as ::core::ffi::c_int as usize] as uint16_t
                            as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                            | (local.extra_len[1 as ::core::ffi::c_int as usize]
                                as uint16_t as ::core::ffi::c_int
                                & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                            as uint16_t as usize,
                    )
                    .wrapping_add((*entry).compressed_filesize as usize) as zend_off_t,
                0 as ::core::ffi::c_int,
            );
            if ::core::mem::size_of::<phar_zip_data_desc>() as usize
                != _php_stream_read(
                    phar_get_entrypfp((*idata).internal_file),
                    &raw mut desc as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<phar_zip_data_desc>() as size_t,
                ) as usize
            {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"phar error: internal corruption of zip-based phar \"%s\" (cannot read local data descriptor for file \"%s\")\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*(*idata).phar).fname,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                );
                return FAILURE;
            }
            if desc.signature[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == 'P' as i32
                && desc.signature[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == 'K' as i32
            {
                memcpy(
                    &raw mut local.crc32 as *mut ::core::ffi::c_void,
                    &raw mut desc.crc32 as *const ::core::ffi::c_void,
                    12 as size_t,
                );
            } else {
                memcpy(
                    &raw mut local.crc32 as *mut ::core::ffi::c_void,
                    &raw mut desc as *const ::core::ffi::c_void,
                    12 as size_t,
                );
            }
        }
        if (*(*entry).filename).len
            != (local.filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                | (local.filename_len[1 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                    << 8 as ::core::ffi::c_int) as uint16_t as size_t
            || (*entry).crc32
                != local.crc32[0 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t
                    | (local.crc32[1 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                    | (local.crc32[2 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                    | (local.crc32[3 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 24 as ::core::ffi::c_int
            || (*entry).uncompressed_filesize
                != local.uncompsize[0 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t
                    | (local.uncompsize[1 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                    | (local.uncompsize[2 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                    | (local.uncompsize[3 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 24 as ::core::ffi::c_int
            || (*entry).compressed_filesize
                != local.compsize[0 as ::core::ffi::c_int as usize] as uint32_t
                    & 0xff as uint32_t
                    | (local.compsize[1 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 8 as ::core::ffi::c_int
                    | (local.compsize[2 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 16 as ::core::ffi::c_int
                    | (local.compsize[3 as ::core::ffi::c_int as usize] as uint32_t
                        & 0xff as uint32_t) << 24 as ::core::ffi::c_int
        {
            zend_spprintf(
                error,
                0 as size_t,
                b"phar error: internal corruption of zip-based phar \"%s\" (local header of file \"%s\" does not match central directory)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*idata).phar).fname,
                &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
            );
            return FAILURE;
        }
        (*entry).offset_abs = (::core::mem::size_of::<phar_zip_file_header>() as usize)
            .wrapping_add((*entry).header_offset as usize)
            .wrapping_add(
                (local.filename_len[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (local.filename_len[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t as usize,
            )
            .wrapping_add(
                (local.extra_len[0 as ::core::ffi::c_int as usize] as uint16_t
                    as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
                    | (local.extra_len[1 as ::core::ffi::c_int as usize] as uint16_t
                        as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as uint16_t as usize,
            ) as zend_long;
        (*entry).offset = (*entry).offset_abs;
        if php_zend_type_core::value_is_nonzero((*idata).zero) && (*idata).zero != (*entry).offset_abs {
            (*idata).zero = (*entry).offset_abs as zend_off_t;
        }
    }
    if process_zip == 1 as ::core::ffi::c_int {
        return SUCCESS;
    }
    _php_stream_seek(fp, (*idata).zero, 0 as ::core::ffi::c_int);
    let mut crc: uint32_t = 0 as uint32_t ^ 0xffffffff as uint32_t;
    let mut ret: zend_result = php_crc32_stream_bulk_update(
        &raw mut crc,
        fp,
        (*(*idata).internal_file).uncompressed_filesize as size_t,
    );
    _php_stream_seek(fp, (*idata).zero, 0 as ::core::ffi::c_int);
    if SUCCESS as ::core::ffi::c_int == ret as ::core::ffi::c_int
        && crc ^ 0xffffffff as uint32_t == crc32
    {
        (*entry).set_is_crc_checked(1 as uint32_t as uint32_t);
        return SUCCESS;
    } else {
        zend_spprintf(
            error,
            0 as size_t,
            b"phar error: internal corruption of phar \"%s\" (crc32 mismatch on file \"%s\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*idata).phar).fname,
            &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
        );
        return FAILURE;
    };
}
#[inline]
unsafe extern "C" fn phar_set_32(
    mut buffer: *mut ::core::ffi::c_char,
    mut var: uint32_t,
) {
    memcpy(
        buffer as *mut ::core::ffi::c_void,
        &raw mut var as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>() as size_t,
    );
}
unsafe extern "C" fn phar_flush_clean_deleted_apply(
    mut zv: *mut zval,
) -> ::core::ffi::c_int {
    let mut entry: *mut phar_entry_info = (*zv).value.ptr as *mut phar_entry_info;
    if (*entry).is_deleted() as ::core::ffi::c_int != 0
        && phar_entry_can_remove(entry) as ::core::ffi::c_int != 0
    {
        return ZEND_HASH_APPLY_REMOVE
    } else {
        return ZEND_HASH_APPLY_KEEP
    };
}
#[no_mangle]
pub unsafe extern "C" fn phar_create_default_stub(
    mut index_php: *const ::core::ffi::c_char,
    mut web_index: *const ::core::ffi::c_char,
    mut error: *mut *mut ::core::ffi::c_char,
) -> *mut zend_string {
    let mut index_len: size_t = 0;
    let mut web_len: size_t = 0;
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_absent(index_php.is_null()) {
        index_php = b"index.php\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if php_zend_type_core::ptr_is_absent(web_index.is_null()) {
        web_index = b"index.php\0" as *const u8 as *const ::core::ffi::c_char;
    }
    index_len = strlen(index_php);
    web_len = strlen(web_index);
    if index_len > 400 as size_t {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"Illegal filename passed in for stub creation, was %zd characters long, and only 400 or less is allowed\0"
                    as *const u8 as *const ::core::ffi::c_char,
                index_len,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    if web_len > 400 as size_t {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"Illegal web filename passed in for stub creation, was %zd characters long, and only 400 or less is allowed\0"
                    as *const u8 as *const ::core::ffi::c_char,
                web_len,
            );
            return ::core::ptr::null_mut::<zend_string>();
        }
    }
    return phar_get_stub(
        index_php,
        web_index,
        index_len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
        web_len.wrapping_add(1 as size_t) as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phar_flush(
    mut phar: *mut phar_archive_data,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return phar_flush_ex(
        phar,
        ::core::ptr::null_mut::<zend_string>(),
        false_0 != 0,
        error,
    );
}
#[no_mangle]
pub unsafe extern "C" fn phar_flush_ex(
    mut phar: *mut phar_archive_data,
    mut user_stub: *mut zend_string,
    mut is_default_stub: bool,
    mut error: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    static mut halt_stub: [::core::ffi::c_char; 19] = unsafe {
        ::core::mem::transmute::<
            [u8; 19],
            [::core::ffi::c_char; 19],
        >(*b"__HALT_COMPILER();\0")
    };
    let mut entry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut newentry: *mut phar_entry_info = ::core::ptr::null_mut::<phar_entry_info>();
    let mut halt_offset: size_t = 0;
    let mut restore_alias_len: ::core::ffi::c_int = 0;
    let mut global_flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut must_close_old_file: bool = false_0 != 0;
    let mut has_dirs: bool = false_0 != 0;
    let mut manifest: [::core::ffi::c_char; 18] = [0; 18];
    let mut entry_buffer: [::core::ffi::c_char; 24] = [0; 24];
    let mut manifest_ftell: zend_off_t = 0;
    let mut offset: zend_long = 0;
    let mut wrote: size_t = 0;
    let mut manifest_len: uint32_t = 0;
    let mut mytime: uint32_t = 0;
    let mut new_manifest_count: uint32_t = 0;
    let mut newcrc32: uint32_t = 0;
    let mut file: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut oldfile: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut newfile: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut filter: *mut php_stream_filter = ::core::ptr::null_mut::<
        php_stream_filter,
    >();
    let mut metadata_hash: php_serialize_data_t = ::core::ptr::null_mut::<
        php_serialize_data,
    >();
    let mut main_metadata_str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut manifest_hack: bool = false_0 != 0;
    let mut shared_cfp: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if (*phar).is_persistent() != 0 {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"internal error: attempt to flush cached zip-based phar \"%s\"\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*phar).fname,
            );
        }
        return EOF;
    }
    if php_zend_type_core::ptr_is_present(error.is_null()) {
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if zend_hash_num_elements(&raw mut (*phar).manifest) == 0 && php_zend_type_core::ptr_is_absent(user_stub.is_null()) {
        return EOF;
    }
    zend_hash_clean(&raw mut (*phar).virtual_dirs);
    if (*phar).is_zip() != 0 {
        return phar_zip_flush(phar, user_stub, is_default_stub, error);
    }
    if (*phar).is_tar() != 0 {
        return phar_tar_flush(phar, user_stub, is_default_stub, error);
    }
    if phar_globals.readonly {
        return EOF;
    }
    if php_zend_type_core::ptr_is_present((*phar).fp.is_null()) && (*phar).is_brandnew() == 0 {
        oldfile = (*phar).fp;
        must_close_old_file = false_0 != 0;
        _php_stream_seek(oldfile, 0 as zend_off_t, SEEK_SET);
    } else {
        oldfile = _php_stream_open_wrapper_ex(
            (*phar).fname,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<php_stream_context>(),
        );
        must_close_old_file = php_zend_type_core::ptr_is_present(oldfile.is_null());
    }
    newfile = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(newfile.is_null()) {
        if php_zend_type_core::ptr_is_present(error.is_null()) {
            zend_spprintf(
                error,
                0 as size_t,
                b"unable to create temporary file\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        if must_close_old_file {
            _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
        }
        return EOF;
    }
    if php_zend_type_core::ptr_is_present(user_stub.is_null()) {
        let mut pos: *mut ::core::ffi::c_char = php_stristr(
            &raw mut (*user_stub).val as *mut ::core::ffi::c_char,
            &raw const halt_stub as *const ::core::ffi::c_char,
            (*user_stub).len,
            strlen(&raw const halt_stub as *const ::core::ffi::c_char),
        );
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            if must_close_old_file {
                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
            }
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"illegal stub for phar \"%s\" (__HALT_COMPILER(); is missing)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*phar).fname,
                );
            }
            return EOF;
        }
        let mut len: size_t = (pos
            .offset_from(&raw mut (*user_stub).val as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as size_t)
            .wrapping_add(strlen(&raw const halt_stub as *const ::core::ffi::c_char));
        let end_sequence: [::core::ffi::c_char; 6] = ::core::mem::transmute::<
            [u8; 6],
            [::core::ffi::c_char; 6],
        >(*b" ?>\r\n\0");
        let mut end_sequence_len: size_t = strlen(
            &raw const end_sequence as *const ::core::ffi::c_char,
        );
        if len
            != _php_stream_write(
                newfile,
                &raw mut (*user_stub).val as *mut ::core::ffi::c_char,
                len,
            ) as size_t
            || end_sequence_len
                != _php_stream_write(
                    newfile,
                    &raw const end_sequence as *const ::core::ffi::c_char,
                    end_sequence_len,
                ) as size_t
        {
            if must_close_old_file {
                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
            }
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                zend_spprintf(
                    error,
                    0 as size_t,
                    b"unable to create stub from string in new phar \"%s\"\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*phar).fname,
                );
            }
            return EOF;
        }
        (*phar).halt_offset = len.wrapping_add(end_sequence_len);
    } else {
        let mut written: size_t = 0;
        let mut new_stub: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if php_zend_type_core::ptr_is_absent(user_stub.is_null()) && php_zend_type_core::value_is_nonzero((*phar).halt_offset) && php_zend_type_core::ptr_is_present(oldfile.is_null())
            && (*phar).is_brandnew() == 0
        {
            _php_stream_copy_to_stream_ex(
                oldfile,
                newfile,
                (*phar).halt_offset,
                &raw mut written,
            );
        } else {
            new_stub = phar_create_default_stub(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            );
            (*phar).halt_offset = (*new_stub).len;
            written = _php_stream_write(
                newfile,
                &raw mut (*new_stub).val as *mut ::core::ffi::c_char,
                (*phar).halt_offset,
            ) as size_t;
        }
        if (*phar).halt_offset != written {
            if must_close_old_file {
                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
            }
            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
            if php_zend_type_core::ptr_is_present(error.is_null()) {
                if php_zend_type_core::ptr_is_present(new_stub.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to create stub in new phar \"%s\"\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                } else {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to copy stub of old phar to new phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
            }
            if php_zend_type_core::ptr_is_present(new_stub.is_null()) {
                zend_string_free(new_stub as *mut zend_string);
            }
            return EOF;
        }
        if php_zend_type_core::ptr_is_present(new_stub.is_null()) {
            zend_string_free(new_stub as *mut zend_string);
        }
    }
    manifest_ftell = _php_stream_tell(newfile);
    halt_offset = manifest_ftell as size_t;
    zend_hash_apply(
        &raw mut (*phar).manifest,
        Some(
            phar_flush_clean_deleted_apply
                as unsafe extern "C" fn(*mut zval) -> ::core::ffi::c_int,
        ),
    );
    main_metadata_str.s = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present((*phar).metadata_tracker.str_0.is_null()) {
        smart_str_appendl(
            &raw mut main_metadata_str,
            &raw mut (*(*phar).metadata_tracker.str_0).val as *mut ::core::ffi::c_char,
            (*(*phar).metadata_tracker.str_0).len,
        );
    } else if !(zval_get_type(&raw mut (*phar).metadata_tracker.val)
        as ::core::ffi::c_int == IS_UNDEF)
    {
        metadata_hash = php_var_serialize_init();
        php_var_serialize(
            &raw mut main_metadata_str,
            &raw mut (*phar).metadata_tracker.val,
            &raw mut metadata_hash,
        );
        php_var_serialize_destroy(metadata_hash);
    }
    new_manifest_count = 0 as uint32_t;
    offset = 0 as zend_long;
    let mut __ht: *const HashTable = &raw mut (*phar).manifest;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    loop {
        if !(_p != _end as *mut Bucket) {
            current_block = 2925215368761540503;
            break;
        }
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            entry = (*_z).value.ptr as *mut phar_entry_info;
            if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
                _php_stream_free((*entry).cfp, PHP_STREAM_FREE_CLOSE);
                (*entry).cfp = ::core::ptr::null_mut::<php_stream>();
            }
            if !((*entry).is_deleted() as ::core::ffi::c_int != 0
                || (*entry).is_mounted() as ::core::ffi::c_int != 0)
            {
                new_manifest_count = new_manifest_count.wrapping_add(1);
                phar_add_virtual_dirs(
                    phar,
                    &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char,
                    (*(*entry).filename).len,
                );
                if (*entry).is_dir() != 0 {
                    has_dirs = true_0 != 0;
                }
                if !(zval_get_type(&raw mut (*entry).metadata_tracker.val)
                    as ::core::ffi::c_int == IS_UNDEF)
                    && php_zend_type_core::ptr_is_absent((*entry).metadata_tracker.str_0.is_null())
                {
                    let mut buf: smart_str = smart_str {
                        s: ::core::ptr::null_mut::<zend_string>(),
                        a: 0,
                    };
                    metadata_hash = php_var_serialize_init();
                    php_var_serialize(
                        &raw mut buf,
                        &raw mut (*entry).metadata_tracker.val,
                        &raw mut metadata_hash,
                    );
                    php_var_serialize_destroy(metadata_hash);
                    (*entry).metadata_tracker.str_0 = buf.s;
                }
                offset = (offset as ::core::ffi::c_ulong)
                    .wrapping_add(
                        (4 as size_t)
                            .wrapping_add((*(*entry).filename).len)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                                    as size_t,
                            )
                            .wrapping_add(
                                (if php_zend_type_core::ptr_is_present((*entry).metadata_tracker.str_0.is_null()) {
                                    (*(*entry).metadata_tracker.str_0).len
                                } else {
                                    0 as size_t
                                }),
                            )
                            .wrapping_add(
                                (if (*entry).is_dir() as ::core::ffi::c_int != 0 {
                                    1 as ::core::ffi::c_int
                                } else {
                                    0 as ::core::ffi::c_int
                                }) as size_t,
                            ) as ::core::ffi::c_ulong,
                    ) as zend_long as zend_long;
                if php_zend_type_core::ptr_is_present(oldfile.is_null()) && (*entry).is_modified() == 0
                    || (*entry).is_dir() as ::core::ffi::c_int != 0
                {
                    if (*entry).fp_type as ::core::ffi::c_uint
                        == PHAR_UFP as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*entry).fp_type = PHAR_FP;
                    }
                } else {
                    if phar_get_efp(entry, 0 as ::core::ffi::c_int).is_null() {
                        newentry = phar_open_jit(phar, entry, error);
                        if php_zend_type_core::ptr_is_absent(newentry.is_null()) {
                            _efree(*error as *mut ::core::ffi::c_void);
                            *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            current_block = 9505035279996566320;
                        } else {
                            entry = newentry;
                            current_block = 13253659531982233645;
                        }
                    } else {
                        current_block = 13253659531982233645;
                    }
                    match current_block {
                        9505035279996566320 => {}
                        _ => {
                            file = phar_get_efp(entry, 0 as ::core::ffi::c_int);
                            if -(1 as ::core::ffi::c_int)
                                == phar_seek_efp(
                                    entry,
                                    0 as zend_off_t,
                                    SEEK_SET,
                                    0 as zend_off_t,
                                    1 as ::core::ffi::c_int,
                                )
                            {
                                if must_close_old_file {
                                    _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                }
                                _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                if php_zend_type_core::ptr_is_present(error.is_null()) {
                                    zend_spprintf(
                                        error,
                                        0 as size_t,
                                        b"unable to seek to start of file \"%s\" while creating new phar \"%s\"\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut (*(*entry).filename).val
                                            as *mut ::core::ffi::c_char,
                                        (*phar).fname,
                                    );
                                }
                                return EOF;
                            }
                            newcrc32 = (0 as ::core::ffi::c_uint
                                ^ 0xffffffff as ::core::ffi::c_uint) as uint32_t;
                            php_crc32_stream_bulk_update(
                                &raw mut newcrc32,
                                file,
                                (*entry).uncompressed_filesize as size_t,
                            );
                            (*entry).crc32 = newcrc32 ^ 0xffffffff as uint32_t;
                            (*entry).set_is_crc_checked(1 as uint32_t as uint32_t);
                            if php_zend_type_core::flags_are_clear((*entry).flags, PHAR_ENT_COMPRESSION_MASK as uint32_t)
                            {
                                (*entry).compressed_filesize = (*entry)
                                    .uncompressed_filesize;
                            } else {
                                filter = php_stream_filter_create(
                                    phar_compress_filter(entry, 0 as ::core::ffi::c_int),
                                    ::core::ptr::null_mut::<zval>(),
                                    0 as uint8_t,
                                );
                                if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                                    if must_close_old_file {
                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                    }
                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                    if php_zend_type_core::flags_any_set((*entry).flags, PHAR_ENT_COMPRESSED_GZ as uint32_t)
                                    {
                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                            zend_spprintf(
                                                error,
                                                0 as size_t,
                                                b"unable to gzip compress file \"%s\" to new phar \"%s\"\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut (*(*entry).filename).val
                                                    as *mut ::core::ffi::c_char,
                                                (*phar).fname,
                                            );
                                        }
                                    } else if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            0 as size_t,
                                            b"unable to bzip2 compress file \"%s\" to new phar \"%s\"\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut (*(*entry).filename).val
                                                as *mut ::core::ffi::c_char,
                                            (*phar).fname,
                                        );
                                    }
                                    return EOF;
                                }
                                if php_zend_type_core::ptr_is_absent(shared_cfp.is_null()) {
                                    shared_cfp = _php_stream_fopen_tmpfile(
                                        0 as ::core::ffi::c_int,
                                    );
                                }
                                (*entry).cfp = shared_cfp;
                                if php_zend_type_core::ptr_is_absent((*entry).cfp.is_null()) {
                                    php_stream_filter_free(filter);
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            0 as size_t,
                                            b"unable to create temporary file\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    if must_close_old_file {
                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                    }
                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                    current_block = 5980540285448236228;
                                    break;
                                } else {
                                    (*entry).header_offset = _php_stream_tell((*entry).cfp)
                                        as zend_long;
                                    _php_stream_flush(file, 0 as ::core::ffi::c_int);
                                    if -(1 as ::core::ffi::c_int)
                                        == phar_seek_efp(
                                            entry,
                                            0 as zend_off_t,
                                            SEEK_SET,
                                            0 as zend_off_t,
                                            0 as ::core::ffi::c_int,
                                        )
                                    {
                                        php_stream_filter_free(filter);
                                        if must_close_old_file {
                                            _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                        }
                                        _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                            zend_spprintf(
                                                error,
                                                0 as size_t,
                                                b"unable to seek to start of file \"%s\" while creating new phar \"%s\"\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut (*(*entry).filename).val
                                                    as *mut ::core::ffi::c_char,
                                                (*phar).fname,
                                            );
                                        }
                                        current_block = 5980540285448236228;
                                        break;
                                    } else {
                                        _php_stream_filter_append(
                                            &raw mut (*(*entry).cfp).writefilters,
                                            filter,
                                        );
                                        if SUCCESS as ::core::ffi::c_int
                                            != _php_stream_copy_to_stream_ex(
                                                file,
                                                (*entry).cfp,
                                                (*entry).uncompressed_filesize as size_t,
                                                ::core::ptr::null_mut::<size_t>(),
                                            ) as ::core::ffi::c_int
                                        {
                                            php_stream_filter_remove(
                                                filter,
                                                1 as ::core::ffi::c_int != 0,
                                            );
                                            if must_close_old_file {
                                                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                            }
                                            _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                            if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                zend_spprintf(
                                                    error,
                                                    0 as size_t,
                                                    b"unable to copy compressed file contents of file \"%s\" while creating new phar \"%s\"\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    &raw mut (*(*entry).filename).val
                                                        as *mut ::core::ffi::c_char,
                                                    (*phar).fname,
                                                );
                                            }
                                            current_block = 5980540285448236228;
                                            break;
                                        } else {
                                            _php_stream_filter_flush(
                                                filter,
                                                1 as ::core::ffi::c_int != 0,
                                            );
                                            _php_stream_flush((*entry).cfp, 0 as ::core::ffi::c_int);
                                            php_stream_filter_remove(
                                                filter,
                                                1 as ::core::ffi::c_int != 0,
                                            );
                                            _php_stream_seek(
                                                (*entry).cfp,
                                                0 as zend_off_t,
                                                2 as ::core::ffi::c_int,
                                            );
                                            (*entry).compressed_filesize = (_php_stream_tell(
                                                (*entry).cfp,
                                            ) as uint32_t as zend_long - (*entry).header_offset)
                                                as uint32_t;
                                            (*entry).old_flags = (*entry).flags;
                                            (*entry).set_is_modified(1 as uint32_t as uint32_t);
                                            global_flags = (global_flags as uint32_t
                                                | (*entry).flags & PHAR_ENT_COMPRESSION_MASK as uint32_t)
                                                as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _p = _p.offset(1);
    }
    match current_block {
        2925215368761540503 => {
            global_flags |= PHAR_HDR_SIGNATURE;
            restore_alias_len = (*phar).alias_len as ::core::ffi::c_int;
            if (*phar).is_temporary_alias() != 0 {
                (*phar).alias_len = 0 as uint32_t;
            }
            manifest_len = ((offset + (*phar).alias_len as zend_long) as usize)
                .wrapping_add(
                    ::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize,
                )
                .wrapping_add(
                    (if php_zend_type_core::ptr_is_present(main_metadata_str.s.is_null()) {
                        (*main_metadata_str.s).len as usize
                    } else {
                        0 as usize
                    }),
                ) as uint32_t;
            phar_set_32(&raw mut manifest as *mut ::core::ffi::c_char, manifest_len);
            if manifest[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == '\r' as i32
                || manifest[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\n' as i32
            {
                manifest_len = manifest_len.wrapping_add(1);
                phar_set_32(&raw mut manifest as *mut ::core::ffi::c_char, manifest_len);
                manifest_hack = true_0 != 0;
            }
            phar_set_32(
                (&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(4 as ::core::ffi::c_int as isize),
                new_manifest_count,
            );
            if has_dirs {
                *(&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(8 as ::core::ffi::c_int as isize) = (0x1110
                    as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar
                    as ::core::ffi::c_char;
                *(&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(9 as ::core::ffi::c_int as isize) = (0x1110
                    as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as ::core::ffi::c_char;
            } else {
                *(&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(8 as ::core::ffi::c_int as isize) = (0x1100
                    as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar
                    as ::core::ffi::c_char;
                *(&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(9 as ::core::ffi::c_int as isize) = (0x1100
                    as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar as ::core::ffi::c_char;
            }
            phar_set_32(
                (&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(10 as ::core::ffi::c_int as isize),
                global_flags as uint32_t,
            );
            phar_set_32(
                (&raw mut manifest as *mut ::core::ffi::c_char)
                    .offset(14 as ::core::ffi::c_int as isize),
                (*phar).alias_len,
            );
            if ::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize
                != _php_stream_write(
                    newfile,
                    &raw mut manifest as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t,
                ) as usize
                || (*phar).alias_len as size_t
                    != _php_stream_write(
                        newfile,
                        (*phar).alias,
                        (*phar).alias_len as size_t,
                    ) as size_t
            {
                if must_close_old_file {
                    _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                }
                _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                (*phar).alias_len = restore_alias_len as uint32_t;
                if php_zend_type_core::ptr_is_present(error.is_null()) {
                    zend_spprintf(
                        error,
                        0 as size_t,
                        b"unable to write manifest header of new phar \"%s\"\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*phar).fname,
                    );
                }
            } else {
                (*phar).alias_len = restore_alias_len as uint32_t;
                phar_set_32(
                    &raw mut manifest as *mut ::core::ffi::c_char,
                    (if php_zend_type_core::ptr_is_present(main_metadata_str.s.is_null()) {
                        (*main_metadata_str.s).len
                    } else {
                        0 as size_t
                    }) as uint32_t,
                );
                if 4 as ssize_t
                    != _php_stream_write(
                        newfile,
                        &raw mut manifest as *mut ::core::ffi::c_char,
                        4 as size_t,
                    )
                    || (if php_zend_type_core::ptr_is_present(main_metadata_str.s.is_null()) {
                        (*main_metadata_str.s).len
                    } else {
                        0 as size_t
                    }) != 0
                        && (*main_metadata_str.s).len
                            != _php_stream_write(
                                newfile,
                                &raw mut (*main_metadata_str.s).val
                                    as *mut ::core::ffi::c_char,
                                (*main_metadata_str.s).len,
                            ) as size_t
                {
                    smart_str_free(&raw mut main_metadata_str);
                    if must_close_old_file {
                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                    }
                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                    (*phar).alias_len = restore_alias_len as uint32_t;
                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                        zend_spprintf(
                            error,
                            0 as size_t,
                            b"unable to write manifest meta-data of new phar \"%s\"\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*phar).fname,
                        );
                    }
                } else {
                    smart_str_free(&raw mut main_metadata_str);
                    manifest_ftell = _php_stream_tell(newfile);
                    let mut __ht_0: *const HashTable = &raw mut (*phar).manifest;
                    let mut _p_0: *mut Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset(0 as ::core::ffi::c_int as isize);
                    let mut _end_0: *const Bucket = (*__ht_0)
                        .c2rust_unnamed
                        .arData
                        .offset((*__ht_0).nNumUsed as isize);
                    loop {
                        if !(_p_0 != _end_0 as *mut Bucket) {
                            current_block = 2606663910910355487;
                            break;
                        }
                        let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                        if 0 as ::core::ffi::c_int != 0
                            && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                        {
                            _z_0 = (*_z_0).value.zv as *mut zval;
                        }
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            entry = (*_z_0).value.ptr as *mut phar_entry_info;
                            let mut metadata_str: *const zend_string = ::core::ptr::null::<
                                zend_string,
                            >();
                            if !((*entry).is_deleted() as ::core::ffi::c_int != 0
                                || (*entry).is_mounted() as ::core::ffi::c_int != 0)
                            {
                                if (*entry).is_dir() != 0 {
                                    phar_set_32(
                                        &raw mut entry_buffer as *mut ::core::ffi::c_char,
                                        (*(*entry).filename).len.wrapping_add(1 as size_t)
                                            as uint32_t,
                                    );
                                } else {
                                    phar_set_32(
                                        &raw mut entry_buffer as *mut ::core::ffi::c_char,
                                        (*(*entry).filename).len as uint32_t,
                                    );
                                }
                                if 4 as ssize_t
                                    != _php_stream_write(
                                        newfile,
                                        &raw mut entry_buffer as *mut ::core::ffi::c_char,
                                        4 as size_t,
                                    )
                                    || (*(*entry).filename).len
                                        != _php_stream_write(
                                            newfile,
                                            &raw mut (*(*entry).filename).val
                                                as *mut ::core::ffi::c_char,
                                            (*(*entry).filename).len,
                                        ) as size_t
                                    || (*entry).is_dir() as ::core::ffi::c_int != 0
                                        && 1 as ssize_t
                                            != _php_stream_write(
                                                newfile,
                                                b"/\0" as *const u8 as *const ::core::ffi::c_char,
                                                1 as size_t,
                                            )
                                {
                                    if must_close_old_file {
                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                    }
                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        if (*entry).is_dir() != 0 {
                                            zend_spprintf(
                                                error,
                                                0 as size_t,
                                                b"unable to write filename of directory \"%s\" to manifest of new phar \"%s\"\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut (*(*entry).filename).val
                                                    as *mut ::core::ffi::c_char,
                                                (*phar).fname,
                                            );
                                        } else {
                                            zend_spprintf(
                                                error,
                                                0 as size_t,
                                                b"unable to write filename of file \"%s\" to manifest of new phar \"%s\"\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut (*(*entry).filename).val
                                                    as *mut ::core::ffi::c_char,
                                                (*phar).fname,
                                            );
                                        }
                                    }
                                    current_block = 5980540285448236228;
                                    break;
                                } else {
                                    mytime = time(::core::ptr::null_mut::<time_t>())
                                        as uint32_t;
                                    phar_set_32(
                                        &raw mut entry_buffer as *mut ::core::ffi::c_char,
                                        (*entry).uncompressed_filesize,
                                    );
                                    phar_set_32(
                                        (&raw mut entry_buffer as *mut ::core::ffi::c_char)
                                            .offset(4 as ::core::ffi::c_int as isize),
                                        mytime,
                                    );
                                    phar_set_32(
                                        (&raw mut entry_buffer as *mut ::core::ffi::c_char)
                                            .offset(8 as ::core::ffi::c_int as isize),
                                        (*entry).compressed_filesize,
                                    );
                                    phar_set_32(
                                        (&raw mut entry_buffer as *mut ::core::ffi::c_char)
                                            .offset(12 as ::core::ffi::c_int as isize),
                                        (*entry).crc32,
                                    );
                                    phar_set_32(
                                        (&raw mut entry_buffer as *mut ::core::ffi::c_char)
                                            .offset(16 as ::core::ffi::c_int as isize),
                                        (*entry).flags,
                                    );
                                    metadata_str = (*entry).metadata_tracker.str_0;
                                    phar_set_32(
                                        (&raw mut entry_buffer as *mut ::core::ffi::c_char)
                                            .offset(20 as ::core::ffi::c_int as isize),
                                        (if php_zend_type_core::ptr_is_present(metadata_str.is_null()) {
                                            (*metadata_str).len
                                        } else {
                                            0 as size_t
                                        }) as uint32_t,
                                    );
                                    if ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                                        as usize
                                        != _php_stream_write(
                                            newfile,
                                            &raw mut entry_buffer as *mut ::core::ffi::c_char,
                                            ::core::mem::size_of::<[::core::ffi::c_char; 24]>()
                                                as size_t,
                                        ) as usize
                                        || php_zend_type_core::ptr_is_present(metadata_str.is_null())
                                            && (*metadata_str).len
                                                != _php_stream_write(
                                                    newfile,
                                                    &raw const (*metadata_str).val
                                                        as *const ::core::ffi::c_char,
                                                    (*metadata_str).len,
                                                ) as size_t
                                    {
                                        if must_close_old_file {
                                            _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                        }
                                        _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                            zend_spprintf(
                                                error,
                                                0 as size_t,
                                                b"unable to write temporary manifest of file \"%s\" to manifest of new phar \"%s\"\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut (*(*entry).filename).val
                                                    as *mut ::core::ffi::c_char,
                                                (*phar).fname,
                                            );
                                        }
                                        current_block = 5980540285448236228;
                                        break;
                                    }
                                }
                            }
                        }
                        _p_0 = _p_0.offset(1);
                    }
                    match current_block {
                        5980540285448236228 => {}
                        _ => {
                            if manifest_hack {
                                if 1 as ssize_t
                                    != _php_stream_write(
                                        newfile,
                                        &raw mut manifest as *mut ::core::ffi::c_char,
                                        1 as size_t,
                                    )
                                {
                                    if must_close_old_file {
                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                    }
                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                        zend_spprintf(
                                            error,
                                            0 as size_t,
                                            b"unable to write manifest padding byte\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                    current_block = 5980540285448236228;
                                } else {
                                    current_block = 5913497314667414582;
                                }
                            } else {
                                current_block = 5913497314667414582;
                            }
                            match current_block {
                                5980540285448236228 => {}
                                _ => {
                                    offset = _php_stream_tell(newfile) as zend_long;
                                    let mut __ht_1: *const HashTable = &raw mut (*phar)
                                        .manifest;
                                    let mut _p_1: *mut Bucket = (*__ht_1)
                                        .c2rust_unnamed
                                        .arData
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    let mut _end_1: *const Bucket = (*__ht_1)
                                        .c2rust_unnamed
                                        .arData
                                        .offset((*__ht_1).nNumUsed as isize);
                                    loop {
                                        if !(_p_1 != _end_1 as *mut Bucket) {
                                            current_block = 15461023187996150249;
                                            break;
                                        }
                                        let mut _z_1: *mut zval = &raw mut (*_p_1).val;
                                        if 0 as ::core::ffi::c_int != 0
                                            && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                                        {
                                            _z_1 = (*_z_1).value.zv as *mut zval;
                                        }
                                        if !((zval_get_type(_z_1) as ::core::ffi::c_int
                                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                            as ::core::ffi::c_long != 0)
                                        {
                                            entry = (*_z_1).value.ptr as *mut phar_entry_info;
                                            if !((*entry).is_deleted() as ::core::ffi::c_int != 0
                                                || (*entry).is_dir() as ::core::ffi::c_int != 0
                                                || (*entry).is_mounted() as ::core::ffi::c_int != 0)
                                            {
                                                if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
                                                    file = (*entry).cfp;
                                                    _php_stream_seek(
                                                        file,
                                                        (*entry).header_offset as zend_off_t,
                                                        0 as ::core::ffi::c_int,
                                                    );
                                                } else {
                                                    file = phar_get_efp(entry, 0 as ::core::ffi::c_int);
                                                    if -(1 as ::core::ffi::c_int)
                                                        == phar_seek_efp(
                                                            entry,
                                                            0 as zend_off_t,
                                                            SEEK_SET,
                                                            0 as zend_off_t,
                                                            0 as ::core::ffi::c_int,
                                                        )
                                                    {
                                                        if must_close_old_file {
                                                            _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                                        }
                                                        _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                            zend_spprintf(
                                                                error,
                                                                0 as size_t,
                                                                b"unable to seek to start of file \"%s\" while creating new phar \"%s\"\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                &raw mut (*(*entry).filename).val
                                                                    as *mut ::core::ffi::c_char,
                                                                (*phar).fname,
                                                            );
                                                        }
                                                        current_block = 5980540285448236228;
                                                        break;
                                                    }
                                                }
                                                if php_zend_type_core::ptr_is_absent(file.is_null()) {
                                                    if must_close_old_file {
                                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                                    }
                                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                        zend_spprintf(
                                                            error,
                                                            0 as size_t,
                                                            b"unable to seek to start of file \"%s\" while creating new phar \"%s\"\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            &raw mut (*(*entry).filename).val
                                                                as *mut ::core::ffi::c_char,
                                                            (*phar).fname,
                                                        );
                                                    }
                                                    current_block = 5980540285448236228;
                                                    break;
                                                } else {
                                                    (*entry).offset_abs = offset;
                                                    (*entry).offset = (*entry).offset_abs;
                                                    offset += (*entry).compressed_filesize as zend_long;
                                                    if _php_stream_copy_to_stream_ex(
                                                        file,
                                                        newfile,
                                                        (*entry).compressed_filesize as size_t,
                                                        &raw mut wrote,
                                                    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                                                    {
                                                        if must_close_old_file {
                                                            _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                                        }
                                                        _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                            zend_spprintf(
                                                                error,
                                                                0 as size_t,
                                                                b"unable to write contents of file \"%s\" to new phar \"%s\"\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                &raw mut (*(*entry).filename).val
                                                                    as *mut ::core::ffi::c_char,
                                                                (*phar).fname,
                                                            );
                                                        }
                                                        current_block = 5980540285448236228;
                                                        break;
                                                    } else {
                                                        (*entry).set_is_modified(0 as uint32_t as uint32_t);
                                                        if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
                                                            (*entry).cfp = ::core::ptr::null_mut::<php_stream>();
                                                            (*entry).header_offset = 0 as zend_long;
                                                        }
                                                        if (*entry).fp_type as ::core::ffi::c_uint
                                                            == PHAR_MOD as ::core::ffi::c_int as ::core::ffi::c_uint
                                                        {
                                                            if (*entry).fp_refcount == 0 as ::core::ffi::c_int
                                                                && (*entry).fp != (*phar).fp && (*entry).fp != (*phar).ufp
                                                            {
                                                                _php_stream_free((*entry).fp, PHP_STREAM_FREE_CLOSE);
                                                            }
                                                            (*entry).fp = ::core::ptr::null_mut::<php_stream>();
                                                            (*entry).fp_type = PHAR_FP;
                                                        } else if (*entry).fp_type as ::core::ffi::c_uint
                                                            == PHAR_UFP as ::core::ffi::c_int as ::core::ffi::c_uint
                                                        {
                                                            (*entry).fp_type = PHAR_FP;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _p_1 = _p_1.offset(1);
                                    }
                                    match current_block {
                                        5980540285448236228 => {}
                                        _ => {
                                            if php_zend_type_core::ptr_is_present(shared_cfp.is_null()) {
                                                _php_stream_free(shared_cfp, PHP_STREAM_FREE_CLOSE);
                                                shared_cfp = ::core::ptr::null_mut::<php_stream>();
                                            }
                                            if php_zend_type_core::flags_any_set(global_flags, PHAR_HDR_SIGNATURE) {
                                                let mut sig_buf: [::core::ffi::c_char; 4] = [0; 4];
                                                _php_stream_seek(newfile, 0 as zend_off_t, SEEK_SET);
                                                if php_zend_type_core::ptr_is_present((*phar).signature.is_null()) {
                                                    _efree((*phar).signature as *mut ::core::ffi::c_void);
                                                    (*phar).signature = ::core::ptr::null_mut::<
                                                        ::core::ffi::c_char,
                                                    >();
                                                }
                                                match (*phar).sig_flags {
                                                    _ => {}
                                                }
                                                let mut digest: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                                    ::core::ffi::c_char,
                                                >();
                                                let mut digest_len: size_t = 0;
                                                if FAILURE as ::core::ffi::c_int
                                                    == phar_create_signature(
                                                        phar,
                                                        newfile,
                                                        &raw mut digest,
                                                        &raw mut digest_len,
                                                        error,
                                                    ) as ::core::ffi::c_int
                                                {
                                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                        let mut save: *mut ::core::ffi::c_char = *error;
                                                        zend_spprintf(
                                                            error,
                                                            0 as size_t,
                                                            b"phar error: unable to write signature: %s\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            save,
                                                        );
                                                        _efree(save as *mut ::core::ffi::c_void);
                                                    }
                                                    if php_zend_type_core::ptr_is_present(digest.is_null()) {
                                                        _efree(digest as *mut ::core::ffi::c_void);
                                                    }
                                                    if must_close_old_file {
                                                        _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                                    }
                                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                                    return EOF;
                                                }
                                                _php_stream_write(newfile, digest, digest_len);
                                                _efree(digest as *mut ::core::ffi::c_void);
                                                if (*phar).sig_flags == PHAR_SIG_OPENSSL as uint32_t
                                                    || (*phar).sig_flags == PHAR_SIG_OPENSSL_SHA256 as uint32_t
                                                    || (*phar).sig_flags == PHAR_SIG_OPENSSL_SHA512 as uint32_t
                                                {
                                                    phar_set_32(
                                                        &raw mut sig_buf as *mut ::core::ffi::c_char,
                                                        digest_len as uint32_t,
                                                    );
                                                    _php_stream_write(
                                                        newfile,
                                                        &raw mut sig_buf as *mut ::core::ffi::c_char,
                                                        4 as size_t,
                                                    );
                                                }
                                                phar_set_32(
                                                    &raw mut sig_buf as *mut ::core::ffi::c_char,
                                                    (*phar).sig_flags,
                                                );
                                                _php_stream_write(
                                                    newfile,
                                                    &raw mut sig_buf as *mut ::core::ffi::c_char,
                                                    4 as size_t,
                                                );
                                                _php_stream_write(
                                                    newfile,
                                                    b"GBMB\0" as *const u8 as *const ::core::ffi::c_char,
                                                    4 as size_t,
                                                );
                                            }
                                            if php_zend_type_core::ptr_is_present((*phar).fp.is_null())
                                                && !phar_fp_in_use(phar, (*phar).fp)
                                            {
                                                _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
                                            }
                                            if php_zend_type_core::ptr_is_present((*phar).ufp.is_null()) {
                                                if !phar_fp_in_use(phar, (*phar).ufp) {
                                                    _php_stream_free((*phar).ufp, PHP_STREAM_FREE_CLOSE);
                                                }
                                                (*phar).ufp = ::core::ptr::null_mut::<php_stream>();
                                            }
                                            if must_close_old_file {
                                                _php_stream_free(oldfile, PHP_STREAM_FREE_CLOSE);
                                            }
                                            (*phar).halt_offset = halt_offset;
                                            (*phar).set_is_brandnew(0 as uint32_t as uint32_t);
                                            _php_stream_seek(newfile, 0 as zend_off_t, SEEK_SET);
                                            if (*phar).donotflush() != 0 {
                                                (*phar).fp = newfile;
                                            } else {
                                                (*phar).fp = _php_stream_open_wrapper_ex(
                                                    (*phar).fname,
                                                    b"w+b\0" as *const u8 as *const ::core::ffi::c_char,
                                                    0x2 as ::core::ffi::c_int | 0x10 as ::core::ffi::c_int
                                                        | 0x8 as ::core::ffi::c_int,
                                                    ::core::ptr::null_mut::<*mut zend_string>(),
                                                    ::core::ptr::null_mut::<php_stream_context>(),
                                                );
                                                if php_zend_type_core::ptr_is_absent((*phar).fp.is_null()) {
                                                    (*phar).fp = newfile;
                                                    if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                        zend_spprintf(
                                                            error,
                                                            4096 as size_t,
                                                            b"unable to open new phar \"%s\" for writing\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            (*phar).fname,
                                                        );
                                                    }
                                                    return EOF;
                                                }
                                                if php_zend_type_core::flags_any_set((*phar).flags, PHAR_FILE_COMPRESSED_GZ as uint32_t)
                                                {
                                                    let mut filterparams: zval = _zval_struct {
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
                                                    let mut __z: *mut zval = &raw mut filterparams;
                                                    (*__z).value.arr = __arr as *mut zend_array;
                                                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                                                    add_assoc_long(
                                                        &raw mut filterparams,
                                                        b"window\0" as *const u8 as *const ::core::ffi::c_char,
                                                        (MAX_WBITS + 16 as ::core::ffi::c_int) as zend_long,
                                                    );
                                                    filter = php_stream_filter_create(
                                                        b"zlib.deflate\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut filterparams,
                                                        (*(*phar).fp).is_persistent() as uint8_t,
                                                    );
                                                    zend_array_destroy(
                                                        filterparams.value.arr as *mut HashTable,
                                                    );
                                                    if php_zend_type_core::ptr_is_absent(filter.is_null()) {
                                                        if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                            zend_spprintf(
                                                                error,
                                                                4096 as size_t,
                                                                b"unable to compress all contents of phar \"%s\" using zlib, PHP versions older than 5.2.6 have a buggy zlib\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                (*phar).fname,
                                                            );
                                                        }
                                                        return EOF;
                                                    }
                                                    _php_stream_filter_append(
                                                        &raw mut (*(*phar).fp).writefilters,
                                                        filter,
                                                    );
                                                    _php_stream_copy_to_stream_ex(
                                                        newfile,
                                                        (*phar).fp,
                                                        -(1 as ::core::ffi::c_int) as size_t,
                                                        ::core::ptr::null_mut::<size_t>(),
                                                    );
                                                    _php_stream_filter_flush(
                                                        filter,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    php_stream_filter_remove(
                                                        filter,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
                                                    (*phar).fp = newfile;
                                                } else if php_zend_type_core::flags_any_set((*phar).flags, PHAR_FILE_COMPRESSED_BZ2 as uint32_t)
                                                {
                                                    filter = php_stream_filter_create(
                                                        b"bzip2.compress\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        ::core::ptr::null_mut::<zval>(),
                                                        (*(*phar).fp).is_persistent() as uint8_t,
                                                    );
                                                    _php_stream_filter_append(
                                                        &raw mut (*(*phar).fp).writefilters,
                                                        filter,
                                                    );
                                                    _php_stream_copy_to_stream_ex(
                                                        newfile,
                                                        (*phar).fp,
                                                        -(1 as ::core::ffi::c_int) as size_t,
                                                        ::core::ptr::null_mut::<size_t>(),
                                                    );
                                                    _php_stream_filter_flush(
                                                        filter,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    php_stream_filter_remove(
                                                        filter,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    _php_stream_free((*phar).fp, PHP_STREAM_FREE_CLOSE);
                                                    (*phar).fp = newfile;
                                                } else {
                                                    _php_stream_copy_to_stream_ex(
                                                        newfile,
                                                        (*phar).fp,
                                                        -(1 as ::core::ffi::c_int) as size_t,
                                                        ::core::ptr::null_mut::<size_t>(),
                                                    );
                                                    _php_stream_free(newfile, PHP_STREAM_FREE_CLOSE);
                                                }
                                            }
                                            if -(1 as ::core::ffi::c_int)
                                                == _php_stream_seek(
                                                    (*phar).fp,
                                                    (*phar).halt_offset as zend_off_t,
                                                    0 as ::core::ffi::c_int,
                                                )
                                            {
                                                if php_zend_type_core::ptr_is_present(error.is_null()) {
                                                    zend_spprintf(
                                                        error,
                                                        0 as size_t,
                                                        b"unable to seek to __HALT_COMPILER(); in new phar \"%s\"\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        (*phar).fname,
                                                    );
                                                }
                                                return EOF;
                                            }
                                            return 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(shared_cfp.is_null()) {
        _php_stream_free(shared_cfp, PHP_STREAM_FREE_CLOSE);
    }
    let mut __ht_2: *const HashTable = &raw mut (*phar).manifest;
    let mut _p_2: *mut Bucket = (*__ht_2)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end_2: *const Bucket = (*__ht_2)
        .c2rust_unnamed
        .arData
        .offset((*__ht_2).nNumUsed as isize);
    while _p_2 != _end_2 as *mut Bucket {
        let mut _z_2: *mut zval = &raw mut (*_p_2).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z_2 = (*_z_2).value.zv as *mut zval;
        }
        if !((zval_get_type(_z_2) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            entry = (*_z_2).value.ptr as *mut phar_entry_info;
            if php_zend_type_core::ptr_is_present((*entry).cfp.is_null()) {
                (*entry).cfp = ::core::ptr::null_mut::<php_stream>();
                (*entry).header_offset = 0 as zend_long;
            }
        }
        _p_2 = _p_2.offset(1);
    }
    return EOF;
}
unsafe extern "C" fn phar_zend_stream_reader(
    mut handle: *mut ::core::ffi::c_void,
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> ssize_t {
    return _php_stream_read(phar_get_pharfp(handle as *mut phar_archive_data), buf, len);
}
unsafe extern "C" fn phar_zend_stream_fsizer(
    mut handle: *mut ::core::ffi::c_void,
) -> size_t {
    return (*(handle as *mut phar_archive_data)).halt_offset.wrapping_add(32 as size_t);
}
#[no_mangle]
pub static mut phar_orig_compile_file: Option<
    unsafe extern "C" fn(*mut zend_file_handle, ::core::ffi::c_int) -> *mut zend_op_array,
> = None;
pub unsafe extern "C" fn phar_resolve_path(
    mut filename: *mut zend_string,
) -> *mut zend_string {
    let mut ret: *mut zend_string = phar_find_in_include_path(
        filename,
        ::core::ptr::null_mut::<*mut phar_archive_data>(),
    );
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        ret = phar_save_resolve_path.expect("non-null function pointer")(filename);
    }
    return ret;
}
pub unsafe extern "C" fn phar_compile_file(
    mut file_handle: *mut zend_file_handle,
    mut type_0: ::core::ffi::c_int,
) -> *mut zend_op_array {
    let mut res: *mut zend_op_array = ::core::ptr::null_mut::<zend_op_array>();
    let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut failed: ::core::ffi::c_int = 0;
    let mut phar: *mut phar_archive_data = ::core::ptr::null_mut::<phar_archive_data>();
    if php_zend_type_core::ptr_is_absent(file_handle.is_null()) || php_zend_type_core::ptr_is_absent((*file_handle).filename.is_null()) {
        return phar_orig_compile_file
            .expect("non-null function pointer")(file_handle, type_0);
    }
    if !strstr(
            &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
            b".phar\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        && strstr(
                &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
                b"://\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
    {
        if SUCCESS as ::core::ffi::c_int
            == phar_open_from_filename(
                &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
                (*(*file_handle).filename).len,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                0 as size_t,
                0 as uint32_t,
                &raw mut phar,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            ) as ::core::ffi::c_int
        {
            if (*phar).is_zip() as ::core::ffi::c_int != 0
                || (*phar).is_tar() as ::core::ffi::c_int != 0
            {
                let mut f: zend_file_handle = _zend_file_handle {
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
                name = zend_strpprintf(
                    4096 as size_t,
                    b"phar://%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*file_handle).filename).val as *mut ::core::ffi::c_char,
                    b".phar/stub.php\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_stream_init_filename_ex(&raw mut f, name as *mut zend_string);
                if SUCCESS as ::core::ffi::c_int
                    == zend_stream_open_function
                        .expect("non-null function pointer")(&raw mut f)
                        as ::core::ffi::c_int
                {
                    zend_string_release(f.filename);
                    f.filename = (*file_handle).filename;
                    if php_zend_type_core::ptr_is_present(f.opened_path.is_null()) {
                        zend_string_release(f.opened_path);
                    }
                    f.opened_path = (*file_handle).opened_path;
                    match (*file_handle).type_0 as ::core::ffi::c_int {
                        2 => {
                            if (*file_handle).handle.stream.closer.is_some()
                                && php_zend_type_core::ptr_is_present((*file_handle).handle.stream.handle.is_null())
                            {
                                (*file_handle)
                                    .handle
                                    .stream
                                    .closer
                                    .expect(
                                        "non-null function pointer",
                                    )((*file_handle).handle.stream.handle);
                            }
                            (*file_handle).handle.stream.handle = NULL_0;
                        }
                        _ => {}
                    }
                    *file_handle = f;
                }
            } else if php_zend_type_core::flags_any_set((*phar).flags, PHAR_FILE_COMPRESSION_MASK as uint32_t) {
                (*file_handle).type_0 = ZEND_HANDLE_STREAM as ::core::ffi::c_int
                    as uint8_t;
                (*file_handle).handle.stream.handle = phar as *mut ::core::ffi::c_void;
                (*file_handle).handle.stream.reader = Some(
                    phar_zend_stream_reader
                        as unsafe extern "C" fn(
                            *mut ::core::ffi::c_void,
                            *mut ::core::ffi::c_char,
                            size_t,
                        ) -> ssize_t,
                ) as zend_stream_reader_t;
                (*file_handle).handle.stream.closer = None;
                (*file_handle).handle.stream.fsizer = Some(
                    phar_zend_stream_fsizer
                        as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t,
                ) as zend_stream_fsizer_t;
                (*file_handle).handle.stream.isatty = 0 as ::core::ffi::c_int;
                if (*phar).is_persistent() as ::core::ffi::c_int != 0 {
                    _php_stream_seek(
                        (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp,
                        0 as zend_off_t,
                        SEEK_SET,
                    );
                } else {
                    _php_stream_seek((*phar).fp, 0 as zend_off_t, SEEK_SET);
                };
            }
        }
    }
    let mut __orig_bailout: *mut sigjmp_buf = executor_globals.bailout;
    let mut __bailout: sigjmp_buf = [__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: __sigset_t { __val: [0; 16] },
    }; 1];
    executor_globals.bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut __jmp_buf_tag, 0 as ::core::ffi::c_int)
        == 0 as ::core::ffi::c_int
    {
        failed = 0 as ::core::ffi::c_int;
        compiler_globals.zend_lineno = 0 as ::core::ffi::c_int;
        res = phar_orig_compile_file
            .expect("non-null function pointer")(file_handle, type_0);
    } else {
        executor_globals.bailout = __orig_bailout;
        failed = 1 as ::core::ffi::c_int;
        res = ::core::ptr::null_mut::<zend_op_array>();
    }
    executor_globals.bailout = __orig_bailout;
    if php_zend_type_core::ptr_is_present(name.is_null()) {
        zend_string_release(name as *mut zend_string);
    }
    if php_zend_type_core::value_is_nonzero(failed) {
        _zend_bailout(
            b"/home/hatch/workspace/php-src/ext/phar/phar.c\0" as *const u8
                as *const ::core::ffi::c_char,
            3370 as uint32_t,
        );
    }
    return res;
}
unsafe extern "C" fn mime_type_dtor(mut zv: *mut zval) {
    free((*zv).value.ptr);
}
#[no_mangle]
pub unsafe extern "C" fn zm_globals_ctor_phar(
    mut phar_globals_0: *mut zend_phar_globals,
) {
    let mut mime: phar_mime_type = _phar_mime_type {
        mime: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        len: 0,
        type_0: 0,
    };
    memset(
        phar_globals_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<zend_phar_globals>() as size_t,
    );
    (*phar_globals_0).phar_persist_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*phar_globals_0).phar_fname_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*phar_globals_0).phar_alias_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
    (*phar_globals_0).readonly = 1 as ::core::ffi::c_int != 0;
    _zend_hash_init(
        &raw mut (*phar_globals_0).mime_types,
        0 as uint32_t,
        Some(mime_type_dtor as unsafe extern "C" fn(*mut zval) -> ()),
        1 as ::core::ffi::c_int != 0,
    );
    mime.mime = b"text/html\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{1}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"phps\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"c\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"cc\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"cpp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"c++\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"dtd\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"h\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"log\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"rng\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"txt\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"xsd\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\0' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"php\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\0' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"inc\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"video/avi\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"avi\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/bmp\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"bmp\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/css\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"css\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/gif\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"gif\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/html\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"htm\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/html\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"html\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/html\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"htmls\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/x-ico\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"ico\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/jpeg\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"jpe\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/jpeg\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"jpg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/jpeg\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"jpeg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"application/x-javascript\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"js\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"audio/midi\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"midi\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"audio/midi\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mid\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"audio/mod\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mod\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"movie/quicktime\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mov\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"audio/mp3\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mp3\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"video/mpeg\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mpg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"video/mpeg\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"mpeg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"application/pdf\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"pdf\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/png\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"png\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"application/shockwave-flash\0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"swf\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/tiff\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"tif\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/tiff\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"tiff\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"audio/wav\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"wav\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"image/xbm\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"xbm\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    mime.mime = b"text/xml\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    mime.len = (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
        .wrapping_add(1 as usize) as uint32_t;
    mime.type_0 = '\u{2}' as i32 as ::core::ffi::c_char;
    zend_hash_str_add_mem(
        &raw mut (*phar_globals_0).mime_types,
        b"xml\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut mime as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<phar_mime_type>() as size_t,
    );
    phar_restore_orig_functions();
}
#[no_mangle]
pub unsafe extern "C" fn zm_globals_dtor_phar(
    mut phar_globals_0: *mut zend_phar_globals,
) {
    zend_hash_destroy(&raw mut (*phar_globals_0).mime_types);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_phar(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    // Round 551: real startup (php-fpm/phpdbg) restores the
    // GINIT + REGISTER_INI_ENTRIES stripped for the harness
    // (harness INI_INIT registers this table Once instead);
    // without it the ini surface was 174 vs oracle 292.
    extern "C" {
        static PHP_C2RUST_REAL_STARTUP: bool;
    }
    if PHP_C2RUST_REAL_STARTUP {
        zm_globals_ctor_phar(&raw mut phar_globals);
        zend_register_ini_entries_ex(
            &raw const ini_entries as *const zend_ini_entry_def,
            module_number,
            type_0,
        );
    }
    phar_orig_compile_file = zend_compile_file;
    zend_compile_file = Some(
        phar_compile_file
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
    phar_save_resolve_path = zend_resolve_path;
    zend_resolve_path = Some(
        phar_resolve_path as unsafe extern "C" fn(*mut zend_string) -> *mut zend_string,
    ) as Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
    phar_object_init();
    phar_intercept_functions_init();
    phar_save_orig_functions();
    return php_register_url_stream_wrapper(
        b"phar\0" as *const u8 as *const ::core::ffi::c_char,
        &raw const php_stream_phar_wrapper,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zm_shutdown_phar(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    php_unregister_url_stream_wrapper(
        b"phar\0" as *const u8 as *const ::core::ffi::c_char,
    );
    phar_intercept_functions_shutdown();
    if zend_compile_file
        == Some(
            phar_compile_file
                as unsafe extern "C" fn(
                    *mut zend_file_handle,
                    ::core::ffi::c_int,
                ) -> *mut zend_op_array,
        )
    {
        zend_compile_file = phar_orig_compile_file;
    }
    if phar_globals.manifest_cached {
        zend_hash_destroy(&raw mut cached_phars);
        zend_hash_destroy(&raw mut cached_alias);
    }
    zend_unregister_ini_entries_ex(module_number, type_0);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn phar_request_initialize() {
    if !phar_globals.request_init {
        phar_globals.last_phar = ::core::ptr::null_mut::<phar_archive_data>();
        phar_globals.last_alias = ::core::ptr::null_mut::<::core::ffi::c_char>();
        phar_globals.last_phar_name = phar_globals.last_alias;
        phar_globals.has_bz2 = zend_hash_str_exists(
            &raw mut module_registry,
            b"bz2\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        phar_globals.has_zlib = zend_hash_str_exists(
            &raw mut module_registry,
            b"zlib\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        phar_globals.request_init = 1 as ::core::ffi::c_int != 0;
        phar_globals.request_ends = 0 as ::core::ffi::c_int != 0;
        phar_globals.request_done = 0 as ::core::ffi::c_int != 0;
        _zend_hash_init(
            &raw mut phar_globals.phar_fname_map,
            5 as uint32_t,
            Some(destroy_phar_data as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        _zend_hash_init(
            &raw mut phar_globals.phar_persist_map,
            5 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        _zend_hash_init(
            &raw mut phar_globals.phar_alias_map,
            5 as uint32_t,
            None,
            0 as ::core::ffi::c_int != 0,
        );
        if phar_globals.manifest_cached {
            let mut pphar: *mut phar_archive_data = ::core::ptr::null_mut::<
                phar_archive_data,
            >();
            let mut stuff: *mut phar_entry_fp = _ecalloc(
                zend_hash_num_elements(&raw mut cached_phars) as size_t,
                ::core::mem::size_of::<phar_entry_fp>() as size_t,
            ) as *mut phar_entry_fp;
            let mut __ht: *const HashTable = &raw mut cached_phars;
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
                if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    pphar = (*_z).value.ptr as *mut phar_archive_data;
                    let ref mut fresh2 = (*stuff.offset((*pphar).phar_pos as isize))
                        .manifest;
                    *fresh2 = _ecalloc(
                        zend_hash_num_elements(&raw mut (*pphar).manifest) as size_t,
                        ::core::mem::size_of::<phar_entry_fp_info>() as size_t,
                    ) as *mut phar_entry_fp_info;
                }
                _p = _p.offset(1);
            }
            phar_globals.cached_fp = stuff;
        }
        phar_globals.phar_SERVER_mung_list = 0 as ::core::ffi::c_int;
        phar_globals.cwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
        phar_globals.cwd_len = 0 as uint32_t;
        phar_globals.cwd_init = 0 as ::core::ffi::c_int != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zm_deactivate_phar(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    phar_globals.request_ends = 1 as ::core::ffi::c_int != 0;
    if phar_globals.request_init {
        phar_release_functions();
        zend_hash_destroy(&raw mut phar_globals.phar_alias_map);
        phar_globals.phar_alias_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
        zend_hash_destroy(&raw mut phar_globals.phar_fname_map);
        phar_globals.phar_fname_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
        zend_hash_destroy(&raw mut phar_globals.phar_persist_map);
        phar_globals.phar_persist_map.u.flags = HASH_FLAG_UNINITIALIZED as uint32_t;
        phar_globals.phar_SERVER_mung_list = 0 as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_present(phar_globals.cached_fp.is_null()) {
            let mut i: uint32_t = 0 as uint32_t;
            while i < zend_hash_num_elements(&raw mut cached_phars) {
                if !(*phar_globals.cached_fp.offset(i as isize)).fp.is_null() {
                    _php_stream_free(
                        (*phar_globals.cached_fp.offset(i as isize)).fp,
                        PHP_STREAM_FREE_CLOSE,
                    );
                }
                if !(*phar_globals.cached_fp.offset(i as isize)).ufp.is_null() {
                    _php_stream_free(
                        (*phar_globals.cached_fp.offset(i as isize)).ufp,
                        PHP_STREAM_FREE_CLOSE,
                    );
                }
                _efree(
                    (*phar_globals.cached_fp.offset(i as isize)).manifest
                        as *mut ::core::ffi::c_void,
                );
                i = i.wrapping_add(1);
            }
            _efree(phar_globals.cached_fp as *mut ::core::ffi::c_void);
            phar_globals.cached_fp = ::core::ptr::null_mut::<phar_entry_fp>();
        }
        phar_globals.request_init = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_present(phar_globals.cwd.is_null()) {
            _efree(phar_globals.cwd as *mut ::core::ffi::c_void);
        }
        phar_globals.cwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
        phar_globals.cwd_len = 0 as uint32_t;
        phar_globals.cwd_init = 0 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::ptr_is_present(phar_globals.openssl_privatekey.is_null()) {
        zend_string_release(phar_globals.openssl_privatekey as *mut zend_string);
        phar_globals.openssl_privatekey = ::core::ptr::null_mut::<zend_string>();
    }
    phar_globals.request_done = 1 as ::core::ffi::c_int != 0;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zm_info_phar(mut zend_module: *mut zend_module_entry) {
    phar_request_initialize();
    php_info_print_table_start();
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Phar: PHP Archive support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Phar API version\0" as *const u8 as *const ::core::ffi::c_char,
        PHP_PHAR_API_VERSION.as_ptr(),
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Phar-based phar archives\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Tar-based phar archives\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"ZIP-based phar archives\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if phar_globals.has_zlib {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"gzip compression\0" as *const u8 as *const ::core::ffi::c_char,
            b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"gzip compression\0" as *const u8 as *const ::core::ffi::c_char,
            b"disabled (install ext/zlib)\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if phar_globals.has_bz2 {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"bzip2 compression\0" as *const u8 as *const ::core::ffi::c_char,
            b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        php_info_print_table_row(
            2 as ::core::ffi::c_int,
            b"bzip2 compression\0" as *const u8 as *const ::core::ffi::c_char,
            b"disabled (install ext/bz2)\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    php_info_print_table_row(
        2 as ::core::ffi::c_int,
        b"Native OpenSSL support\0" as *const u8 as *const ::core::ffi::c_char,
        b"enabled\0" as *const u8 as *const ::core::ffi::c_char,
    );
    php_info_print_table_end();
    php_info_print_box_start(0 as ::core::ffi::c_int);
    let mut __str: *const ::core::ffi::c_char = b"Phar based on pear/PHP_Archive, original concept by Davey Shafik.\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str, strlen(__str));
    let mut __str_0: *const ::core::ffi::c_char = if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        b"<br />\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\n\0" as *const u8 as *const ::core::ffi::c_char
    };
    php_output_write(__str_0, strlen(__str_0));
    let mut __str_1: *const ::core::ffi::c_char = b"Phar fully realized by Gregory Beaver and Marcus Boerger.\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_1, strlen(__str_1));
    let mut __str_2: *const ::core::ffi::c_char = if php_zend_type_core::value_is_zero(sapi_module.phpinfo_as_text) {
        b"<br />\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\n\0" as *const u8 as *const ::core::ffi::c_char
    };
    php_output_write(__str_2, strlen(__str_2));
    let mut __str_3: *const ::core::ffi::c_char = b"Portions of tar implementation Copyright (c) 2003-2009 Tim Kientzle.\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_3, strlen(__str_3));
    php_info_print_box_end();
    display_ini_entries(zend_module);
}
static mut phar_deps: [zend_module_dep; 8] = [
    _zend_module_dep {
        name: b"apc\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"bz2\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"openssl\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"zlib\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"standard\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_OPTIONAL as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"hash\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: b"spl\0" as *const u8 as *const ::core::ffi::c_char,
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: MODULE_DEP_REQUIRED as ::core::ffi::c_uchar,
    },
    _zend_module_dep {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        rel: ::core::ptr::null::<::core::ffi::c_char>(),
        version: ::core::ptr::null::<::core::ffi::c_char>(),
        type_0: 0 as ::core::ffi::c_uchar,
    },
];
#[no_mangle]
pub static mut phar_module_entry: zend_module_entry = unsafe {
    _zend_module_entry {
        size: ::core::mem::size_of::<zend_module_entry>() as ::core::ffi::c_ushort,
        zend_api: ZEND_MODULE_API_NO as ::core::ffi::c_uint,
        zend_debug: ZEND_DEBUG as ::core::ffi::c_uchar,
        zts: USING_ZTS as ::core::ffi::c_uchar,
        ini_entry: ::core::ptr::null::<_zend_ini_entry>(),
        deps: &raw const phar_deps as *const _zend_module_dep,
        name: b"Phar\0" as *const u8 as *const ::core::ffi::c_char,
        functions: ::core::ptr::null::<_zend_function_entry>(),
        module_startup_func: Some(
            zm_startup_phar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        module_shutdown_func: Some(
            zm_shutdown_phar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        request_startup_func: None,
        request_shutdown_func: Some(
            zm_deactivate_phar
                as unsafe extern "C" fn(
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> zend_result,
        ),
        info_func: Some(
            zm_info_phar as unsafe extern "C" fn(*mut zend_module_entry) -> (),
        ),
        version: PHP_PHAR_VERSION.as_ptr(),
        globals_size: ::core::mem::size_of::<zend_phar_globals>() as size_t,
        globals_ptr: &raw const phar_globals as *mut zend_phar_globals
            as *mut ::core::ffi::c_void,
        globals_ctor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_phar_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_ctor_phar
                    as unsafe extern "C" fn(*mut zend_phar_globals) -> (),
            ),
        ),
        globals_dtor: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_phar_globals) -> ()>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
        >(
            Some(
                zm_globals_dtor_phar
                    as unsafe extern "C" fn(*mut zend_phar_globals) -> (),
            ),
        ),
        post_deactivate_func: None,
        module_started: 0 as ::core::ffi::c_int,
        type_0: 0 as ::core::ffi::c_uchar,
        handle: NULL_0,
        module_number: 0 as ::core::ffi::c_int,
        build_id: b"API20250925,NTS\0" as *const u8 as *const ::core::ffi::c_char,
    }
};
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 4146573523630766050;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 4146573523630766050;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        4146573523630766050 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0 && !success_0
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
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_free(mut str: *mut smart_str) {
    smart_str_free_ex(str, false_0 != 0);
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline]
unsafe extern "C" fn phar_get_stub(
    mut index_php: *const ::core::ffi::c_char,
    mut web: *const ::core::ffi::c_char,
    name_len: ::core::ffi::c_int,
    web_len: ::core::ffi::c_int,
) -> *mut zend_string {
    static mut newstub0: [::core::ffi::c_char; 16] = unsafe {
        ::core::mem::transmute::<
            [u8; 16],
            [::core::ffi::c_char; 16],
        >(*b"<?php\n\n$web = '\0")
    };
    static mut newstub1_0: [::core::ffi::c_char; 1971] = unsafe {
        ::core::mem::transmute::<
            [u8; 1971],
            [::core::ffi::c_char; 1971],
        >(
            *b"';\n\nif (in_array('phar', stream_get_wrappers()) && class_exists('Phar', 0)) {\nPhar::interceptFileFuncs();\nset_include_path('phar://' . __FILE__ . PATH_SEPARATOR . get_include_path());\nPhar::webPhar(null, $web);\ninclude 'phar://' . __FILE__ . '/' . Extract_Phar::START;\nreturn;\n}\n\nif (@(isset($_SERVER['REQUEST_URI']) && isset($_SERVER['REQUEST_METHOD']) && ($_SERVER['REQUEST_METHOD'] == 'GET' || $_SERVER['REQUEST_METHOD'] == 'POST'))) {\nExtract_Phar::go(true);\n$mimes = array(\n'phps' => 2,\n'c' => 'text/plain',\n'cc' => 'text/plain',\n'cpp' => 'text/plain',\n'c++' => 'text/plain',\n'dtd' => 'text/plain',\n'h' => 'text/plain',\n'log' => 'text/plain',\n'rng' => 'text/plain',\n'txt' => 'text/plain',\n'xsd' => 'text/plain',\n'php' => 1,\n'inc' => 1,\n'avi' => 'video/avi',\n'bmp' => 'image/bmp',\n'css' => 'text/css',\n'gif' => 'image/gif',\n'htm' => 'text/html',\n'html' => 'text/html',\n'htmls' => 'text/html',\n'ico' => 'image/x-ico',\n'jpe' => 'image/jpeg',\n'jpg' => 'image/jpeg',\n'jpeg' => 'image/jpeg',\n'js' => 'application/x-javascript',\n'midi' => 'audio/midi',\n'mid' => 'audio/midi',\n'mod' => 'audio/mod',\n'mov' => 'movie/quicktime',\n'mp3' => 'audio/mp3',\n'mpg' => 'video/mpeg',\n'mpeg' => 'video/mpeg',\n'pdf' => 'application/pdf',\n'png' => 'image/png',\n'swf' => 'application/shockwave-flash',\n'tif' => 'image/tiff',\n'tiff' => 'image/tiff',\n'wav' => 'audio/wav',\n'xbm' => 'image/xbm',\n'xml' => 'text/xml',\n);\n\nheader(\"Cache-Control: no-cache, must-revalidate\");\nheader(\"Pragma: no-cache\");\n\n$basename = basename(__FILE__);\nif (!strpos($_SERVER['REQUEST_URI'], $basename)) {\nchdir(Extract_Phar::$temp);\ninclude $web;\nreturn;\n}\n$pt = substr($_SERVER['REQUEST_URI'], strpos($_SERVER['REQUEST_URI'], $basename) + strlen($basename));\nif (!$pt || $pt == '/') {\n$pt = $web;\nheader('HTTP/1.1 301 Moved Permanently');\nheader('Location: ' . $_SERVER['REQUEST_URI'] . '/' . $pt);\nexit;\n}\n$a = realpath(Extract_Phar::$temp . DIRECTORY_SEPARATOR . $pt);\nif (!$a || strlen(dirname($a)) < strlen(\0",
        )
    };
    static mut newstub1_1: [::core::ffi::c_char; 751] = unsafe {
        ::core::mem::transmute::<
            [u8; 751],
            [::core::ffi::c_char; 751],
        >(
            *b"Extract_Phar::$temp)) {\nheader('HTTP/1.0 404 Not Found');\necho \"<html>\\n <head>\\n  <title>File Not Found<title>\\n </head>\\n <body>\\n  <h1>404 - File Not Found</h1>\\n </body>\\n</html>\";\nexit;\n}\n$b = pathinfo($a);\nif (!isset($b['extension'])) {\nheader('Content-Type: text/plain');\nheader('Content-Length: ' . filesize($a));\nreadfile($a);\nexit;\n}\nif (isset($mimes[$b['extension']])) {\nif ($mimes[$b['extension']] === 1) {\ninclude $a;\nexit;\n}\nif ($mimes[$b['extension']] === 2) {\nhighlight_file($a);\nexit;\n}\nheader('Content-Type: ' .$mimes[$b['extension']]);\nheader('Content-Length: ' . filesize($a));\nreadfile($a);\nexit;\n}\n}\n\nclass Extract_Phar\n{\nstatic $temp;\nstatic $origdir;\nconst GZ = 0x1000;\nconst BZ2 = 0x2000;\nconst MASK = 0x3000;\nconst START = '\0",
        )
    };
    static mut newstub2: [::core::ffi::c_char; 16] = unsafe {
        ::core::mem::transmute::<
            [u8; 16],
            [::core::ffi::c_char; 16],
        >(*b"';\nconst LEN = \0")
    };
    static mut newstub3_0: [::core::ffi::c_char; 1954] = unsafe {
        ::core::mem::transmute::<
            [u8; 1954],
            [::core::ffi::c_char; 1954],
        >(
            *b";\n\nstatic function go($return = false)\n{\n$fp = fopen(__FILE__, 'rb');\nfseek($fp, self::LEN);\n$L = unpack('V', $a = fread($fp, 4));\n$m = '';\n\ndo {\n$read = 8192;\nif ($L[1] - strlen($m) < 8192) {\n$read = $L[1] - strlen($m);\n}\n$last = fread($fp, $read);\n$m .= $last;\n} while (strlen($last) && strlen($m) < $L[1]);\n\nif (strlen($m) < $L[1]) {\ndie('ERROR: manifest length read was \"' .\nstrlen($m) .'\" should be \"' .\n$L[1] . '\"');\n}\n\n$info = self::_unpack($m);\n$f = $info['c'];\n\nif ($f & self::GZ) {\nif (!function_exists('gzinflate')) {\ndie('Error: zlib extension is not enabled -' .\n' gzinflate() function needed for zlib-compressed .phars');\n}\n}\n\nif ($f & self::BZ2) {\nif (!function_exists('bzdecompress')) {\ndie('Error: bzip2 extension is not enabled -' .\n' bzdecompress() function needed for bz2-compressed .phars');\n}\n}\n\n$temp = self::tmpdir();\n\nif (!$temp || !is_writable($temp)) {\n$sessionpath = session_save_path();\nif (strpos ($sessionpath, \";\") !== false)\n$sessionpath = substr ($sessionpath, strpos ($sessionpath, \";\")+1);\nif (!file_exists($sessionpath) || !is_dir($sessionpath)) {\ndie('Could not locate temporary directory to extract phar');\n}\n$temp = $sessionpath;\n}\n\n$temp .= '/pharextract/'.basename(__FILE__, '.phar');\nself::$temp = $temp;\nself::$origdir = getcwd();\n@mkdir($temp, 0777, true);\n$temp = realpath($temp);\n\nif (!file_exists($temp . DIRECTORY_SEPARATOR . md5_file(__FILE__))) {\nself::_removeTmpFiles($temp, getcwd());\n@mkdir($temp, 0777, true);\n@file_put_contents($temp . '/' . md5_file(__FILE__), '');\n\nforeach ($info['m'] as $path => $file) {\n$a = !file_exists(dirname($temp . '/' . $path));\n@mkdir(dirname($temp . '/' . $path), 0777, true);\nclearstatcache();\n\nif ($path[strlen($path) - 1] == '/') {\n@mkdir($temp . '/' . $path, 0777);\n} else {\nfile_put_contents($temp . '/' . $path, self::extractFile($path, $file, $fp));\n@chmod($temp . '/' . $path, 0666);\n}\n}\n}\n\nchdir($temp);\n\nif (!$return) {\ninclude self::START;\n}\n}\n\nstatic fun\0",
        )
    };
    static mut newstub3_1: [::core::ffi::c_char; 1917] = unsafe {
        ::core::mem::transmute::<
            [u8; 1917],
            [::core::ffi::c_char; 1917],
        >(
            *b"ction tmpdir()\n{\nif (strpos(PHP_OS, 'WIN') !== false) {\nif ($var = getenv('TMP') ? getenv('TMP') : getenv('TEMP')) {\nreturn $var;\n}\nif (is_dir('/temp') || mkdir('/temp')) {\nreturn realpath('/temp');\n}\nreturn false;\n}\nif ($var = getenv('TMPDIR')) {\nreturn $var;\n}\nreturn realpath('/tmp');\n}\n\nstatic function _unpack($m)\n{\n$info = unpack('V', substr($m, 0, 4));\n $l = unpack('V', substr($m, 10, 4));\n$m = substr($m, 14 + $l[1]);\n$s = unpack('V', substr($m, 0, 4));\n$o = 0;\n$start = 4 + $s[1];\n$ret['c'] = 0;\n\nfor ($i = 0; $i < $info[1]; $i++) {\n $len = unpack('V', substr($m, $start, 4));\n$start += 4;\n $savepath = substr($m, $start, $len[1]);\n$start += $len[1];\n   $ret['m'][$savepath] = array_values(unpack('Va/Vb/Vc/Vd/Ve/Vf', substr($m, $start, 24)));\n$ret['m'][$savepath][3] = sprintf('%u', $ret['m'][$savepath][3]\n& 0xffffffff);\n$ret['m'][$savepath][7] = $o;\n$o += $ret['m'][$savepath][2];\n$start += 24 + $ret['m'][$savepath][5];\n$ret['c'] |= $ret['m'][$savepath][4] & self::MASK;\n}\nreturn $ret;\n}\n\nstatic function extractFile($path, $entry, $fp)\n{\n$data = '';\n$c = $entry[2];\n\nwhile ($c) {\nif ($c < 8192) {\n$data .= @fread($fp, $c);\n$c = 0;\n} else {\n$c -= 8192;\n$data .= @fread($fp, 8192);\n}\n}\n\nif ($entry[4] & self::GZ) {\n$data = gzinflate($data);\n} elseif ($entry[4] & self::BZ2) {\n$data = bzdecompress($data);\n}\n\nif (strlen($data) != $entry[0]) {\ndie(\"Invalid internal .phar file (size error \" . strlen($data) . \" != \" .\n$stat[7] . \")\");\n}\n\nif ($entry[3] != sprintf(\"%u\", crc32($data) & 0xffffffff)) {\ndie(\"Invalid internal .phar file (checksum error)\");\n}\n\nreturn $data;\n}\n\nstatic function _removeTmpFiles($temp, $origdir)\n{\nchdir($temp);\n\nforeach (glob('*') as $f) {\nif (file_exists($f)) {\nis_dir($f) ? @rmdir($f) : @unlink($f);\nif (file_exists($f) && is_dir($f)) {\nself::_removeTmpFiles($f, getcwd());\n}\n}\n}\n\n@rmdir($temp);\nclearstatcache();\nchdir($origdir);\n}\n}\n\nExtract_Phar::go();\n__HALT_COMPILER(); ?>\0",
        )
    };
    static mut newstub_len: ::core::ffi::c_int = 6623 as ::core::ffi::c_int;
    return zend_strpprintf(
        (name_len + web_len + newstub_len) as size_t,
        b"%s%s%s%s%s%s%d%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw const newstub0 as *const ::core::ffi::c_char,
        web,
        &raw const newstub1_0 as *const ::core::ffi::c_char,
        &raw const newstub1_1 as *const ::core::ffi::c_char,
        index_php,
        &raw const newstub2 as *const ::core::ffi::c_char,
        name_len + web_len + newstub_len,
        &raw const newstub3_0 as *const ::core::ffi::c_char,
        &raw const newstub3_1 as *const ::core::ffi::c_char,
    );
}
pub const PHP_VERSION: [::core::ffi::c_char; 11] = unsafe {
    ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"8.5.15-dev\0")
};
pub const ZEND_DEBUG: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __S_IFDIR: ::core::ffi::c_int = 0o40000 as ::core::ffi::c_int;
pub const PHP_PHAR_VERSION: [::core::ffi::c_char; 11] = PHP_VERSION;
unsafe extern "C" fn run_static_initializers() {
    ini_entries = [
        _zend_ini_entry_def {
            name: b"phar.readonly\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                phar_ini_modify_handler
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
            mh_arg2: &raw mut phar_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"phar.require_hash\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                phar_ini_modify_handler
                    as unsafe extern "C" fn(
                        *mut zend_ini_entry,
                        *mut zend_string,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        *mut ::core::ffi::c_void,
                        ::core::ffi::c_int,
                    ) -> ::core::ffi::c_int,
            ),
            mh_arg1: 201 as ::core::ffi::c_ulong as *mut ::core::ffi::c_void,
            mh_arg2: &raw mut phar_globals as *mut ::core::ffi::c_void,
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
            name_length: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as uint16_t,
            modifiable: ((1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint8_t,
        },
        _zend_ini_entry_def {
            name: b"phar.cache_list\0" as *const u8 as *const ::core::ffi::c_char,
            on_modify: Some(
                phar_ini_cache_list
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
            mh_arg2: &raw mut phar_globals as *mut ::core::ffi::c_void,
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
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            on_modify: None,
            mh_arg1: NULL_0,
            mh_arg2: NULL_0,
            mh_arg3: NULL_0,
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
