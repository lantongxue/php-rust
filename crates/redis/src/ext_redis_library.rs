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
pub struct _zend_fiber {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct php_serialize_data {
    _private: [u8; 0],
}
extern "C" {
    fn strtod(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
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
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_type_error(format: *const ::core::ffi::c_char, ...);
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_ini_long(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> zend_long;
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn zend_zval_type_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    );
    fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        b: bool,
    );
    fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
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
    fn add_next_index_long(arg: *mut zval, n: zend_long) -> zend_result;
    fn add_next_index_null(arg: *mut zval) -> zend_result;
    fn add_next_index_bool(arg: *mut zval, b: bool) -> zend_result;
    fn add_next_index_double(arg: *mut zval, d: ::core::ffi::c_double) -> zend_result;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn add_next_index_stringl(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
        length: size_t,
    ) -> zend_result;
    fn zend_call_function(
        fci: *mut zend_fcall_info,
        fci_cache: *mut zend_fcall_info_cache,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_malloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_prepend_element(
        l: *mut zend_llist,
        element: *const ::core::ffi::c_void,
    );
    fn zend_llist_remove_tail(l: *mut zend_llist);
    fn zend_llist_count(l: *mut zend_llist) -> size_t;
    fn zend_llist_get_last_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn usleep(__useconds: __useconds_t) -> ::core::ffi::c_int;
    fn zend_string_concat2(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    static zend_empty_array: HashTable;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_update(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert_new(
        ht: *mut HashTable,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_del(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> zend_result;
    fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_array_to_list(source: *const HashTable) -> *mut HashTable;
    fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: size_t,
        idx: *mut zend_ulong,
    ) -> bool;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    fn convert_to_long(op: *mut zval);
    fn convert_to_double(op: *mut zval);
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_list_delete(res: *mut zend_resource) -> zend_result;
    fn zend_register_persistent_resource(
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn php_stream_context_alloc() -> *mut php_stream_context;
    fn php_stream_context_set_option(
        context: *mut php_stream_context,
        wrappername: *const ::core::ffi::c_char,
        optionname: *const ::core::ffi::c_char,
        optionvalue: *mut zval,
    );
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_seek(
        stream: *mut php_stream,
        offset: zend_off_t,
        whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _php_stream_set_option(
        stream: *mut php_stream,
        option: ::core::ffi::c_int,
        value: ::core::ffi::c_int,
        ptrparam: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn _php_stream_xport_create(
        name: *const ::core::ffi::c_char,
        namelen: size_t,
        options: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        timeout: *mut timeval,
        context: *mut php_stream_context,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> *mut php_stream;
    fn php_hash_fetch_ops(algo: *mut zend_string) -> *const php_hash_ops;
    fn php_var_serialize(
        buf: *mut smart_str,
        struc: *mut zval,
        data: *mut php_serialize_data_t,
    );
    fn php_var_unserialize(
        rval: *mut zval,
        p: *mut *const ::core::ffi::c_uchar,
        max: *const ::core::ffi::c_uchar,
        var_hash: *mut php_unserialize_data_t,
    ) -> ::core::ffi::c_int;
    fn php_var_serialize_init() -> php_serialize_data_t;
    fn php_var_serialize_destroy(d: php_serialize_data_t);
    fn php_var_unserialize_init() -> php_unserialize_data_t;
    fn php_var_unserialize_destroy(d: php_unserialize_data_t);
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn redis_initialize_backoff(
        self_0: *mut RedisBackoff,
        retry_interval: ::core::ffi::c_ulong,
    );
    fn redis_backoff_reset(self_0: *mut RedisBackoff);
    fn redis_backoff_compute(
        self_0: *mut RedisBackoff,
        retry_index: ::core::ffi::c_uint,
    ) -> zend_ulong;
    static mut redis_exception_ce: *mut zend_class_entry;
    static mut le_redis_pconnect: ::core::ffi::c_int;
    static mut redis_globals: zend_redis_globals;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn lzf_compress(
        in_data: *const ::core::ffi::c_void,
        in_len: ::core::ffi::c_uint,
        out_data: *mut ::core::ffi::c_void,
        out_len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_uint;
    fn lzf_decompress(
        in_data: *const ::core::ffi::c_void,
        in_len: ::core::ffi::c_uint,
        out_data: *mut ::core::ffi::c_void,
        out_len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_uint;
    fn LZ4_compress_default(
        src: *const ::core::ffi::c_char,
        dst: *mut ::core::ffi::c_char,
        srcSize: ::core::ffi::c_int,
        dstCapacity: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn LZ4_decompress_safe(
        src: *const ::core::ffi::c_char,
        dst: *mut ::core::ffi::c_char,
        compressedSize: ::core::ffi::c_int,
        dstCapacity: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn LZ4_compressBound(inputSize: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn ZSTD_compress(
        dst: *mut ::core::ffi::c_void,
        dstCapacity: size_t,
        src: *const ::core::ffi::c_void,
        srcSize: size_t,
        compressionLevel: ::core::ffi::c_int,
    ) -> size_t;
    fn ZSTD_decompress(
        dst: *mut ::core::ffi::c_void,
        dstCapacity: size_t,
        src: *const ::core::ffi::c_void,
        compressedSize: size_t,
    ) -> size_t;
    fn ZSTD_getFrameContentSize(
        src: *const ::core::ffi::c_void,
        srcSize: size_t,
    ) -> ::core::ffi::c_ulonglong;
    fn ZSTD_compressBound(srcSize: size_t) -> size_t;
    fn ZSTD_isError(code: size_t) -> ::core::ffi::c_uint;
    fn ZSTD_maxCLevel() -> ::core::ffi::c_int;
    fn LZ4_compress_HC(
        src: *const ::core::ffi::c_char,
        dst: *mut ::core::ffi::c_char,
        srcSize: ::core::ffi::c_int,
        dstCapacity: ::core::ffi::c_int,
        compressionLevel: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_throw_exception(
        exception_ce: *mut zend_class_entry,
        message: *const ::core::ffi::c_char,
        code: zend_long,
    ) -> *mut zend_object;
    fn zend_throw_exception_ex(
        exception_ce: *mut zend_class_entry,
        code: zend_long,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut zend_object;
    fn redis_cmd_create(
        redis_sock: *mut RedisSock,
        kw: *const ::core::ffi::c_char,
        kwlen: size_t,
    ) -> *mut RedisCmd;
    fn redis_cmd_free_ex(cmd: *mut RedisCmd, free_ctx: ::core::ffi::c_int);
    fn redis_cmd_cat_long(cmd: *mut RedisCmd, lval: zend_long);
    fn redis_cmd_str(cmd: *mut RedisCmd) -> *const ::core::ffi::c_char;
    fn redis_cmd_len(cmd: *mut RedisCmd) -> size_t;
    fn resp_str_cat_str(
        s: *mut smart_str,
        str: *const ::core::ffi::c_char,
        len: zend_ulong,
    );
    fn resp_str_cat_cmd(
        s: *mut smart_str,
        argc: zend_ulong,
        kw: *const ::core::ffi::c_char,
        len: size_t,
    );
    fn resp_str_cat_zstr(s: *mut smart_str, str: *mut zend_string);
    fn php_json_encode(
        buf: *mut smart_str,
        val: *mut zval,
        options: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_json_decode_ex(
        return_value: *mut zval,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
        options: zend_long,
        depth: zend_long,
    ) -> zend_result;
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
pub type __useconds_t = ::core::ffi::c_uint;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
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
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub type zend_llist_position = *mut zend_llist_element;
pub type socklen_t = __socklen_t;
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
// Hand-written bitfield accessors (round 525, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type zend_bool = bool;
pub type hash_spec_result = ::core::ffi::c_int;
pub const CONTEXT_VALIDATION_FAILURE: hash_spec_result = -2000;
pub const BYTE_OFFSET_POS_ERROR: hash_spec_result = -1000;
pub const WRONG_CONTEXT_SIZE: hash_spec_result = -999;
pub const HASH_SPEC_FAILURE: hash_spec_result = -1;
pub const HASH_SPEC_SUCCESS: hash_spec_result = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hashcontext_object {
    pub ops: *const php_hash_ops,
    pub context: *mut ::core::ffi::c_void,
    pub options: zend_long,
    pub key: *mut ::core::ffi::c_uchar,
    pub std: zend_object,
}
pub type php_hash_ops = _php_hash_ops;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_hash_ops {
    pub algo: *const ::core::ffi::c_char,
    pub hash_init: php_hash_init_func_t,
    pub hash_update: php_hash_update_func_t,
    pub hash_final: php_hash_final_func_t,
    pub hash_copy: php_hash_copy_func_t,
    pub hash_serialize: php_hash_serialize_func_t,
    pub hash_unserialize: php_hash_unserialize_func_t,
    pub serialize_spec: *const ::core::ffi::c_char,
    pub digest_size: size_t,
    pub block_size: size_t,
    pub context_size: size_t,
    pub is_crypto: [u8; 1],
    pub c2rust_padding: [u8; 7],
    pub context_align: size_t,
}
// Hand-written bitfield accessors (round 525, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl _php_hash_ops {
    pub fn is_crypto(&self) -> u32 {
        ((u8::from_le_bytes(self.is_crypto) >> 0) & 1) as u32
    }
    pub fn set_is_crypto(&mut self, value: u32) {
        let value = value as u8;
        let mut bits = u8::from_le_bytes(self.is_crypto);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_crypto = bits.to_le_bytes();
    }
}
pub type php_hash_unserialize_func_t = Option<
    unsafe extern "C" fn(
        *mut php_hashcontext_object,
        zend_long,
        *const zval,
    ) -> hash_spec_result,
>;
pub type php_hashcontext_object = _php_hashcontext_object;
pub type php_hash_serialize_func_t = Option<
    unsafe extern "C" fn(
        *const php_hashcontext_object,
        *mut zend_long,
        *mut zval,
    ) -> hash_spec_result,
>;
pub type php_hash_copy_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_result,
>;
pub type php_hash_final_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_uchar, *mut ::core::ffi::c_void) -> (),
>;
pub type php_hash_update_func_t = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> (),
>;
pub type php_hash_init_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut HashTable) -> (),
>;
pub type php_serialize_data_t = *mut php_serialize_data;
pub type php_unserialize_data_t = *mut php_unserialize_data;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisBackoff {
    pub algorithm: ::core::ffi::c_uint,
    pub base: zend_ulong,
    pub cap: zend_ulong,
    pub previous_backoff: zend_ulong,
}
pub type redis_sock_status = ::core::ffi::c_int;
pub const REDIS_SOCK_STATUS_READY: redis_sock_status = 3;
pub const REDIS_SOCK_STATUS_AUTHENTICATED: redis_sock_status = 2;
pub const REDIS_SOCK_STATUS_CONNECTED: redis_sock_status = 1;
pub const REDIS_SOCK_STATUS_DISCONNECTED: redis_sock_status = 0;
pub const REDIS_SOCK_STATUS_FAILED: redis_sock_status = -1;
pub type _REDIS_REPLY_TYPE = ::core::ffi::c_int;
pub const TYPE_MULTIBULK: _REDIS_REPLY_TYPE = 42;
pub const TYPE_BULK: _REDIS_REPLY_TYPE = 36;
pub const TYPE_ERR: _REDIS_REPLY_TYPE = 45;
pub const TYPE_INT: _REDIS_REPLY_TYPE = 58;
pub const TYPE_LINE: _REDIS_REPLY_TYPE = 43;
pub const TYPE_EOF: _REDIS_REPLY_TYPE = -1;
pub type REDIS_REPLY_TYPE = _REDIS_REPLY_TYPE;
pub type _REDIS_SCAN_TYPE = ::core::ffi::c_uint;
pub const TYPE_ZSCAN: _REDIS_SCAN_TYPE = 3;
pub const TYPE_HSCAN: _REDIS_SCAN_TYPE = 2;
pub const TYPE_SSCAN: _REDIS_SCAN_TYPE = 1;
pub const TYPE_SCAN: _REDIS_SCAN_TYPE = 0;
pub type REDIS_SCAN_TYPE = _REDIS_SCAN_TYPE;
pub type redis_serializer = ::core::ffi::c_uint;
pub const REDIS_SERIALIZER_PHPSER: redis_serializer = 5;
pub const REDIS_SERIALIZER_JSON: redis_serializer = 4;
pub const REDIS_SERIALIZER_MSGPACK: redis_serializer = 3;
pub const REDIS_SERIALIZER_IGBINARY: redis_serializer = 2;
pub const REDIS_SERIALIZER_PHP: redis_serializer = 1;
pub const REDIS_SERIALIZER_NONE: redis_serializer = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisHello {
    pub server: *mut zend_string,
    pub version: *mut zend_string,
}
pub type RedisSockType = ::core::ffi::c_uint;
pub const REDIS_SOCK_SESSION: RedisSockType = 4;
pub const REDIS_SOCK_SENTINEL: RedisSockType = 3;
pub const REDIS_SOCK_CLUSTER: RedisSockType = 2;
pub const REDIS_SOCK_ARRAY: RedisSockType = 1;
pub const REDIS_SOCK_STANDALONE: RedisSockType = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisSock {
    pub type_0: RedisSockType,
    pub stream: *mut php_stream,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_int,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub context: *mut HashTable,
    pub timeout: ::core::ffi::c_double,
    pub read_timeout: ::core::ffi::c_double,
    pub retry_interval: ::core::ffi::c_long,
    pub max_retries: ::core::ffi::c_int,
    pub backoff: RedisBackoff,
    pub status: redis_sock_status,
    pub persistent: zend_bool,
    pub watching: zend_bool,
    pub persistent_id: *mut zend_string,
    pub subs: [*mut HashTable; 3],
    pub serializer: redis_serializer,
    pub pack_ignore_numbers: zend_bool,
    pub compression: ::core::ffi::c_int,
    pub compression_level: ::core::ffi::c_int,
    pub dbNumber: ::core::ffi::c_long,
    pub prefix: *mut zend_string,
    pub hello: RedisHello,
    pub mode: ::core::ffi::c_short,
    pub reply_callback: *mut fold_item,
    pub reply_callback_count: size_t,
    pub reply_callback_capacity: size_t,
    pub pipeline_cmd: smart_string,
    pub err: *mut zend_string,
    pub scan: ::core::ffi::c_int,
    pub readonly: zend_bool,
    pub reply_literal: zend_bool,
    pub null_mbulk_as_null: zend_bool,
    pub tcp_keepalive: zend_bool,
    pub txBytes: size_t,
    pub rxBytes: size_t,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fold_item {
    pub fun: FailableResultCallback,
    pub ctx: RedisCmdCtx,
    pub flags: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisCmdCtx {
    pub c2rust_unnamed: C2RustUnnamed_15,
    pub dtor: Option<RedisCmdCtxDtor>,
}
pub type RedisCmdCtxDtor = unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub ptr: *mut ::core::ffi::c_void,
    pub mode: RedisCtxMode,
}
pub type RedisCtxMode = ::core::ffi::c_uint;
pub const REDIS_CTX_HELLO_VERSION: RedisCtxMode = 23;
pub const REDIS_CTX_HELLO_SERVER: RedisCtxMode = 22;
pub const REDIS_CTX_DECODE_JSON: RedisCtxMode = 21;
pub const REDIS_CTX_XAUTOCLAIM: RedisCtxMode = 20;
pub const REDIS_CTX_INCR: RedisCtxMode = 19;
pub const REDIS_CTX_WITHVALUES: RedisCtxMode = 18;
pub const REDIS_CTX_WITHSCORES: RedisCtxMode = 17;
pub const REDIS_CTX_COUNT: RedisCtxMode = 16;
pub const REDIS_CTX_FUNCTION: RedisCtxMode = 15;
pub const REDIS_CTX_COMMAND_INFO: RedisCtxMode = 14;
pub const REDIS_CTX_CLIENT_TRACKINGINFO: RedisCtxMode = 13;
pub const REDIS_CTX_CLIENT_LIST: RedisCtxMode = 12;
pub const REDIS_CTX_CLIENT_INFO: RedisCtxMode = 11;
pub const REDIS_CTX_ACL_LOG: RedisCtxMode = 10;
pub const REDIS_CTX_ACL_GETUSER: RedisCtxMode = 9;
pub const REDIS_CTX_VARIANT_STRINGS: RedisCtxMode = 8;
pub const REDIS_CTX_ZIPPED_INT: RedisCtxMode = 7;
pub const REDIS_CTX_ZIPPED_RAW: RedisCtxMode = 6;
pub const REDIS_CTX_MULTIBULK_RAW: RedisCtxMode = 5;
pub const REDIS_CTX_VARIANT: RedisCtxMode = 4;
pub const REDIS_CTX_LONG: RedisCtxMode = 3;
pub const REDIS_CTX_STRING: RedisCtxMode = 2;
pub const REDIS_CTX_BOOL: RedisCtxMode = 1;
pub const REDIS_CTX_DEFAULT: RedisCtxMode = 0;
pub type FailableResultCallback = Option<
    unsafe extern "C" fn(
        *mut zend_execute_data,
        *mut zval,
        *mut RedisSock,
        *mut zval,
        RedisCmdCtx,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ConnectionPool {
    pub list: zend_llist,
    pub nb_active: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_redis_globals {
    pub salt: [::core::ffi::c_char; 65],
}
pub type zend_redis_globals = _zend_redis_globals;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_16 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_16 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_16 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_16 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_16 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_16 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_16 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_16 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_16 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_16 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_16 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_16 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_16 = 92;
pub const IPPROTO_AH: C2RustUnnamed_16 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_16 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_16 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_16 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_16 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_16 = 33;
pub const IPPROTO_TP: C2RustUnnamed_16 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_16 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_16 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_16 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_16 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_16 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_16 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_16 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_16 = 1;
pub const IPPROTO_IP: C2RustUnnamed_16 = 0;
pub type php_socket_t = ::core::ffi::c_int;
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type php_pollfd = pollfd;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_netstream_data_t {
    pub socket: php_socket_t,
    pub is_blocked: bool,
    pub timeout_event: bool,
    pub timeout: timeval,
    pub ownsize: size_t,
}
pub type php_netstream_data_t = _php_netstream_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisCmd {
    pub redis_sock: *mut RedisSock,
    pub slot: ::core::ffi::c_short,
    pub s: smart_string,
    pub ctx: RedisCmdCtx,
    pub argc: uint32_t,
    pub head: *mut ::core::ffi::c_char,
}
pub type C2RustUnnamed_17 = ::core::ffi::c_uint;
pub const REDIS_GEOSEARCH_WITHHASH: C2RustUnnamed_17 = 4;
pub const REDIS_GEOSEARCH_WITHDIST: C2RustUnnamed_17 = 2;
pub const REDIS_GEOSEARCH_WITHCOORD: C2RustUnnamed_17 = 1;
pub type SuccessCallback = Option<unsafe extern "C" fn(*mut RedisSock) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct subscribeCallback {
    pub fci: zend_fcall_info,
    pub fci_cache: zend_fcall_info_cache,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct subscribeContext {
    pub kw: *const ::core::ffi::c_char,
    pub argc: ::core::ffi::c_int,
    pub cb: subscribeCallback,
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
#[inline]
unsafe extern "C" fn atoll(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_longlong {
    return strtoll(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn atof(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    return strtod(__nptr, NULL as *mut *mut ::core::ffi::c_char);
}
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const INT64_MAX: i64 = i64::MAX;
pub const SIZE_MAX: usize = usize::MAX;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
unsafe extern "C" fn zend_gc_try_addref(mut p: *mut zend_refcounted_h) {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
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
#[inline(always)]
unsafe extern "C" fn add_next_index_zval(
    mut arg: *mut zval,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_next_index_insert(
            (*arg).value.arr as *mut HashTable,
            value as *mut zval,
        )
        .is_null()
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_llist_get_last(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_last_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
}
pub const ZSTR_MAX_OVERHEAD: size_t = (24 as size_t)
    .wrapping_add(1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
pub const ZSTR_MAX_LEN: size_t = (SIZE_MAX as size_t).wrapping_sub(ZSTR_MAX_OVERHEAD);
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
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_safe_alloc(
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_safe_falloc(n, m, l, persistent, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_string_finit(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = zend_string_safe_falloc(
        len,
        1 as size_t,
        0 as size_t,
        persistent,
        fallible,
    );
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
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
unsafe extern "C" fn zend_string_finit_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut fallible: bool,
) -> *mut zend_string {
    if len > 1 as size_t {
        return zend_string_finit(str, len, 0 as ::core::ffi::c_int != 0, fallible)
    } else if php_zend_type_core::value_is_zero(len) {
        return zend_empty_string
    } else {
        return zend_one_char_string[*str as zend_uchar as usize]
    };
}
#[inline(always)]
unsafe extern "C" fn zend_string_init_fast(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zend_string {
    return zend_string_finit_fast(str, len, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_hash_str_exists(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> bool {
    return !zend_hash_str_find(ht, str, len).is_null();
}
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn _zend_handle_numeric_str(
    mut key: *const ::core::ffi::c_char,
    mut length: size_t,
    mut idx: *mut zend_ulong,
) -> bool {
    let mut tmp: *const ::core::ffi::c_char = key;
    if (*tmp as ::core::ffi::c_int > '9' as i32) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int != 0
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return 0 as ::core::ffi::c_int != 0;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32
            || (*tmp as ::core::ffi::c_int) < '0' as i32
        {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    return _zend_handle_numeric_str_ex(key, length, idx);
}
#[inline(always)]
unsafe extern "C" fn zend_symtable_update(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut zval,
) -> *mut zval {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        return zend_hash_index_update(ht, idx, pData)
    } else {
        return zend_hash_update(ht, key, pData)
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_update_ptr(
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
    zv = zend_hash_update(ht, key, &raw mut tmp);
    return (*zv).value.ptr;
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
unsafe extern "C" fn zend_hash_update_mem(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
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
    memcpy(p, pData, size);
    return zend_hash_update_ptr(ht, key, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_update_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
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
    memcpy(p, pData, size);
    return zend_hash_str_update_ptr(ht, str, len, p);
}
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_1 };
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
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zval_get_long(mut op: *const zval) -> zend_long {
    return if (zval_get_type(op) as ::core::ffi::c_int == 4 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.lval
    } else {
        zval_get_long_func(op, php_zend_type_core::value_is_nonzero(false_0))
    };
}
#[inline(always)]
unsafe extern "C" fn zval_get_double(mut op: *const zval) -> ::core::ffi::c_double {
    return if (zval_get_type(op) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    };
}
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
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_PERSISTENT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_FREE_CLOSE_PERSISTENT: ::core::ffi::c_int = PHP_STREAM_FREE_CLOSE
    | PHP_STREAM_FREE_PERSISTENT;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PHP_STREAM_CAST_INTERNAL: ::core::ffi::c_int = 0x20000000
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_hash_bin2hex(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: *const ::core::ffi::c_uchar,
    mut in_len: size_t,
) {
    static mut hexits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<
            [u8; 17],
            [::core::ffi::c_char; 17],
        >(*b"0123456789abcdef\0")
    };
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < in_len {
        *out.offset(i.wrapping_mul(2 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
            as usize];
        *out.offset(i.wrapping_mul(2 as size_t).wrapping_add(1 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            as usize];
        i = i.wrapping_add(1);
    }
}
#[inline(always)]
unsafe extern "C" fn redis_concat_length(mut len1: size_t, mut len2: size_t) -> size_t {
    if len1 > ZSTR_MAX_LEN || len2 > ZSTR_MAX_LEN.wrapping_sub(len1) {
        zend_error_noreturn(
            E_ERROR,
            b"Prefixing overflows the maximum allowed key length\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return len1.wrapping_add(len2);
}
#[inline(always)]
unsafe extern "C" fn redis_string_concat2(
    mut str1: *const ::core::ffi::c_char,
    mut len1: size_t,
    mut str2: *const ::core::ffi::c_char,
    mut len2: size_t,
) -> *mut zend_string {
    redis_concat_length(len1, len2);
    return zend_string_concat2(str1, len1, str2, len2) as *mut zend_string;
}
#[inline(always)]
unsafe extern "C" fn redis_hash_fetch_ops(
    mut zstr: *mut zend_string,
) -> *const php_hash_ops {
    return php_hash_fetch_ops(zstr);
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 18409218832425451299;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 18409218832425451299;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        18409218832425451299 => {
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
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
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
    if (if 0 != 0 { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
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
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(
    mut dest: *mut smart_str,
    mut num: zend_long,
) {
    smart_str_append_long_ex(dest, num, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn smart_str_appendc(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
) {
    smart_str_appendc_ex(dest, ch, php_zend_type_core::value_is_nonzero(false_0));
}
#[inline(always)]
unsafe extern "C" fn smart_string_free_ex(
    mut str: *mut smart_string,
    mut persistent: bool,
) {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*str).c as *mut ::core::ffi::c_void);
        } else {
            _efree((*str).c as *mut ::core::ffi::c_void);
        };
        (*str).c = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*str).len = 0 as size_t;
    (*str).a = (*str).len;
}
pub const _NL: [::core::ffi::c_char; 3] = unsafe {
    ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"\r\n\0")
};
pub const REDIS_NOT_FOUND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_STRING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REDIS_SET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REDIS_LIST: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const REDIS_ZSET: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const REDIS_HASH: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const REDIS_STREAM: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const REDIS_VECTORSET: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const REDIS_SUBSCRIBE_IDX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_PSUBSCRIBE_IDX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REDIS_SSUBSCRIBE_IDX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REDIS_SUBS_BUCKETS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_LZF: ::core::ffi::c_int = 1;
pub const REDIS_COMPRESSION_ZSTD: ::core::ffi::c_int = 2;
pub const REDIS_COMPRESSION_LZ4: ::core::ffi::c_int = 3;
pub const REDIS_BACKOFF_ALGORITHMS: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ATOMIC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MULTI: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn redis_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    return strncmp(s1, s2, n);
}
#[inline(always)]
unsafe extern "C" fn redis_sock_is_atomic(
    mut redis_sock: *const RedisSock,
) -> zend_bool {
    return (*redis_sock).mode as ::core::ffi::c_int == ATOMIC;
}
#[inline(always)]
unsafe extern "C" fn redis_cmd_ctx_free(mut ctx: RedisCmdCtx) {
    if ctx.dtor.is_some() {
        ctx.dtor.expect("non-null function pointer")(ctx.c2rust_unnamed.ptr);
    }
}
pub const REDIS_LZ4_HDR_SIZE: usize = (::core::mem::size_of::<uint8_t>() as usize)
    .wrapping_add(::core::mem::size_of::<::core::ffi::c_int>() as usize);
pub const REDIS_LZ4_MAX_CLEVEL: ::core::ffi::c_int = LZ4HC_CLEVEL_MAX;
pub const UNSERIALIZE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UNSERIALIZE_KEYS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const UNSERIALIZE_VALS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const UNSERIALIZE_ALL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const SCORE_DECODE_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SCORE_DECODE_INT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SCORE_DECODE_DOUBLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REDIS_CALLBACKS_INIT_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const REDIS_CALLBACKS_MAX_DOUBLE: ::core::ffi::c_int = 32768 as ::core::ffi::c_int;
pub const REDIS_CALLBACKS_ADD_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
#[no_mangle]
pub static mut redis_empty_ctx: RedisCmdCtx = RedisCmdCtx {
    c2rust_unnamed: C2RustUnnamed_15 {
        ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
    dtor: None,
};
unsafe extern "C" fn redis_sock_get_connection_pool(
    mut redis_sock: *const RedisSock,
) -> *mut ConnectionPool {
    let mut pool: *mut ConnectionPool = ::core::ptr::null_mut::<ConnectionPool>();
    let mut le: *const zend_resource = ::core::ptr::null::<zend_resource>();
    let mut persistent_id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    persistent_id = redis_pool_spprintf(
        redis_sock,
        zend_ini_string(
            b"redis.pconnect.pool_pattern\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ),
    );
    le = zend_hash_find_ptr(
        &raw mut executor_globals.persistent_list,
        persistent_id as *mut zend_string,
    ) as *const zend_resource;
    if php_zend_type_core::ptr_is_present(le.is_null()) {
        zend_string_release(persistent_id as *mut zend_string);
        return (*le).ptr as *mut ConnectionPool;
    }
    pool = (if 1 as ::core::ffi::c_int != 0 {
        __zend_calloc(1 as size_t, ::core::mem::size_of::<ConnectionPool>() as size_t)
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<ConnectionPool>() as size_t)
    }) as *mut ConnectionPool;
    zend_llist_init(
        &raw mut (*pool).list,
        ::core::mem::size_of::<*mut php_stream>() as size_t,
        None,
        1 as ::core::ffi::c_uchar,
    );
    zend_register_persistent_resource(
        &raw mut (*persistent_id).val as *mut ::core::ffi::c_char,
        (*persistent_id).len,
        pool as *mut ::core::ffi::c_void,
        le_redis_pconnect,
    );
    zend_string_release(persistent_id as *mut zend_string);
    return pool;
}
unsafe extern "C" fn redis_sock_response_ok(
    mut redis_sock: *mut RedisSock,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut len: size_t = 0;
    if (redis_sock_gets(
        redis_sock,
        buf,
        buf_size - 1 as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    if (redis_strncmp(
        buf,
        b"+OK\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) != 0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if *buf.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '-' as i32
        {
            redis_sock_set_err(
                redis_sock,
                buf.offset(1 as ::core::ffi::c_int as isize),
                len.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_select_db(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let mut response: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    cmd = redis_cmd_create(
        redis_sock,
        b"SELECT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_long(cmd, (*redis_sock).dbNumber as zend_long);
    if redis_sock_write(redis_sock, redis_cmd_str(cmd), redis_cmd_len(cmd))
        < 0 as ::core::ffi::c_int
    {
        redis_cmd_free(cmd);
        return -(1 as ::core::ffi::c_int);
    }
    redis_cmd_free(cmd);
    if redis_sock_response_ok(
        redis_sock,
        &raw mut response as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
    ) == 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_sock_append_auth(
    mut redis_sock: *const RedisSock,
    mut str: *mut smart_str,
) -> ::core::ffi::c_int {
    let mut argc: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent((*redis_sock).pass.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    argc = php_zend_type_core::ptr_is_present((*redis_sock).user.is_null()) as ::core::ffi::c_int
        + php_zend_type_core::ptr_is_present((*redis_sock).pass.is_null()) as ::core::ffi::c_int;
    resp_str_cat_cmd(
        str,
        argc as zend_ulong,
        b"AUTH\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if php_zend_type_core::ptr_is_present((*redis_sock).user.is_null()) {
        resp_str_cat_zstr(str, (*redis_sock).user);
    }
    resp_str_cat_zstr(str, (*redis_sock).pass);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_auth(
    mut redis_sock: *mut RedisSock,
    mut user: *mut zend_string,
    mut pass: *mut zend_string,
) {
    redis_sock_free_auth(redis_sock);
    (*redis_sock).user = (if php_zend_type_core::ptr_is_present(user.is_null()) {
        zend_string_copy(user as *mut zend_string)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    }) as *mut zend_string;
    (*redis_sock).pass = (if php_zend_type_core::ptr_is_present(pass.is_null()) {
        zend_string_copy(pass as *mut zend_string)
    } else {
        ::core::ptr::null_mut::<zend_string>()
    }) as *mut zend_string;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_auth_zval(
    mut redis_sock: *mut RedisSock,
    mut zv: *mut zval,
) {
    let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if redis_extract_auth_info(zv, &raw mut user, &raw mut pass)
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    redis_sock_set_auth(redis_sock, user, pass);
    if php_zend_type_core::ptr_is_present(user.is_null()) {
        zend_string_release(user as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(pass.is_null()) {
        zend_string_release(pass as *mut zend_string);
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_free_auth(mut redis_sock: *mut RedisSock) {
    if php_zend_type_core::ptr_is_present((*redis_sock).user.is_null()) {
        zend_string_release((*redis_sock).user as *mut zend_string);
        (*redis_sock).user = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present((*redis_sock).pass.is_null()) {
        zend_string_release((*redis_sock).pass as *mut zend_string);
        (*redis_sock).pass = ::core::ptr::null_mut::<zend_string>();
    }
}
#[inline]
unsafe extern "C" fn redis_array_release(mut ht: *mut HashTable) {
    zend_array_release(ht as *mut zend_array);
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_free_context(mut redis_sock: *mut RedisSock) {
    if php_zend_type_core::ptr_is_absent((*redis_sock).context.is_null()) {
        return;
    }
    redis_array_release((*redis_sock).context);
    (*redis_sock).context = ::core::ptr::null_mut::<HashTable>();
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_auth_cmd(
    mut redis_sock: *const RedisSock,
) -> *mut zend_string {
    let mut cmd: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    if redis_sock_append_auth(redis_sock, &raw mut cmd) == 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<zend_string>();
    }
    return cmd.s;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_auth(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let mut cmd: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    cmd = redis_sock_auth_cmd(redis_sock);
    if php_zend_type_core::ptr_is_absent(cmd.is_null()) {
        return SUCCESS as ::core::ffi::c_int;
    }
    if redis_sock_write(
        redis_sock,
        &raw mut (*cmd).val as *mut ::core::ffi::c_char,
        (*cmd).len,
    ) < 0 as ::core::ffi::c_int
    {
        zend_string_release(cmd as *mut zend_string);
        return FAILURE as ::core::ffi::c_int;
    }
    zend_string_release(cmd as *mut zend_string);
    if redis_sock_response_ok(
        redis_sock,
        &raw mut inbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
    ) == 0
    {
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn redis_sock_errcmp(
    mut redis_sock: *const RedisSock,
    mut err: *const ::core::ffi::c_char,
    mut errlen: size_t,
) -> zend_bool {
    return (*(*redis_sock).err).len >= errlen
        && memcmp(
            &raw mut (*(*redis_sock).err).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            err as *const ::core::ffi::c_void,
            errlen,
        ) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_error_throw(mut redis_sock: *const RedisSock) {
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) || php_zend_type_core::ptr_is_absent((*redis_sock).err.is_null()) {
        return;
    }
    if redis_sock_errcmp(
        redis_sock,
        b"ERR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        && !redis_sock_errcmp(
            redis_sock,
            b"ERR AUTH\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
    {
        return;
    }
    if !redis_sock_errcmp(
        redis_sock,
        b"NOSCRIPT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
    )
        && !redis_sock_errcmp(
            redis_sock,
            b"NOQUORUM\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && !redis_sock_errcmp(
            redis_sock,
            b"NOGOODSLAVE\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && !redis_sock_errcmp(
            redis_sock,
            b"WRONGTYPE\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && !redis_sock_errcmp(
            redis_sock,
            b"BUSYGROUP\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
        && !redis_sock_errcmp(
            redis_sock,
            b"NOGROUP\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        )
    {
        zend_throw_exception(
            redis_exception_ce,
            &raw mut (*(*redis_sock).err).val as *mut ::core::ffi::c_char,
            0 as zend_long,
        );
    }
}
unsafe extern "C" fn read_mbulk_header(
    mut redis_sock: *mut RedisSock,
    mut nelem: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut line: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut len: size_t = 0;
    if redis_sock_gets(
        redis_sock,
        &raw mut line as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    if *(&raw mut line as *mut ::core::ffi::c_char) as ::core::ffi::c_int
        != TYPE_MULTIBULK as ::core::ffi::c_int
    {
        if *(&raw mut line as *mut ::core::ffi::c_char) as ::core::ffi::c_int
            == TYPE_ERR as ::core::ffi::c_int
        {
            redis_sock_set_err(
                redis_sock,
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                len.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
            );
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n: ::core::ffi::c_longlong = 0;
    *__errno_location() = 0 as ::core::ffi::c_int;
    n = strtoll(
        (&raw mut line as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize),
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    );
    if endptr
        == (&raw mut line as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize) || *__errno_location() == ERANGE
        || n < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        || n > INT_MAX as ::core::ffi::c_longlong
    {
        return FAILURE as ::core::ffi::c_int;
    }
    *nelem = n as ::core::ffi::c_int;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_check_eof(
    mut redis_sock: *mut RedisSock,
    mut no_retry: zend_bool,
    mut no_throw: zend_bool,
) -> ::core::ffi::c_int {
    let mut retry_index: ::core::ffi::c_uint = 0;
    let mut errmsg: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) || php_zend_type_core::ptr_is_absent((*redis_sock).stream.is_null())
        || (*redis_sock).status as ::core::ffi::c_int
            == REDIS_SOCK_STATUS_FAILED as ::core::ffi::c_int
    {
        if !no_throw {
            zend_throw_exception(
                redis_exception_ce,
                b"Connection closed\0" as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
        }
        return -(1 as ::core::ffi::c_int);
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    if _php_stream_eof((*redis_sock).stream) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int
    } else if (*redis_sock).mode as ::core::ffi::c_int == MULTI
        || php_zend_type_core::value_is_nonzero((*redis_sock).watching as ::core::ffi::c_int)
    {
        errmsg = b"Connection lost and socket is in MULTI/watching mode\0" as *const u8
            as *const ::core::ffi::c_char;
    } else {
        errmsg = b"Connection lost\0" as *const u8 as *const ::core::ffi::c_char;
        redis_backoff_reset(&raw mut (*redis_sock).backoff);
        retry_index = 0 as ::core::ffi::c_uint;
        while !no_retry && retry_index < (*redis_sock).max_retries as ::core::ffi::c_uint
        {
            if php_zend_type_core::ptr_is_present((*redis_sock).stream.is_null()) {
                redis_sock_disconnect(
                    redis_sock,
                    1 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                );
            }
            let delay: zend_ulong = redis_backoff_compute(
                &raw mut (*redis_sock).backoff,
                retry_index,
            ) as zend_ulong;
            if php_zend_type_core::value_is_nonzero(delay) {
                usleep(delay as __useconds_t);
            }
            if redis_sock_connect(redis_sock) == 0 as ::core::ffi::c_int {
                *__errno_location() = 0 as ::core::ffi::c_int;
                if _php_stream_eof((*redis_sock).stream) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {
                    if redis_sock_auth(redis_sock) != SUCCESS as ::core::ffi::c_int {
                        errmsg = b"AUTH failed while reconnecting\0" as *const u8
                            as *const ::core::ffi::c_char;
                        break;
                    } else {
                        (*redis_sock).status = REDIS_SOCK_STATUS_AUTHENTICATED;
                        if php_zend_type_core::value_is_nonzero((*redis_sock).dbNumber)
                            && redis_select_db(redis_sock) != 0 as ::core::ffi::c_int
                        {
                            errmsg = b"SELECT failed while reconnecting\0" as *const u8
                                as *const ::core::ffi::c_char;
                            break;
                        } else {
                            (*redis_sock).status = REDIS_SOCK_STATUS_READY;
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            retry_index = retry_index.wrapping_add(1);
        }
    }
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    (*redis_sock).status = REDIS_SOCK_STATUS_FAILED;
    if !no_throw {
        zend_throw_exception(redis_exception_ce, errmsg, 0 as zend_long);
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_read_scan_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut type_0: REDIS_SCAN_TYPE,
    mut cursor: *mut uint64_t,
) -> ::core::ffi::c_int {
    let mut reply_type: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut err: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut p_iter: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let ctx: RedisCmdCtx = RedisCmdCtx {
        c2rust_unnamed: C2RustUnnamed_15 {
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        },
        dtor: None,
    };
    let mut reply_info: ::core::ffi::c_longlong = 0;
    let mut errlen: size_t = 0;
    if redis_read_reply_type(redis_sock, &raw mut reply_type, &raw mut reply_info)
        < 0 as ::core::ffi::c_int
        || reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || reply_info != 2 as ::core::ffi::c_longlong
    {
        if reply_type as ::core::ffi::c_int == TYPE_ERR as ::core::ffi::c_int {
            if redis_sock_gets(
                redis_sock,
                &raw mut err as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>()
                    as ::core::ffi::c_int,
                &raw mut errlen,
            ) == 0 as ::core::ffi::c_int
            {
                redis_sock_set_err(
                    redis_sock,
                    &raw mut err as *mut ::core::ffi::c_char,
                    errlen as ::core::ffi::c_int,
                );
            }
        }
        return -(1 as ::core::ffi::c_int);
    }
    if redis_read_reply_type(redis_sock, &raw mut reply_type, &raw mut reply_info)
        < 0 as ::core::ffi::c_int
        || reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    p_iter = redis_sock_read_bulk_reply(redis_sock, reply_info as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(p_iter.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    *cursor = strtoull(
        p_iter,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as uint64_t;
    _efree(p_iter as *mut ::core::ffi::c_void);
    match type_0 as ::core::ffi::c_uint {
        0 => {
            return redis_mbulk_reply_raw(
                execute_data,
                return_value,
                redis_sock,
                ::core::ptr::null_mut::<zval>(),
                ctx,
            );
        }
        1 => {
            return redis_sock_read_multibulk_reply(
                execute_data,
                return_value,
                redis_sock,
                ::core::ptr::null_mut::<zval>(),
                ctx,
            );
        }
        3 => {
            return redis_mbulk_reply_zipped_keys_dbl(
                execute_data,
                return_value,
                redis_sock,
                ::core::ptr::null_mut::<zval>(),
                ctx,
            );
        }
        2 => {
            return redis_mbulk_reply_zipped_vals(
                execute_data,
                return_value,
                redis_sock,
                ::core::ptr::null_mut::<zval>(),
                ctx,
            );
        }
        _ => return -(1 as ::core::ffi::c_int),
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_pubsub_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        3 => {
            return redis_long_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        4 => {
            return redis_read_variant_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        7 => {
            return redis_mbulk_reply_zipped_keys_int(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn ht_free_subs(mut data: *mut zval) {
    _efree((*data).value.ptr);
}
#[no_mangle]
pub unsafe extern "C" fn redis_subscribe_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut subs: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut cb: *mut subscribeCallback = ::core::ptr::null_mut::<subscribeCallback>();
    let mut sctx: *mut subscribeContext = ctx.c2rust_unnamed.ptr
        as *mut subscribeContext;
    let mut z_tmp: *const zval = ::core::ptr::null::<zval>();
    let mut object: *const zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut z_resp: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    subs = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(
        subs,
        0 as uint32_t,
        Some(ht_free_subs as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    loop {
        let fresh4 = (*sctx).argc;
        (*sctx).argc = (*sctx).argc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh4)) {
            current_block = 17860125682698302841;
            break;
        }
        z_resp.u1.type_info = IS_NULL as uint32_t;
        if redis_sock_read_multibulk_reply_zval(redis_sock, &raw mut z_resp).is_null() {
            current_block = 14810598549193549892;
            break;
        }
        z_tmp = zend_hash_index_find(z_resp.value.arr, 0 as zend_ulong);
        if php_zend_type_core::ptr_is_absent(z_tmp.is_null()) || zval_get_type(z_tmp) as ::core::ffi::c_int != IS_STRING {
            current_block = 14810598549193549892;
            break;
        }
        if strcasecmp(
            &raw mut (*(*z_tmp).value.str_0).val as *mut ::core::ffi::c_char,
            (*sctx).kw,
        ) != 0 as ::core::ffi::c_int
        {
            current_block = 14810598549193549892;
            break;
        }
        z_tmp = zend_hash_index_find(z_resp.value.arr, 1 as zend_ulong);
        if php_zend_type_core::ptr_is_absent(z_tmp.is_null()) || zval_get_type(z_tmp) as ::core::ffi::c_int != IS_STRING {
            current_block = 14810598549193549892;
            break;
        }
        zend_hash_str_update_mem(
            subs,
            &raw mut (*(*z_tmp).value.str_0).val as *mut ::core::ffi::c_char,
            (*(*z_tmp).value.str_0).len,
            &raw mut (*sctx).cb as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<subscribeCallback>() as size_t,
        );
        zval_ptr_dtor_nogc(&raw mut z_resp);
    }
    match current_block {
        14810598549193549892 => {
            zend_hash_destroy(subs);
            _efree(subs as *mut ::core::ffi::c_void);
        }
        _ => {
            if strcasecmp(
                (*sctx).kw,
                b"ssubscribe\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                i = REDIS_SSUBSCRIBE_IDX;
            } else if strcasecmp(
                (*sctx).kw,
                b"psubscribe\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                i = REDIS_PSUBSCRIBE_IDX;
            } else {
                i = REDIS_SUBSCRIBE_IDX;
            }
            if !(*redis_sock).subs[i as usize].is_null() {
                let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut __ht: *const HashTable = subs;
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
                    if !((zval_get_type(_z) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0)
                    {
                        zkey = __key;
                        cb = (*_z).value.ptr as *mut subscribeCallback;
                        zend_hash_update_mem(
                            (*redis_sock).subs[i as usize],
                            zkey as *mut zend_string,
                            cb as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<subscribeCallback>() as size_t,
                        );
                    }
                    _count = _count.wrapping_sub(1);
                }
                zend_hash_destroy(subs);
                _efree(subs as *mut ::core::ffi::c_void);
                (*return_value).u1.type_info = IS_TRUE as uint32_t;
                return SUCCESS as ::core::ffi::c_int;
            }
            (*redis_sock).subs[i as usize] = subs;
            loop {
                if (*redis_sock).subs[i as usize].is_null() {
                    current_block = 18383263831861166299;
                    break;
                }
                let mut z_ret: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut z_args: [zval; 4] = [_zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                }; 4];
                let mut z_type: *const zval = ::core::ptr::null::<zval>();
                let mut z_chan: *const zval = ::core::ptr::null::<zval>();
                let mut z_pat: *const zval = ::core::ptr::null::<zval>();
                let mut z_data: *const zval = ::core::ptr::null::<zval>();
                let mut tab_idx: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                let mut is_pmsg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut ht_tab: *const HashTable = ::core::ptr::null::<HashTable>();
                let mut zs: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                z_resp.u1.type_info = IS_NULL as uint32_t;
                if redis_sock_read_multibulk_reply_zval(redis_sock, &raw mut z_resp)
                    .is_null()
                {
                    current_block = 216753099925535423;
                    break;
                }
                ht_tab = z_resp.value.arr;
                z_type = zend_hash_index_find(ht_tab, 0 as zend_ulong);
                if php_zend_type_core::ptr_is_absent(z_type.is_null())
                    || zval_get_type(z_type) as ::core::ffi::c_int != IS_STRING
                {
                    current_block = 216753099925535423;
                    break;
                }
                if (*(*z_type).value.str_0).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*(*z_type).value.str_0).val
                            as *mut ::core::ffi::c_char,
                        (*(*z_type).value.str_0).len,
                        b"message\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                    || (*(*z_type).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*z_type).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*z_type).value.str_0).len,
                            b"pmessage\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                    || (*(*z_type).value.str_0).len
                        == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize)
                        && zend_binary_strcasecmp(
                            &raw mut (*(*z_type).value.str_0).val
                                as *mut ::core::ffi::c_char,
                            (*(*z_type).value.str_0).len,
                            b"smessage\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 9]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0
                {
                    is_pmsg = (*(&raw mut (*(*z_type).value.str_0).val
                        as *mut ::core::ffi::c_char) as ::core::ffi::c_int == 'p' as i32)
                        as ::core::ffi::c_int;
                    if php_zend_type_core::value_is_nonzero(is_pmsg) {
                        let fresh5 = tab_idx;
                        tab_idx = tab_idx + 1;
                        z_pat = zend_hash_index_find(ht_tab, fresh5 as zend_ulong);
                        if php_zend_type_core::ptr_is_absent(z_pat.is_null())
                            || zval_get_type(z_pat) as ::core::ffi::c_int != IS_STRING
                        {
                            current_block = 216753099925535423;
                            break;
                        }
                    }
                    let fresh6 = tab_idx;
                    tab_idx = tab_idx + 1;
                    z_chan = zend_hash_index_find(ht_tab, fresh6 as zend_ulong);
                    if php_zend_type_core::ptr_is_absent(z_chan.is_null())
                        || zval_get_type(z_chan) as ::core::ffi::c_int != IS_STRING
                    {
                        current_block = 216753099925535423;
                        break;
                    }
                    let fresh7 = tab_idx;
                    tab_idx = tab_idx + 1;
                    z_data = zend_hash_index_find(ht_tab, fresh7 as zend_ulong);
                    if php_zend_type_core::ptr_is_absent(z_data.is_null()) {
                        current_block = 216753099925535423;
                        break;
                    }
                    zs = (if php_zend_type_core::ptr_is_present(z_pat.is_null()) {
                        (*z_pat).value.str_0
                    } else {
                        (*z_chan).value.str_0
                    }) as *mut zend_string;
                    cb = zend_hash_find_ptr(
                        (*redis_sock).subs[i as usize],
                        zs as *mut zend_string,
                    ) as *mut subscribeCallback;
                    if php_zend_type_core::ptr_is_absent(cb.is_null()) {
                        current_block = 216753099925535423;
                        break;
                    }
                    z_args[0 as ::core::ffi::c_int as usize] = *object;
                    if php_zend_type_core::value_is_nonzero(is_pmsg) {
                        z_args[1 as ::core::ffi::c_int as usize] = *z_pat;
                        z_args[2 as ::core::ffi::c_int as usize] = *z_chan;
                        z_args[3 as ::core::ffi::c_int as usize] = *z_data;
                    } else {
                        z_args[1 as ::core::ffi::c_int as usize] = *z_chan;
                        z_args[2 as ::core::ffi::c_int as usize] = *z_data;
                    }
                    (*cb).fci.param_count = tab_idx as uint32_t;
                    (*cb).fci.retval = &raw mut z_ret;
                    (*cb).fci.params = &raw mut z_args as *mut zval;
                    if zend_call_function(&raw mut (*cb).fci, &raw mut (*cb).fci_cache)
                        as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
                    {
                        current_block = 216753099925535423;
                        break;
                    }
                    zval_ptr_dtor(&raw mut z_ret);
                    zval_ptr_dtor_nogc(&raw mut z_resp);
                } else {
                    zval_ptr_dtor_nogc(&raw mut z_resp);
                }
            }
            match current_block {
                216753099925535423 => {}
                _ => {
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                    return SUCCESS as ::core::ffi::c_int;
                }
            }
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_resp);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_unsubscribe_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut sctx: *mut subscribeContext = ctx.c2rust_unnamed.ptr
        as *mut subscribeContext;
    let mut z_chan: *const zval = ::core::ptr::null::<zval>();
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_resp: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    if strcasecmp(
        (*sctx).kw,
        b"sunsubscribe\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        i = REDIS_SSUBSCRIBE_IDX;
    } else if strcasecmp(
        (*sctx).kw,
        b"punsubscribe\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        i = REDIS_PSUBSCRIBE_IDX;
    } else {
        i = REDIS_SUBSCRIBE_IDX;
    }
    if php_zend_type_core::value_is_zero((*sctx).argc) && !(*redis_sock).subs[i as usize].is_null() {
        (*sctx).argc = zend_hash_num_elements((*redis_sock).subs[i as usize])
            as ::core::ffi::c_int;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if (*sctx).argc as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array((*sctx).argc as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array((*sctx).argc as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    loop {
        let fresh8 = (*sctx).argc;
        (*sctx).argc = (*sctx).argc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh8)) {
            break;
        }
        z_resp.u1.type_info = IS_NULL as uint32_t;
        if redis_sock_read_multibulk_reply_zval(redis_sock, &raw mut z_resp).is_null()
            || {
                z_chan = zend_hash_index_find(z_resp.value.arr, 1 as zend_ulong);
                php_zend_type_core::ptr_is_absent(z_chan.is_null())
            } || zval_get_type(z_chan) as ::core::ffi::c_int != IS_STRING
        {
            zval_ptr_dtor_nogc(&raw mut z_resp);
            zval_ptr_dtor_nogc(&raw mut z_ret);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return FAILURE as ::core::ffi::c_int;
        }
        if (*redis_sock).subs[i as usize].is_null()
            || !zend_hash_str_exists(
                (*redis_sock).subs[i as usize],
                &raw mut (*(*z_chan).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*z_chan).value.str_0).len,
            )
        {
            add_assoc_bool_ex(
                &raw mut z_ret,
                &raw mut (*(*z_chan).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*z_chan).value.str_0).len,
                0 as ::core::ffi::c_int != 0,
            );
        } else {
            zend_hash_str_del(
                (*redis_sock).subs[i as usize],
                &raw mut (*(*z_chan).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*z_chan).value.str_0).len,
            );
            add_assoc_bool_ex(
                &raw mut z_ret,
                &raw mut (*(*z_chan).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*z_chan).value.str_0).len,
                1 as ::core::ffi::c_int != 0,
            );
        }
        zval_ptr_dtor_nogc(&raw mut z_resp);
    }
    if !(*redis_sock).subs[i as usize].is_null()
        && zend_hash_num_elements((*redis_sock).subs[i as usize]) == 0
    {
        zend_hash_destroy((*redis_sock).subs[i as usize]);
        _efree((*redis_sock).subs[i as usize] as *mut ::core::ffi::c_void);
        (*redis_sock).subs[i as usize] = ::core::ptr::null_mut::<HashTable>();
    }
    let mut __z_0: *mut zval = return_value;
    let mut __zv: *mut zval = &raw mut z_ret;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 0 as ::core::ffi::c_int != 0 && 1 as ::core::ffi::c_int == 0 {
            let mut _z1: *mut zval = __z_0;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z_0;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z_0;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if 1 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv as *mut zval);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_read_multibulk_reply_zval(
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
) -> *mut zval {
    let mut numElems: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        (*z_tab).u1.type_info = IS_NULL as uint32_t;
        return ::core::ptr::null_mut::<zval>();
    }
    redis_array_init_reply(z_tab, numElems as ::core::ffi::c_longlong);
    if redis_mbulk_reply_loop(redis_sock, z_tab, numElems, UNSERIALIZE_ALL)
        != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(z_tab as *mut zval);
        (*z_tab).u1.type_info = IS_NULL as uint32_t;
        return ::core::ptr::null_mut::<zval>();
    }
    return z_tab;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_read_bulk_reply(
    mut redis_sock: *mut RedisSock,
    mut bytes: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut offset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut nbytes: ::core::ffi::c_int = 0;
    let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut got: ssize_t = 0;
    if bytes < -(1 as ::core::ffi::c_int) || bytes > INT_MAX - 2 as ::core::ffi::c_int {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception_ex(
            redis_exception_ce,
            0 as zend_long,
            b"protocol error, invalid bulk length: %d\0" as *const u8
                as *const ::core::ffi::c_char,
            bytes,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if -(1 as ::core::ffi::c_int) == bytes
        || -(1 as ::core::ffi::c_int)
            == redis_check_eof(
                redis_sock,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
            )
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    nbytes = bytes + 2 as ::core::ffi::c_int;
    reply = (if 0 != 0 {
        if nbytes <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if nbytes <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if nbytes <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if nbytes <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if nbytes <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if nbytes <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if nbytes <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if nbytes <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if nbytes <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if nbytes <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if nbytes <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if nbytes <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if nbytes <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if nbytes <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if nbytes <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if nbytes <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if nbytes <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if nbytes <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if nbytes <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if nbytes <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if nbytes <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if nbytes <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if nbytes <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if nbytes <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if nbytes <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if nbytes <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if nbytes <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if nbytes <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if nbytes <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if nbytes <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if nbytes as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(nbytes as size_t)
        } else {
            _emalloc_huge(nbytes as size_t)
        }
    } else {
        _emalloc(nbytes as size_t)
    }) as *mut ::core::ffi::c_char;
    while offset < nbytes {
        got = redis_sock_read_raw(
            redis_sock,
            reply.offset(offset as isize),
            (nbytes - offset) as size_t,
        );
        if php_zend_type_core::value_is_nonpositive(got) {
            break;
        }
        offset = (offset as ssize_t + got) as ::core::ffi::c_int;
    }
    if offset < nbytes {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(
            redis_exception_ce,
            b"socket error on read socket\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        _efree(reply as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if *reply.offset(bytes as isize) as ::core::ffi::c_int != '\r' as i32
        || *reply.offset((bytes + 1 as ::core::ffi::c_int) as isize)
            as ::core::ffi::c_int != '\n' as i32
    {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(
            redis_exception_ce,
            b"protocol error, bulk reply not terminated by CRLF\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        _efree(reply as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    *reply.offset(bytes as isize) = '\0' as i32 as ::core::ffi::c_char;
    return reply;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_read(
    mut redis_sock: *mut RedisSock,
    mut buf_len: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut len: size_t = 0;
    *buf_len = 0 as ::core::ffi::c_int;
    if redis_sock_gets(
        redis_sock,
        &raw mut inbuf as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int || len < 1 as size_t
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut current_block_26: u64;
    match inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int {
        45 => {
            redis_sock_set_err(
                redis_sock,
                (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                len.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
            );
            redis_error_throw(redis_sock);
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        36 => {
            let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut n: ::core::ffi::c_longlong = 0;
            *__errno_location() = 0 as ::core::ffi::c_int;
            n = strtoll(
                (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                &raw mut endptr,
                10 as ::core::ffi::c_int,
            );
            if endptr
                == (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                || *__errno_location() == ERANGE
                || n < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                || n > INT_MAX as ::core::ffi::c_longlong
            {
                redis_sock_disconnect(
                    redis_sock,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            *buf_len = n as ::core::ffi::c_int;
            return redis_sock_read_bulk_reply(redis_sock, *buf_len);
        }
        42 => {
            if len > 2 as size_t
                && memcmp(
                    (&raw mut inbuf as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    b"-1\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    2 as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            current_block_26 = 6937496055737476044;
        }
        43 | 58 => {
            current_block_26 = 6937496055737476044;
        }
        _ => {
            current_block_26 = 6649746942575700308;
        }
    }
    match current_block_26 {
        6937496055737476044 => {
            if len > 1 as size_t {
                *buf_len = len as ::core::ffi::c_int;
                return _estrndup(
                    &raw mut inbuf as *mut ::core::ffi::c_char,
                    *buf_len as size_t,
                );
            }
        }
        _ => {}
    }
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    zend_throw_exception_ex(
        redis_exception_ce,
        0 as zend_long,
        b"protocol error, got '%c' as reply type byte\n\0" as *const u8
            as *const ::core::ffi::c_char,
        inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
    );
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn redis_hash_auth(
    mut user: *const zend_string,
    mut pass: *const zend_string,
) -> *mut zend_string {
    let mut algo: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut hex: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut salted: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut ops: *const php_hash_ops = ::core::ptr::null::<php_hash_ops>();
    let mut digest: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut ctx: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if php_zend_type_core::ptr_is_absent(user.is_null()) && php_zend_type_core::ptr_is_absent(pass.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    algo = zend_string_init(
        b"sha256\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    ops = redis_hash_fetch_ops(algo);
    if php_zend_type_core::ptr_is_absent(ops.is_null()) {
        zend_string_release(algo as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    smart_str_alloc(&raw mut salted, 256 as size_t, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(user.is_null()) {
        smart_str_append_ex(&raw mut salted, user, 0 as ::core::ffi::c_int != 0);
    }
    if php_zend_type_core::ptr_is_present(pass.is_null()) {
        smart_str_append_ex(&raw mut salted, pass, 0 as ::core::ffi::c_int != 0);
    }
    smart_str_appendl_ex(
        &raw mut salted,
        &raw mut redis_globals.salt as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 65]>() as size_t,
        0 as ::core::ffi::c_int != 0,
    );
    ctx = if 0 != 0 {
        if (*ops).context_size <= 8 as size_t {
            _emalloc_8()
        } else if (*ops).context_size <= 16 as size_t {
            _emalloc_16()
        } else if (*ops).context_size <= 24 as size_t {
            _emalloc_24()
        } else if (*ops).context_size <= 32 as size_t {
            _emalloc_32()
        } else if (*ops).context_size <= 40 as size_t {
            _emalloc_40()
        } else if (*ops).context_size <= 48 as size_t {
            _emalloc_48()
        } else if (*ops).context_size <= 56 as size_t {
            _emalloc_56()
        } else if (*ops).context_size <= 64 as size_t {
            _emalloc_64()
        } else if (*ops).context_size <= 80 as size_t {
            _emalloc_80()
        } else if (*ops).context_size <= 96 as size_t {
            _emalloc_96()
        } else if (*ops).context_size <= 112 as size_t {
            _emalloc_112()
        } else if (*ops).context_size <= 128 as size_t {
            _emalloc_128()
        } else if (*ops).context_size <= 160 as size_t {
            _emalloc_160()
        } else if (*ops).context_size <= 192 as size_t {
            _emalloc_192()
        } else if (*ops).context_size <= 224 as size_t {
            _emalloc_224()
        } else if (*ops).context_size <= 256 as size_t {
            _emalloc_256()
        } else if (*ops).context_size <= 320 as size_t {
            _emalloc_320()
        } else if (*ops).context_size <= 384 as size_t {
            _emalloc_384()
        } else if (*ops).context_size <= 448 as size_t {
            _emalloc_448()
        } else if (*ops).context_size <= 512 as size_t {
            _emalloc_512()
        } else if (*ops).context_size <= 640 as size_t {
            _emalloc_640()
        } else if (*ops).context_size <= 768 as size_t {
            _emalloc_768()
        } else if (*ops).context_size <= 896 as size_t {
            _emalloc_896()
        } else if (*ops).context_size <= 1024 as size_t {
            _emalloc_1024()
        } else if (*ops).context_size <= 1280 as size_t {
            _emalloc_1280()
        } else if (*ops).context_size <= 1536 as size_t {
            _emalloc_1536()
        } else if (*ops).context_size <= 1792 as size_t {
            _emalloc_1792()
        } else if (*ops).context_size <= 2048 as size_t {
            _emalloc_2048()
        } else if (*ops).context_size <= 2560 as size_t {
            _emalloc_2560()
        } else if (*ops).context_size <= 3072 as size_t {
            _emalloc_3072()
        } else if (*ops).context_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*ops).context_size)
        } else {
            _emalloc_huge((*ops).context_size)
        }
    } else {
        _emalloc((*ops).context_size)
    };
    (*ops)
        .hash_init
        .expect("non-null function pointer")(ctx, ::core::ptr::null_mut::<HashTable>());
    (*ops)
        .hash_update
        .expect(
            "non-null function pointer",
        )(
        ctx,
        &raw mut (*salted.s).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_uchar,
        (*salted.s).len,
    );
    digest = (if 0 != 0 {
        if (*ops).digest_size <= 8 as size_t {
            _emalloc_8()
        } else if (*ops).digest_size <= 16 as size_t {
            _emalloc_16()
        } else if (*ops).digest_size <= 24 as size_t {
            _emalloc_24()
        } else if (*ops).digest_size <= 32 as size_t {
            _emalloc_32()
        } else if (*ops).digest_size <= 40 as size_t {
            _emalloc_40()
        } else if (*ops).digest_size <= 48 as size_t {
            _emalloc_48()
        } else if (*ops).digest_size <= 56 as size_t {
            _emalloc_56()
        } else if (*ops).digest_size <= 64 as size_t {
            _emalloc_64()
        } else if (*ops).digest_size <= 80 as size_t {
            _emalloc_80()
        } else if (*ops).digest_size <= 96 as size_t {
            _emalloc_96()
        } else if (*ops).digest_size <= 112 as size_t {
            _emalloc_112()
        } else if (*ops).digest_size <= 128 as size_t {
            _emalloc_128()
        } else if (*ops).digest_size <= 160 as size_t {
            _emalloc_160()
        } else if (*ops).digest_size <= 192 as size_t {
            _emalloc_192()
        } else if (*ops).digest_size <= 224 as size_t {
            _emalloc_224()
        } else if (*ops).digest_size <= 256 as size_t {
            _emalloc_256()
        } else if (*ops).digest_size <= 320 as size_t {
            _emalloc_320()
        } else if (*ops).digest_size <= 384 as size_t {
            _emalloc_384()
        } else if (*ops).digest_size <= 448 as size_t {
            _emalloc_448()
        } else if (*ops).digest_size <= 512 as size_t {
            _emalloc_512()
        } else if (*ops).digest_size <= 640 as size_t {
            _emalloc_640()
        } else if (*ops).digest_size <= 768 as size_t {
            _emalloc_768()
        } else if (*ops).digest_size <= 896 as size_t {
            _emalloc_896()
        } else if (*ops).digest_size <= 1024 as size_t {
            _emalloc_1024()
        } else if (*ops).digest_size <= 1280 as size_t {
            _emalloc_1280()
        } else if (*ops).digest_size <= 1536 as size_t {
            _emalloc_1536()
        } else if (*ops).digest_size <= 1792 as size_t {
            _emalloc_1792()
        } else if (*ops).digest_size <= 2048 as size_t {
            _emalloc_2048()
        } else if (*ops).digest_size <= 2560 as size_t {
            _emalloc_2560()
        } else if (*ops).digest_size <= 3072 as size_t {
            _emalloc_3072()
        } else if (*ops).digest_size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large((*ops).digest_size)
        } else {
            _emalloc_huge((*ops).digest_size)
        }
    } else {
        _emalloc((*ops).digest_size)
    }) as *mut ::core::ffi::c_uchar;
    (*ops).hash_final.expect("non-null function pointer")(digest, ctx);
    _efree(ctx);
    hex = zend_string_safe_alloc(
        (*ops).digest_size,
        2 as size_t,
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    php_hash_bin2hex(
        &raw mut (*hex).val as *mut ::core::ffi::c_char,
        digest,
        (*ops).digest_size,
    );
    *(&raw mut (*hex).val as *mut ::core::ffi::c_char)
        .offset((2 as size_t).wrapping_mul((*ops).digest_size) as isize) = 0
        as ::core::ffi::c_char;
    _efree(digest as *mut ::core::ffi::c_void);
    zend_string_release(algo as *mut zend_string);
    smart_str_free(&raw mut salted);
    return hex;
}
unsafe extern "C" fn append_auth_hash(
    mut dst: *mut smart_str,
    mut user: *const zend_string,
    mut pass: *const zend_string,
) {
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    s = redis_hash_auth(user, pass);
    if php_zend_type_core::ptr_is_present(s.is_null()) {
        smart_str_appendc(dst, ':' as i32 as ::core::ffi::c_char);
        smart_str_append_ex(dst, s, 0 as ::core::ffi::c_int != 0);
        zend_string_release(s as *mut zend_string);
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_pool_spprintf(
    mut redis_sock: *const RedisSock,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut zend_string {
    let mut str: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    smart_str_alloc(&raw mut str, 128 as size_t, 0 as ::core::ffi::c_int != 0);
    smart_str_appendl(
        &raw mut str,
        b"phpredis_\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    smart_str_append_ex(&raw mut str, (*redis_sock).host, 0 as ::core::ffi::c_int != 0);
    smart_str_appendc(&raw mut str, ':' as i32 as ::core::ffi::c_char);
    smart_str_append_long(&raw mut str, (*redis_sock).port as zend_long);
    if php_zend_type_core::ptr_is_absent(fmt.is_null()) {
        smart_str_0(&raw mut str);
        return str.s;
    }
    while *fmt != 0 {
        match *fmt as ::core::ffi::c_int {
            105 => {
                if php_zend_type_core::ptr_is_present((*redis_sock).persistent_id.is_null()) {
                    smart_str_appendc(&raw mut str, ':' as i32 as ::core::ffi::c_char);
                    smart_str_append_ex(
                        &raw mut str,
                        (*redis_sock).persistent_id,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
            117 => {
                smart_str_appendc(&raw mut str, ':' as i32 as ::core::ffi::c_char);
                if php_zend_type_core::ptr_is_present((*redis_sock).user.is_null()) {
                    smart_str_append_ex(
                        &raw mut str,
                        (*redis_sock).user,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
            }
            112 => {
                append_auth_hash(
                    &raw mut str,
                    ::core::ptr::null::<zend_string>(),
                    (*redis_sock).pass,
                );
            }
            97 => {
                append_auth_hash(&raw mut str, (*redis_sock).user, (*redis_sock).pass);
            }
            _ => {}
        }
        fmt = fmt.offset(1);
    }
    smart_str_0(&raw mut str);
    return str.s;
}
#[no_mangle]
pub unsafe extern "C" fn redis_bulk_double_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_double = 0.;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_absent(response.is_null()) {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    ret = atof(response);
    _efree(response as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut __z: *mut zval = return_value;
        (*__z).value.dval = ret;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
    } else {
        add_next_index_double(z_tab, ret);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_type_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_long = 0;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_absent(response.is_null()) {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if redis_strncmp(
        response,
        b"+string\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_STRING as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+set\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_SET as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+list\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_LIST as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+zset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_ZSET as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+hash\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_HASH as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+stream\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_STREAM as ::core::ffi::c_long;
    } else if redis_strncmp(
        response,
        b"+vectorset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        l = REDIS_VECTORSET as ::core::ffi::c_long;
    } else {
        l = REDIS_NOT_FOUND as ::core::ffi::c_long;
    }
    _efree(response as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = l as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
    } else {
        add_next_index_long(z_tab, l as zend_long);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_config_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut cb: FailableResultCallback = None;
    cb = (if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_BOOL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            redis_boolean_response
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    } else {
        Some(
            redis_mbulk_reply_zipped_raw
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    }) as FailableResultCallback;
    return cb
        .expect(
            "non-null function pointer",
        )(execute_data, return_value, redis_sock, z_tab, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn redis_zrange_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut cb: FailableResultCallback = None;
    cb = (if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            redis_mbulk_reply_zipped_keys_dbl
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    } else {
        Some(
            redis_sock_read_multibulk_reply
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    }) as FailableResultCallback;
    return cb
        .expect(
            "non-null function pointer",
        )(execute_data, return_value, redis_sock, z_tab, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn redis_randmember_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut cb: FailableResultCallback = None;
    cb = (if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_COUNT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            redis_sock_read_multibulk_reply
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    } else {
        Some(
            redis_string_response
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    }) as FailableResultCallback;
    return cb
        .expect(
            "non-null function pointer",
        )(execute_data, return_value, redis_sock, z_tab, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn redis_info_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_absent(response.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    }
    z_ret.u1.type_info = IS_UNDEF as uint32_t;
    redis_parse_info_response(response, &raw mut z_ret);
    _efree(response as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_count_char(
    mut s: *const ::core::ffi::c_char,
    mut c: ::core::ffi::c_char,
) -> uint32_t {
    let mut n: uint32_t = 0 as uint32_t;
    loop {
        s = strchr(s, c as ::core::ffi::c_int);
        if php_zend_type_core::ptr_is_absent(s.is_null()) {
            break;
        }
        n = n.wrapping_add(1);
        s = s.offset(1);
    }
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn redis_parse_info_response(
    mut response: *mut ::core::ffi::c_char,
    mut z_ret: *mut zval,
) {
    let mut p1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut s1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let nlines: uint32_t = redis_count_char(response, '\n' as i32 as ::core::ffi::c_char)
        as uint32_t;
    (*z_ret).u1.type_info = IS_FALSE as uint32_t;
    p1 = strtok_r(response, _NL.as_ptr(), &raw mut s1);
    if php_zend_type_core::ptr_is_present(p1.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if nlines.wrapping_add(1 as uint32_t) <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(nlines.wrapping_add(1 as uint32_t)) as *mut zend_array
            }
        } else {
            _zend_new_array(nlines.wrapping_add(1 as uint32_t)) as *mut zend_array
        };
        let mut __z: *mut zval = z_ret;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        loop {
            if !(*p1 as ::core::ffi::c_int == '#' as i32) {
                let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut type_0: zend_uchar = 0;
                let mut lval: zend_long = 0;
                let mut dval: ::core::ffi::c_double = 0.;
                p = strchr(p1, ':' as i32);
                if php_zend_type_core::ptr_is_present(p.is_null()) {
                    type_0 = is_numeric_string(
                        p.offset(1 as ::core::ffi::c_int as isize),
                        strlen(p.offset(1 as ::core::ffi::c_int as isize)),
                        &raw mut lval,
                        &raw mut dval,
                        0 as ::core::ffi::c_int != 0,
                    ) as zend_uchar;
                    let mut current_block_10: u64;
                    match type_0 as ::core::ffi::c_int {
                        IS_LONG => {
                            add_assoc_long_ex(
                                z_ret,
                                p1,
                                p.offset_from(p1) as ::core::ffi::c_long as size_t,
                                lval,
                            );
                            current_block_10 = 15904375183555213903;
                        }
                        IS_DOUBLE => {
                            if dval < ::core::f64::INFINITY {
                                add_assoc_double_ex(
                                    z_ret,
                                    p1,
                                    p.offset_from(p1) as ::core::ffi::c_long as size_t,
                                    dval,
                                );
                                current_block_10 = 15904375183555213903;
                            } else {
                                current_block_10 = 12656093766513608726;
                            }
                        }
                        _ => {
                            current_block_10 = 12656093766513608726;
                        }
                    }
                    match current_block_10 {
                        12656093766513608726 => {
                            add_assoc_string_ex(
                                z_ret,
                                p1,
                                p.offset_from(p1) as ::core::ffi::c_long as size_t,
                                p.offset(1 as ::core::ffi::c_int as isize),
                            );
                        }
                        _ => {}
                    }
                } else {
                    add_next_index_string(z_ret, p1);
                }
            }
            p1 = strtok_r(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                _NL.as_ptr(),
                &raw mut s1,
            );
            if php_zend_type_core::ptr_is_absent(p1.is_null()) {
                break;
            }
        }
    }
}
unsafe extern "C" fn redis_parse_client_info(
    mut info: *mut ::core::ffi::c_char,
    mut z_ret: *mut zval,
) {
    let mut p1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut s1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let nfields: uint32_t = redis_count_char(info, ' ' as i32 as ::core::ffi::c_char)
        as uint32_t;
    (*z_ret).u1.type_info = IS_FALSE as uint32_t;
    p1 = strtok_r(info, b" \0" as *const u8 as *const ::core::ffi::c_char, &raw mut s1);
    if php_zend_type_core::ptr_is_present(p1.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if nfields.wrapping_add(1 as uint32_t) <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(nfields.wrapping_add(1 as uint32_t)) as *mut zend_array
            }
        } else {
            _zend_new_array(nfields.wrapping_add(1 as uint32_t)) as *mut zend_array
        };
        let mut __z: *mut zval = z_ret;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        loop {
            let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut type_0: zend_uchar = 0;
            let mut lval: zend_long = 0;
            let mut dval: ::core::ffi::c_double = 0.;
            p = strchr(p1, '=' as i32);
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                type_0 = is_numeric_string(
                    p.offset(1 as ::core::ffi::c_int as isize),
                    strlen(p.offset(1 as ::core::ffi::c_int as isize)),
                    &raw mut lval,
                    &raw mut dval,
                    0 as ::core::ffi::c_int != 0,
                ) as zend_uchar;
                match type_0 as ::core::ffi::c_int {
                    IS_LONG => {
                        add_assoc_long_ex(
                            z_ret,
                            p1,
                            p.offset_from(p1) as ::core::ffi::c_long as size_t,
                            lval,
                        );
                    }
                    IS_DOUBLE => {
                        add_assoc_double_ex(
                            z_ret,
                            p1,
                            p.offset_from(p1) as ::core::ffi::c_long as size_t,
                            dval,
                        );
                    }
                    _ => {
                        add_assoc_string_ex(
                            z_ret,
                            p1,
                            p.offset_from(p1) as ::core::ffi::c_long as size_t,
                            p.offset(1 as ::core::ffi::c_int as isize),
                        );
                    }
                }
            } else {
                add_next_index_string(z_ret, p1);
            }
            p1 = strtok_r(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b" \0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut s1,
            );
            if php_zend_type_core::ptr_is_absent(p1.is_null()) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_client_info_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut resp_len: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    resp = redis_sock_read(redis_sock, &raw mut resp_len);
    if php_zend_type_core::ptr_is_absent(resp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    }
    redis_parse_client_info(resp, &raw mut z_ret);
    _efree(resp as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_client_list_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut resp_len: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    resp = redis_sock_read(redis_sock, &raw mut resp_len);
    if php_zend_type_core::ptr_is_absent(resp.is_null()) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    } else if resp_len > 0 as ::core::ffi::c_int {
        redis_parse_client_list_response(resp, &raw mut z_ret);
    } else {
        let mut __z: *mut zval = &raw mut z_ret;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    }
    _efree(resp as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_parse_client_list_response(
    mut response: *mut ::core::ffi::c_char,
    mut z_ret: *mut zval,
) {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let nlines: uint32_t = redis_count_char(response, '\n' as i32 as ::core::ffi::c_char)
        as uint32_t;
    (*z_ret).u1.type_info = IS_FALSE as uint32_t;
    p = strtok_r(response, _NL.as_ptr(), &raw mut s);
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if nlines.wrapping_add(1 as uint32_t) <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(nlines.wrapping_add(1 as uint32_t)) as *mut zend_array
            }
        } else {
            _zend_new_array(nlines.wrapping_add(1 as uint32_t)) as *mut zend_array
        };
        let mut __z: *mut zval = z_ret;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        loop {
            let mut z_sub: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            redis_parse_client_info(p, &raw mut z_sub);
            add_next_index_zval(z_ret, &raw mut z_sub);
            p = strtok_r(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                _NL.as_ptr(),
                &raw mut s,
            );
            if php_zend_type_core::ptr_is_absent(p.is_null()) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_zadd_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut cb: FailableResultCallback = None;
    cb = (if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_INCR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            redis_bulk_double_response
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    } else {
        Some(
            redis_long_response
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    }) as FailableResultCallback;
    return cb
        .expect(
            "non-null function pointer",
        )(execute_data, return_value, redis_sock, z_tab, redis_empty_ctx);
}
#[no_mangle]
pub unsafe extern "C" fn redis_increx_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut cb: FailableResultCallback = None;
    cb = (if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_INCR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            redis_mbulk_reply_double
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    } else {
        Some(
            redis_read_variant_reply
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut RedisSock,
                    *mut zval,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        )
    }) as FailableResultCallback;
    return cb
        .expect(
            "non-null function pointer",
        )(execute_data, return_value, redis_sock, z_tab, redis_empty_ctx);
}
#[no_mangle]
pub unsafe extern "C" fn redis_zrandmember_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        2 => {
            return redis_string_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        16 => {
            return redis_mbulk_reply_raw(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        17 => {
            return redis_mbulk_reply_zipped_keys_dbl(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_zdiff_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_mbulk_reply_raw(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_mbulk_reply_zipped_keys_dbl(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_set_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_boolean_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_string_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_hrandfield_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        2 => {
            return redis_string_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        16 => {
            return redis_mbulk_reply_raw(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        18 => {
            return redis_mbulk_reply_zipped_raw(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_pop_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_string_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_COUNT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_sock_read_multibulk_reply(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_object_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_LONG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_long_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else {
        return redis_string_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_himport_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_LONG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_long_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    } else {
        return redis_boolean_response(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            redis_empty_ctx,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_lpos_response(
    mut zdst: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut reply_type: ::core::ffi::c_char,
    mut elements: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut len: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if reply_type as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int
            && reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        if elements > -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong {
            let mut __z: *mut zval = zdst;
            (*__z).value.lval = elements as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        } else if (*redis_sock).null_mbulk_as_null {
            (*zdst).u1.type_info = IS_NULL as uint32_t;
        } else {
            (*zdst).u1.type_info = IS_FALSE as uint32_t;
        }
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_COUNT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int {
            return FAILURE as ::core::ffi::c_int;
        }
        redis_array_init_reply(zdst, elements);
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_longlong) < elements {
            if redis_sock_gets(
                redis_sock,
                &raw mut inbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>()
                    as ::core::ffi::c_int,
                &raw mut len,
            ) < 0 as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(zdst as *mut zval);
                return FAILURE as ::core::ffi::c_int;
            }
            add_next_index_long(
                zdst,
                atol(
                    (&raw mut inbuf as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                ) as zend_long,
            );
            i += 1;
        }
    } else {
        unreachable!();
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_lpos_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut inbuf: [::core::ffi::c_char; 1024] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut res: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut zdst: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut len: size_t = 0;
    if redis_sock_gets(
        redis_sock,
        &raw mut inbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int
        || redis_read_lpos_response(
            &raw mut zdst,
            redis_sock,
            *(&raw mut inbuf as *mut ::core::ffi::c_char),
            atoll(
                (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
            ),
            ctx,
        ) < 0 as ::core::ffi::c_int
    {
        zdst.u1.type_info = IS_FALSE as uint32_t;
        res = FAILURE as ::core::ffi::c_int;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut zdst;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut zdst,
        );
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn redis_select_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    if redis_boolean_response(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        redis_empty_ctx,
    ) < 0 as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    (*redis_sock).dbNumber = ctx.c2rust_unnamed.ptr as uintptr_t as ::core::ffi::c_long;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_boolean_response_impl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
    mut success_callback: SuccessCallback,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut ret: zend_bool = 0 as ::core::ffi::c_int != 0;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_present(response.is_null()) {
        ret = *response as ::core::ffi::c_int == '+' as i32;
        _efree(response as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) && success_callback.is_some() {
        success_callback.expect("non-null function pointer")(redis_sock);
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
    } else {
        add_next_index_bool(z_tab, ret as bool);
    }
    return if php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_boolean_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_boolean_response_impl(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        redis_empty_ctx,
        None,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_long_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_absent(response.is_null())
        || *response as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int
    {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        if php_zend_type_core::ptr_is_present(response.is_null()) {
            _efree(response as *mut ::core::ffi::c_void);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let ret: int64_t = atoll(response.offset(1 as ::core::ffi::c_int as isize))
        as int64_t;
    if redis_sock_is_atomic(redis_sock) {
        if ret < LONG_MIN as int64_t || ret > LONG_MAX as int64_t {
            let mut __z: *mut zval = return_value;
            let mut __s: *mut zend_string = zend_string_init(
                response.offset(1 as ::core::ffi::c_int as isize),
                (response_len - 1 as ::core::ffi::c_int) as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        } else {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = ret as ::core::ffi::c_long as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
        }
    } else if ret < LONG_MIN as int64_t || ret > LONG_MAX as int64_t {
        add_next_index_stringl(
            z_tab,
            response.offset(1 as ::core::ffi::c_int as isize),
            (response_len - 1 as ::core::ffi::c_int) as size_t,
        );
    } else {
        add_next_index_long(z_tab, ret);
    }
    _efree(response as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn array_zip_values_and_scores(
    mut redis_sock: *const RedisSock,
    mut z_tab: *mut zval,
    mut decode: ::core::ffi::c_int,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zele: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zkey: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut aux: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    ht = (*z_tab).value.arr as *mut HashTable;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if zend_hash_num_elements(ht).wrapping_div(2 as uint32_t) <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(zend_hash_num_elements(ht).wrapping_div(2 as uint32_t))
                as *mut zend_array
        }
    } else {
        _zend_new_array(zend_hash_num_elements(ht).wrapping_div(2 as uint32_t))
            as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = ht;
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
            zv = _z;
            if php_zend_type_core::ptr_is_absent(zkey.is_null()) {
                zkey = zv;
            } else {
                if decode == SCORE_DECODE_INT || decode == SCORE_DECODE_DOUBLE {
                    val = zval_get_tmp_string(zv as *mut zval, &raw mut aux);
                    if decode == SCORE_DECODE_INT && php_zend_type_core::value_is_positive((*val).len) {
                        let mut __z_0: *mut zval = &raw mut zele;
                        (*__z_0).value.lval = atoi(
                            &raw mut (*val).val as *mut ::core::ffi::c_char,
                        ) as zend_long;
                        (*__z_0).u1.type_info = IS_LONG as uint32_t;
                    } else if decode == SCORE_DECODE_DOUBLE {
                        let mut __z_1: *mut zval = &raw mut zele;
                        (*__z_1).value.dval = atof(
                            &raw mut (*val).val as *mut ::core::ffi::c_char,
                        );
                        (*__z_1).u1.type_info = IS_DOUBLE as uint32_t;
                    } else {
                        let mut __z_2: *mut zval = &raw mut zele;
                        let mut __zv: *mut zval = zv;
                        if !(zval_get_type(__zv) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if 1 as ::core::ffi::c_int != 0
                                && 0 as ::core::ffi::c_int == 0
                            {
                                let mut _z1: *mut zval = __z_2;
                                let mut _z2: *const zval = __zv;
                                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                                let mut _t: uint32_t = (*_z2).u1.type_info;
                                (*_z1).value.counted = _gc;
                                (*_z1).u1.type_info = _t;
                                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                                    zend_gc_addref(&raw mut (*_gc).gc);
                                }
                            } else {
                                let mut _z1_0: *mut zval = __z_2;
                                let mut _z2_0: *const zval = __zv;
                                let mut _gc_0: *mut zend_refcounted = (*_z2_0)
                                    .value
                                    .counted;
                                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                                (*_z1_0).value.counted = _gc_0;
                                (*_z1_0).u1.type_info = _t_0;
                            }
                        } else {
                            let mut _z1_1: *mut zval = __z_2;
                            let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0)
                                .val;
                            let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                            let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                            (*_z1_1).value.counted = _gc_1;
                            (*_z1_1).u1.type_info = _t_1;
                            if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_1).gc);
                            }
                            if 0 as ::core::ffi::c_int != 0
                                || 1 as ::core::ffi::c_int == 0
                            {
                                zval_ptr_dtor(__zv as *mut zval);
                            }
                        }
                    }
                    zend_tmp_string_release(aux);
                } else {
                    let mut __z_3: *mut zval = &raw mut zele;
                    let mut __zv_0: *mut zval = zv;
                    if !(zval_get_type(__zv_0) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                            let mut _z1_2: *mut zval = __z_3;
                            let mut _z2_2: *const zval = __zv_0;
                            let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                            let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                            (*_z1_2).value.counted = _gc_2;
                            (*_z1_2).u1.type_info = _t_2;
                            if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                                zend_gc_addref(&raw mut (*_gc_2).gc);
                            }
                        } else {
                            let mut _z1_3: *mut zval = __z_3;
                            let mut _z2_3: *const zval = __zv_0;
                            let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                            let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                            (*_z1_3).value.counted = _gc_3;
                            (*_z1_3).u1.type_info = _t_3;
                        }
                    } else {
                        let mut _z1_4: *mut zval = __z_3;
                        let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0)
                            .val;
                        let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                        let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                        (*_z1_4).value.counted = _gc_4;
                        (*_z1_4).u1.type_info = _t_4;
                        if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_4).gc);
                        }
                        if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                            zval_ptr_dtor(__zv_0 as *mut zval);
                        }
                    }
                }
                key = zval_get_tmp_string(zkey as *mut zval, &raw mut aux);
                zend_symtable_update(
                    z_ret.value.arr as *mut HashTable,
                    key as *mut zend_string,
                    &raw mut zele,
                );
                zend_tmp_string_release(aux);
                zkey = ::core::ptr::null_mut::<zval>();
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zval_ptr_dtor_nogc(z_tab as *mut zval);
    let mut __z_4: *mut zval = z_tab;
    let mut __zv_1: *mut zval = &raw mut z_ret;
    if !(zval_get_type(__zv_1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 0 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1_5: *mut zval = __z_4;
            let mut _z2_5: *const zval = __zv_1;
            let mut _gc_5: *mut zend_refcounted = (*_z2_5).value.counted;
            let mut _t_5: uint32_t = (*_z2_5).u1.type_info;
            (*_z1_5).value.counted = _gc_5;
            (*_z1_5).u1.type_info = _t_5;
            if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_5).gc);
            }
        } else {
            let mut _z1_6: *mut zval = __z_4;
            let mut _z2_6: *const zval = __zv_1;
            let mut _gc_6: *mut zend_refcounted = (*_z2_6).value.counted;
            let mut _t_6: uint32_t = (*_z2_6).u1.type_info;
            (*_z1_6).value.counted = _gc_6;
            (*_z1_6).u1.type_info = _t_6;
        }
    } else {
        let mut _z1_7: *mut zval = __z_4;
        let mut _z2_7: *const zval = &raw mut (*(*__zv_1).value.ref_0).val;
        let mut _gc_7: *mut zend_refcounted = (*_z2_7).value.counted;
        let mut _t_7: uint32_t = (*_z2_7).u1.type_info;
        (*_z1_7).value.counted = _gc_7;
        (*_z1_7).u1.type_info = _t_7;
        if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_7).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_1 as *mut zval);
        }
    };
}
unsafe extern "C" fn array_zip_values_recursive(
    mut z_tab: *mut zval,
) -> ::core::ffi::c_int {
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_sub: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __arr: *mut zend_array = if 0 != 0 {
        if zend_hash_num_elements((*z_tab).value.arr) <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(zend_hash_num_elements((*z_tab).value.arr))
                as *mut zend_array
        }
    } else {
        _zend_new_array(zend_hash_num_elements((*z_tab).value.arr)) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut __ht: *const HashTable = (*z_tab).value.arr;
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
            zv = _z;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY
                    && array_zip_values_recursive(zv) != SUCCESS as ::core::ffi::c_int
                {
                    zend_string_release(zkey as *mut zend_string);
                    zval_ptr_dtor_nogc(&raw mut z_ret);
                    return FAILURE as ::core::ffi::c_int;
                }
                let mut __z_0: *mut zval = &raw mut z_sub;
                let mut __zv: *mut zval = zv;
                if !(zval_get_type(__zv) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                        let mut _z1: *mut zval = __z_0;
                        let mut _z2: *const zval = __zv;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc).gc);
                        }
                    } else {
                        let mut _z1_0: *mut zval = __z_0;
                        let mut _z2_0: *const zval = __zv;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                    }
                } else {
                    let mut _z1_1: *mut zval = __z_0;
                    let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_1).gc);
                    }
                    if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                        zval_ptr_dtor(__zv as *mut zval);
                    }
                }
                add_assoc_zval_ex(
                    &raw mut z_ret,
                    &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    (*zkey).len,
                    &raw mut z_sub,
                );
                zend_string_release(zkey as *mut zend_string);
                zkey = ::core::ptr::null_mut::<zend_string>();
            } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
                zkey = zval_get_string(zv as *mut zval);
            } else {
                if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY
                    && array_zip_values_recursive(zv) != SUCCESS as ::core::ffi::c_int
                {
                    zval_ptr_dtor_nogc(&raw mut z_ret);
                    return FAILURE as ::core::ffi::c_int;
                }
                let mut __z_1: *mut zval = &raw mut z_sub;
                let mut __zv_0: *mut zval = zv;
                if !(zval_get_type(__zv_0) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
                        let mut _z1_2: *mut zval = __z_1;
                        let mut _z2_2: *const zval = __zv_0;
                        let mut _gc_2: *mut zend_refcounted = (*_z2_2).value.counted;
                        let mut _t_2: uint32_t = (*_z2_2).u1.type_info;
                        (*_z1_2).value.counted = _gc_2;
                        (*_z1_2).u1.type_info = _t_2;
                        if php_zend_type_core::flags_any_set(_t_2, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_2).gc);
                        }
                    } else {
                        let mut _z1_3: *mut zval = __z_1;
                        let mut _z2_3: *const zval = __zv_0;
                        let mut _gc_3: *mut zend_refcounted = (*_z2_3).value.counted;
                        let mut _t_3: uint32_t = (*_z2_3).u1.type_info;
                        (*_z1_3).value.counted = _gc_3;
                        (*_z1_3).u1.type_info = _t_3;
                    }
                } else {
                    let mut _z1_4: *mut zval = __z_1;
                    let mut _z2_4: *const zval = &raw mut (*(*__zv_0).value.ref_0).val;
                    let mut _gc_4: *mut zend_refcounted = (*_z2_4).value.counted;
                    let mut _t_4: uint32_t = (*_z2_4).u1.type_info;
                    (*_z1_4).value.counted = _gc_4;
                    (*_z1_4).u1.type_info = _t_4;
                    if php_zend_type_core::flags_any_set(_t_4, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_4).gc);
                    }
                    if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                        zval_ptr_dtor(__zv_0 as *mut zval);
                    }
                }
                add_next_index_zval(&raw mut z_ret, &raw mut z_sub);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::ptr_is_present(zkey.is_null()) {
        zend_string_release(zkey as *mut zend_string);
        zval_ptr_dtor_nogc(&raw mut z_ret);
        return FAILURE as ::core::ffi::c_int;
    }
    zval_ptr_dtor_nogc(z_tab as *mut zval);
    let mut __z_2: *mut zval = z_tab;
    let mut __zv_1: *mut zval = &raw mut z_ret;
    if !(zval_get_type(__zv_1) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if 0 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
            let mut _z1_5: *mut zval = __z_2;
            let mut _z2_5: *const zval = __zv_1;
            let mut _gc_5: *mut zend_refcounted = (*_z2_5).value.counted;
            let mut _t_5: uint32_t = (*_z2_5).u1.type_info;
            (*_z1_5).value.counted = _gc_5;
            (*_z1_5).u1.type_info = _t_5;
            if php_zend_type_core::flags_any_set(_t_5, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_5).gc);
            }
        } else {
            let mut _z1_6: *mut zval = __z_2;
            let mut _z2_6: *const zval = __zv_1;
            let mut _gc_6: *mut zend_refcounted = (*_z2_6).value.counted;
            let mut _t_6: uint32_t = (*_z2_6).u1.type_info;
            (*_z1_6).value.counted = _gc_6;
            (*_z1_6).u1.type_info = _t_6;
        }
    } else {
        let mut _z1_7: *mut zval = __z_2;
        let mut _z2_7: *const zval = &raw mut (*(*__zv_1).value.ref_0).val;
        let mut _gc_7: *mut zend_refcounted = (*_z2_7).value.counted;
        let mut _t_7: uint32_t = (*_z2_7).u1.type_info;
        (*_z1_7).value.counted = _gc_7;
        (*_z1_7).u1.type_info = _t_7;
        if php_zend_type_core::flags_any_set(_t_7, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_7).gc);
        }
        if 0 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
            zval_ptr_dtor(__zv_1 as *mut zval);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_mbulk_reply_zipped(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut unserialize: ::core::ffi::c_int,
    mut decode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut numElems: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if numElems < 1 as ::core::ffi::c_int {
        let mut __z: *mut zval = &raw mut z_multi_result;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    } else {
        redis_array_init_reply(
            &raw mut z_multi_result,
            numElems as ::core::ffi::c_longlong,
        );
        redis_mbulk_reply_loop(
            redis_sock,
            &raw mut z_multi_result,
            numElems,
            unserialize,
        );
        array_zip_values_and_scores(redis_sock, &raw mut z_multi_result, decode);
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_multi_result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_multi_result,
        );
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn geosearch_cast_double(mut zv: *mut zval) -> ::core::ffi::c_int {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return FAILURE as ::core::ffi::c_int;
    }
    convert_to_double(zv as *mut zval);
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn geosearch_cast(
    mut zv: *mut zval,
    mut options: uintptr_t,
) -> ::core::ffi::c_int {
    let mut zcoord: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zsub: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut hash: zend_long = 0;
    let mut idx: zend_ulong = 1 as zend_ulong;
    let mut expected: uint32_t = 1 as uint32_t;
    expected = expected
        .wrapping_add(
            (options & REDIS_GEOSEARCH_WITHDIST as ::core::ffi::c_int as uintptr_t
                != 0 as uintptr_t) as ::core::ffi::c_int as uint32_t,
        );
    expected = expected
        .wrapping_add(
            (options & REDIS_GEOSEARCH_WITHHASH as ::core::ffi::c_int as uintptr_t
                != 0 as uintptr_t) as ::core::ffi::c_int as uint32_t,
        );
    expected = expected
        .wrapping_add(
            (options & REDIS_GEOSEARCH_WITHCOORD as ::core::ffi::c_int as uintptr_t
                != 0 as uintptr_t) as ::core::ffi::c_int as uint32_t,
        );
    if zval_get_type(zv) as ::core::ffi::c_int != IS_ARRAY
        || zend_hash_num_elements((*zv).value.arr) != expected
    {
        return FAILURE as ::core::ffi::c_int;
    }
    ht = (*zv).value.arr as *mut HashTable;
    zsub = zend_hash_index_find(ht, 0 as zend_ulong) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zsub.is_null()) || zval_get_type(zsub) as ::core::ffi::c_int == IS_ARRAY {
        return FAILURE as ::core::ffi::c_int;
    }
    if options & REDIS_GEOSEARCH_WITHDIST as ::core::ffi::c_int as uintptr_t != 0 {
        let fresh9 = idx;
        idx = idx.wrapping_add(1);
        zsub = zend_hash_index_find(ht, fresh9) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zsub.is_null()) || geosearch_cast_double(zsub) == FAILURE as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if options & REDIS_GEOSEARCH_WITHHASH as ::core::ffi::c_int as uintptr_t != 0 {
        let fresh10 = idx;
        idx = idx.wrapping_add(1);
        zsub = zend_hash_index_find(ht, fresh10) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zsub.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        if zval_get_type(zsub) as ::core::ffi::c_int == IS_STRING {
            if is_numeric_string(
                &raw mut (*(*zsub).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*zsub).value.str_0).len,
                &raw mut hash,
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int == IS_LONG
            {
                zval_ptr_dtor_nogc(zsub as *mut zval);
                let mut __z: *mut zval = zsub;
                (*__z).value.lval = hash;
                (*__z).u1.type_info = IS_LONG as uint32_t;
            } else if 0 as ::core::ffi::c_int == 0 {
                return FAILURE as ::core::ffi::c_int
            }
        } else if zval_get_type(zsub) as ::core::ffi::c_int != IS_LONG {
            return FAILURE as ::core::ffi::c_int
        }
    }
    if options & REDIS_GEOSEARCH_WITHCOORD as ::core::ffi::c_int as uintptr_t != 0 {
        zsub = zend_hash_index_find(ht, idx) as *mut zval;
        if php_zend_type_core::ptr_is_absent(zsub.is_null()) || zval_get_type(zsub) as ::core::ffi::c_int != IS_ARRAY
            || zend_hash_num_elements((*zsub).value.arr) != 2 as uint32_t
        {
            return FAILURE as ::core::ffi::c_int;
        }
        let mut __ht: *const HashTable = (*zsub).value.arr;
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
                zcoord = _z;
                if geosearch_cast_double(zcoord) == FAILURE as ::core::ffi::c_int {
                    return FAILURE as ::core::ffi::c_int;
                }
            }
            _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
            _count = _count.wrapping_sub(1);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_mpop_response(
    mut redis_sock: *mut RedisSock,
    mut zdst: *mut zval,
    mut elements: ::core::ffi::c_int,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut subele: ::core::ffi::c_int = 0;
    let mut keylen: ::core::ffi::c_int = 0;
    let mut zele: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if elements < 0 as ::core::ffi::c_int {
        if (*redis_sock).null_mbulk_as_null {
            (*zdst).u1.type_info = IS_NULL as uint32_t;
        } else {
            (*zdst).u1.type_info = IS_FALSE as uint32_t;
        }
        return SUCCESS as ::core::ffi::c_int;
    }
    if (elements != 2 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Expected 2 elements in response, got %d\0" as *const u8
                as *const ::core::ffi::c_char,
            elements,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(2 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zdst;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    key = redis_sock_read(redis_sock, &raw mut keylen);
    if php_zend_type_core::ptr_is_absent(key.is_null())
        || read_mbulk_header(redis_sock, &raw mut elements) < 0 as ::core::ffi::c_int
        || elements < 0 as ::core::ffi::c_int
    {
        if php_zend_type_core::ptr_is_present(key.is_null()) {
            _efree(key as *mut ::core::ffi::c_void);
        }
    } else {
        add_next_index_stringl(zdst, key, keylen as size_t);
        _efree(key as *mut ::core::ffi::c_void);
        redis_array_init_reply(&raw mut zele, elements as ::core::ffi::c_longlong);
        if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
            == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            loop {
                if !(i < elements) {
                    current_block = 17281240262373992796;
                    break;
                }
                if read_mbulk_header(redis_sock, &raw mut subele)
                    < 0 as ::core::ffi::c_int || subele != 2 as ::core::ffi::c_int
                {
                    zval_ptr_dtor_nogc(&raw mut zele);
                    current_block = 17071645579651844125;
                    break;
                } else {
                    redis_mbulk_reply_loop(
                        redis_sock,
                        &raw mut zele,
                        subele,
                        UNSERIALIZE_KEYS,
                    );
                    i += 1;
                }
            }
            match current_block {
                17071645579651844125 => {}
                _ => {
                    array_zip_values_and_scores(
                        redis_sock,
                        &raw mut zele,
                        SCORE_DECODE_DOUBLE,
                    );
                    current_block = 18153031941552419006;
                }
            }
        } else {
            redis_mbulk_reply_loop(redis_sock, &raw mut zele, elements, UNSERIALIZE_ALL);
            current_block = 18153031941552419006;
        }
        match current_block {
            17071645579651844125 => {}
            _ => {
                add_next_index_zval(zdst, &raw mut zele);
                return SUCCESS as ::core::ffi::c_int;
            }
        }
    }
    zval_ptr_dtor_nogc(zdst as *mut zval);
    (*zdst).u1.type_info = IS_FALSE as uint32_t;
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_mpop_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut elements: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if read_mbulk_header(redis_sock, &raw mut elements) == FAILURE as ::core::ffi::c_int
        || redis_read_mpop_response(redis_sock, &raw mut zret, elements, ctx)
            == FAILURE as ::core::ffi::c_int
    {
        res = FAILURE as ::core::ffi::c_int;
        zret.u1.type_info = IS_FALSE as uint32_t;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut zret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut zret,
        );
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_geosearch_response(
    mut zdst: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut elements: ::core::ffi::c_longlong,
    mut options: uintptr_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_sub: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_ele: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if elements < 0 as ::core::ffi::c_longlong
        && php_zend_type_core::value_is_nonzero((*redis_sock).null_mbulk_as_null as ::core::ffi::c_int)
    {
        (*zdst).u1.type_info = IS_NULL as uint32_t;
        return SUCCESS as ::core::ffi::c_int;
    }
    redis_array_init_reply(zdst, elements);
    if php_zend_type_core::value_is_zero(options) {
        redis_mbulk_reply_loop(
            redis_sock,
            zdst,
            elements as ::core::ffi::c_int,
            UNSERIALIZE_NONE,
        );
    } else {
        redis_array_init_reply(&raw mut z_multi_result, elements);
        if redis_read_multibulk_recursive(
            redis_sock,
            elements,
            0 as ::core::ffi::c_int,
            &raw mut z_multi_result,
        ) == FAILURE as ::core::ffi::c_int
        {
            current_block = 15946245418650447573;
        } else {
            let mut __ht: *const HashTable = z_multi_result.value.arr;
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
            loop {
                if !(php_zend_type_core::value_is_positive(_count)) {
                    current_block = 6669252993407410313;
                    break;
                }
                if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0)
                {
                    z_ele = _z;
                    if geosearch_cast(z_ele, options) == FAILURE as ::core::ffi::c_int {
                        current_block = 15946245418650447573;
                        break;
                    }
                    zv = zend_hash_index_find((*z_ele).value.arr, 0 as zend_ulong)
                        as *mut zval;
                    zkey = zval_get_string(zv as *mut zval);
                    zend_hash_index_del(
                        (*z_ele).value.arr as *mut HashTable,
                        0 as zend_ulong,
                    );
                    let mut __arr: *mut zend_array = zend_array_to_list(
                        (*z_ele).value.arr,
                    ) as *mut zend_array;
                    let mut __z: *mut zval = &raw mut z_sub;
                    (*__z).value.arr = __arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    add_assoc_zval_ex(
                        zdst,
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        &raw mut z_sub,
                    );
                    zend_string_release(zkey as *mut zend_string);
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            match current_block {
                15946245418650447573 => {}
                _ => {
                    zval_ptr_dtor_nogc(&raw mut z_multi_result);
                    current_block = 14763689060501151050;
                }
            }
        }
        match current_block {
            14763689060501151050 => {}
            _ => {
                zval_ptr_dtor_nogc(&raw mut z_multi_result);
                zval_ptr_dtor_nogc(zdst as *mut zval);
                return FAILURE as ::core::ffi::c_int;
            }
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_geosearch_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut elements: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut elements) < 0 as ::core::ffi::c_int
        || redis_read_geosearch_response(
            &raw mut zret,
            redis_sock,
            elements as ::core::ffi::c_longlong,
            ctx.c2rust_unnamed.ptr as uintptr_t,
        ) < 0 as ::core::ffi::c_int
    {
        zret.u1.type_info = IS_FALSE as uint32_t;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut zret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut zret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_client_trackinginfo_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut numElems: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    redis_array_init_reply(&raw mut z_ret, numElems as ::core::ffi::c_longlong);
    redis_read_multibulk_recursive(
        redis_sock,
        numElems as ::core::ffi::c_longlong,
        0 as ::core::ffi::c_int,
        &raw mut z_ret,
    );
    array_zip_values_and_scores(redis_sock, &raw mut z_ret, 0 as ::core::ffi::c_int);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_client_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        11 => {
            return redis_client_info_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        12 => {
            return redis_client_list_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        1 => {
            return redis_boolean_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        3 => {
            return redis_long_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        2 => {
            return redis_string_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        13 => {
            return redis_client_trackinginfo_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
unsafe extern "C" fn redis_hello_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut numElems: ::core::ffi::c_int = 0;
    if !(read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int) {
        redis_array_init_reply(&raw mut z_ret, numElems as ::core::ffi::c_longlong);
        if redis_read_multibulk_recursive(
            redis_sock,
            numElems as ::core::ffi::c_longlong,
            0 as ::core::ffi::c_int,
            &raw mut z_ret,
        ) != SUCCESS as ::core::ffi::c_int
            || array_zip_values_recursive(&raw mut z_ret)
                != SUCCESS as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut z_ret);
        } else {
            if php_zend_type_core::ptr_is_present((*redis_sock).hello.server.is_null()) {
                zend_string_release((*redis_sock).hello.server as *mut zend_string);
            }
            if zend_hash_str_exists(
                z_ret.value.arr,
                b"dragonfly_version\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                (*redis_sock).hello.server = zend_string_init(
                    b"dragonfly\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            } else {
                zv = zend_hash_str_find(
                    z_ret.value.arr,
                    b"server\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                        .wrapping_sub(1 as size_t),
                ) as *mut zval;
                (*redis_sock).hello.server = if php_zend_type_core::ptr_is_present(zv.is_null()) {
                    zval_get_string(zv as *mut zval)
                } else {
                    zend_empty_string as *mut zend_string
                };
            }
            if php_zend_type_core::ptr_is_present((*redis_sock).hello.version.is_null()) {
                zend_string_release((*redis_sock).hello.version as *mut zend_string);
            }
            zv = zend_hash_str_find(
                z_ret.value.arr,
                b"version\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as *mut zval;
            (*redis_sock).hello.version = if php_zend_type_core::ptr_is_present(zv.is_null()) {
                zval_get_string(zv as *mut zval)
            } else {
                zend_empty_string as *mut zend_string
            };
            zval_ptr_dtor_nogc(&raw mut z_ret);
            if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
                == REDIS_CTX_HELLO_SERVER as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __z: *mut zval = &raw mut z_ret;
                let mut __s: *mut zend_string = (*redis_sock).hello.server;
                (*__z).value.str_0 = __s as *mut zend_string;
                if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s).gc);
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
                == REDIS_CTX_HELLO_VERSION as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut __z_0: *mut zval = &raw mut z_ret;
                let mut __s_0: *mut zend_string = (*redis_sock).hello.version;
                (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
                } else {
                    zend_gc_addref(&raw mut (*__s_0).gc);
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
            } else {
                unreachable!();
            }
            if redis_sock_is_atomic(redis_sock) {
                let mut __z_1: *mut zval = return_value;
                let mut __zv: *mut zval = &raw mut z_ret;
                if !(zval_get_type(__zv) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    if 0 as ::core::ffi::c_int != 0 && 1 as ::core::ffi::c_int == 0 {
                        let mut _z1: *mut zval = __z_1;
                        let mut _z2: *const zval = __zv;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc).gc);
                        }
                    } else {
                        let mut _z1_0: *mut zval = __z_1;
                        let mut _z2_0: *const zval = __zv;
                        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                        (*_z1_0).value.counted = _gc_0;
                        (*_z1_0).u1.type_info = _t_0;
                    }
                } else {
                    let mut _z1_1: *mut zval = __z_1;
                    let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                    let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                    let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                    (*_z1_1).value.counted = _gc_1;
                    (*_z1_1).u1.type_info = _t_1;
                    if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc_1).gc);
                    }
                    if 1 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
                        zval_ptr_dtor(__zv as *mut zval);
                    }
                }
            } else {
                add_next_index_zval(z_tab, &raw mut z_ret);
            }
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_hello_server_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    static mut hello_ctx: RedisCmdCtx = RedisCmdCtx {
        c2rust_unnamed: C2RustUnnamed_15 {
            mode: REDIS_CTX_HELLO_SERVER,
        },
        dtor: None,
    };
    return redis_hello_response(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        hello_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_hello_version_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    static mut hello_ctx: RedisCmdCtx = RedisCmdCtx {
        c2rust_unnamed: C2RustUnnamed_15 {
            mode: REDIS_CTX_HELLO_VERSION,
        },
        dtor: None,
    };
    return redis_hello_response(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        hello_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_function_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut numElems: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    redis_array_init_reply(&raw mut z_ret, numElems as ::core::ffi::c_longlong);
    redis_read_multibulk_recursive(
        redis_sock,
        numElems as ::core::ffi::c_longlong,
        0 as ::core::ffi::c_int,
        &raw mut z_ret,
    );
    array_zip_values_recursive(&raw mut z_ret);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_function_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        1 => {
            return redis_boolean_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        2 => {
            return redis_string_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        15 => {
            return redis_function_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_command_info_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut numElems: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    redis_array_init_reply(&raw mut z_ret, numElems as ::core::ffi::c_longlong);
    redis_read_multibulk_recursive(
        redis_sock,
        numElems as ::core::ffi::c_longlong,
        1 as ::core::ffi::c_int,
        &raw mut z_ret,
    );
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_command_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        14 => {
            return redis_command_info_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        3 => {
            return redis_long_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        5 => {
            return redis_mbulk_reply_raw(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        8 => {
            return redis_read_variant_reply_strings(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_stream_messages(
    mut redis_sock: *mut RedisSock,
    mut count: ::core::ffi::c_int,
    mut z_ret: *mut zval,
) -> ::core::ffi::c_int {
    let mut z_message: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut mhdr: ::core::ffi::c_int = 0;
    let mut fields: ::core::ffi::c_int = 0;
    let mut id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idlen: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        id = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if read_mbulk_header(redis_sock, &raw mut mhdr) < 0 as ::core::ffi::c_int
            || mhdr != 2 as ::core::ffi::c_int
            || {
                id = redis_sock_read(redis_sock, &raw mut idlen);
                php_zend_type_core::ptr_is_absent(id.is_null())
            }
            || (read_mbulk_header(redis_sock, &raw mut fields) < 0 as ::core::ffi::c_int
                || fields > 0 as ::core::ffi::c_int
                    && fields % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
        {
            if php_zend_type_core::ptr_is_present(id.is_null()) {
                _efree(id as *mut ::core::ffi::c_void);
            }
            return -(1 as ::core::ffi::c_int);
        }
        if fields < 0 as ::core::ffi::c_int {
            add_assoc_null_ex(z_ret, id, idlen as size_t);
        } else {
            redis_array_init_reply(
                &raw mut z_message,
                fields as ::core::ffi::c_longlong,
            );
            if redis_mbulk_reply_loop(
                redis_sock,
                &raw mut z_message,
                fields,
                UNSERIALIZE_VALS,
            ) < 0 as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(&raw mut z_message);
                _efree(id as *mut ::core::ffi::c_void);
                return -(1 as ::core::ffi::c_int);
            }
            array_zip_values_and_scores(
                redis_sock,
                &raw mut z_message,
                SCORE_DECODE_NONE,
            );
            add_assoc_zval_ex(z_ret, id, idlen as size_t, &raw mut z_message);
        }
        _efree(id as *mut ::core::ffi::c_void);
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_xrange_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_messages: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut messages: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut messages) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return -(1 as ::core::ffi::c_int);
    }
    redis_array_init_reply(&raw mut z_messages, messages as ::core::ffi::c_longlong);
    if redis_read_stream_messages(redis_sock, messages, &raw mut z_messages)
        < 0 as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_messages);
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return -(1 as ::core::ffi::c_int);
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_messages;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_messages,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_stream_messages_multi(
    mut redis_sock: *mut RedisSock,
    mut count: ::core::ffi::c_int,
    mut z_streams: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut z_messages: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut shdr: ::core::ffi::c_int = 0;
    let mut messages: ::core::ffi::c_int = 0;
    let mut id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idlen: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    loop {
        if !(i < count) {
            current_block = 13536709405535804910;
            break;
        }
        id = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if read_mbulk_header(redis_sock, &raw mut shdr) < 0 as ::core::ffi::c_int
            || shdr != 2 as ::core::ffi::c_int
            || {
                id = redis_sock_read(redis_sock, &raw mut idlen);
                php_zend_type_core::ptr_is_absent(id.is_null())
            }
            || read_mbulk_header(redis_sock, &raw mut messages) < 0 as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_present(id.is_null()) {
                _efree(id as *mut ::core::ffi::c_void);
            }
            return -(1 as ::core::ffi::c_int);
        }
        redis_array_init_reply(&raw mut z_messages, messages as ::core::ffi::c_longlong);
        if redis_read_stream_messages(redis_sock, messages, &raw mut z_messages)
            < 0 as ::core::ffi::c_int
        {
            current_block = 6736505058583894182;
            break;
        }
        add_assoc_zval_ex(z_streams, id, idlen as size_t, &raw mut z_messages);
        _efree(id as *mut ::core::ffi::c_void);
        i += 1;
    }
    match current_block {
        13536709405535804910 => return 0 as ::core::ffi::c_int,
        _ => {
            _efree(id as *mut ::core::ffi::c_void);
            zval_ptr_dtor_nogc(&raw mut z_messages);
            return -(1 as ::core::ffi::c_int);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_xread_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut z_rv: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut streams: ::core::ffi::c_int = 0;
    if !(read_mbulk_header(redis_sock, &raw mut streams) < 0 as ::core::ffi::c_int) {
        if streams == -(1 as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero((*redis_sock).null_mbulk_as_null as ::core::ffi::c_int)
        {
            z_rv.u1.type_info = IS_NULL as uint32_t;
            current_block = 14523784380283086299;
        } else {
            redis_array_init_reply(&raw mut z_rv, streams as ::core::ffi::c_longlong);
            if redis_read_stream_messages_multi(redis_sock, streams, &raw mut z_rv)
                < 0 as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(&raw mut z_rv);
                current_block = 12981154074836957823;
            } else {
                current_block = 14523784380283086299;
            }
        }
        match current_block {
            12981154074836957823 => {}
            _ => {
                if redis_sock_is_atomic(redis_sock) {
                    let mut _z1: *mut zval = return_value;
                    let mut _z2: *const zval = &raw mut z_rv;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                } else {
                    zend_hash_next_index_insert_new(
                        (*z_tab).value.arr as *mut HashTable,
                        &raw mut z_rv,
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn redis_read_xclaim_ids(
    mut redis_sock: *mut RedisSock,
    mut count: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> ::core::ffi::c_int {
    let mut z_msg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut fields: ::core::ffi::c_int = 0;
    let mut idlen: ::core::ffi::c_int = 0;
    let mut li: ::core::ffi::c_longlong = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        id = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut li)
            < 0 as ::core::ffi::c_int
            || type_0 as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
                && type_0 as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
            || type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
                && (li <= 0 as ::core::ffi::c_longlong
                    || li > INT_MAX as ::core::ffi::c_longlong)
        {
            return -(1 as ::core::ffi::c_int);
        }
        if type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int {
            id = redis_sock_read_bulk_reply(redis_sock, li as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(id.is_null()) {
                return -(1 as ::core::ffi::c_int);
            }
            add_next_index_stringl(rv, id, li as size_t);
            _efree(id as *mut ::core::ffi::c_void);
        } else {
            if li != 2 as ::core::ffi::c_longlong
                || {
                    id = redis_sock_read(redis_sock, &raw mut idlen);
                    php_zend_type_core::ptr_is_absent(id.is_null())
                }
                || (read_mbulk_header(redis_sock, &raw mut fields)
                    < 0 as ::core::ffi::c_int
                    || fields % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            {
                if php_zend_type_core::ptr_is_present(id.is_null()) {
                    _efree(id as *mut ::core::ffi::c_void);
                }
                return -(1 as ::core::ffi::c_int);
            }
            redis_array_init_reply(&raw mut z_msg, fields as ::core::ffi::c_longlong);
            if redis_mbulk_reply_loop(
                redis_sock,
                &raw mut z_msg,
                fields,
                UNSERIALIZE_VALS,
            ) < 0 as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(&raw mut z_msg);
                _efree(id as *mut ::core::ffi::c_void);
                return -(1 as ::core::ffi::c_int);
            }
            array_zip_values_and_scores(redis_sock, &raw mut z_msg, SCORE_DECODE_NONE);
            add_assoc_zval_ex(rv, id, idlen as size_t, &raw mut z_msg);
            _efree(id as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_xclaim_reply(
    mut redis_sock: *mut RedisSock,
    mut count: ::core::ffi::c_int,
    mut is_xautoclaim: ::core::ffi::c_int,
    mut rv: *mut zval,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut z_msgs: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut id: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut id_len: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut messages: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(is_xautoclaim)
        && (count != 2 as ::core::ffi::c_int && count != 3 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*rv).u1.type_info = IS_UNDEF as uint32_t;
    if php_zend_type_core::value_is_nonzero(is_xautoclaim) {
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut id_len)
            < 0 as ::core::ffi::c_int
            || type_0 as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        {
            current_block = 14940555023869016465;
        } else {
            id = redis_sock_read_bulk_reply(redis_sock, id_len as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(id.is_null()) {
                current_block = 14940555023869016465;
            } else if read_mbulk_header(redis_sock, &raw mut messages)
                < 0 as ::core::ffi::c_int
            {
                current_block = 14940555023869016465;
            } else {
                current_block = 1841672684692190573;
            }
        }
    } else {
        messages = count;
        current_block = 1841672684692190573;
    }
    match current_block {
        1841672684692190573 => {
            redis_array_init_reply(&raw mut z_msgs, messages as ::core::ffi::c_longlong);
            if !(redis_read_xclaim_ids(redis_sock, messages, &raw mut z_msgs)
                < 0 as ::core::ffi::c_int)
            {
                if php_zend_type_core::value_is_nonzero(is_xautoclaim) {
                    let mut z_deleted: zval = _zval_struct {
                        value: _zend_value {
                            lval: 0 as ::core::ffi::c_int as zend_long,
                        },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    if count == 3 as ::core::ffi::c_int
                        && redis_sock_read_multibulk_reply_zval(
                                redis_sock,
                                &raw mut z_deleted,
                            )
                            .is_null()
                    {
                        current_block = 14940555023869016465;
                    } else {
                        redis_array_init_reply(rv, count as ::core::ffi::c_longlong);
                        add_next_index_stringl(rv, id, id_len as size_t);
                        add_next_index_zval(rv, &raw mut z_msgs);
                        if count == 3 as ::core::ffi::c_int {
                            add_next_index_zval(rv, &raw mut z_deleted);
                        }
                        _efree(id as *mut ::core::ffi::c_void);
                        current_block = 1608152415753874203;
                    }
                } else {
                    let mut _z1: *mut zval = rv;
                    let mut _z2: *const zval = &raw mut z_msgs;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    current_block = 1608152415753874203;
                }
                match current_block {
                    14940555023869016465 => {}
                    _ => return 0 as ::core::ffi::c_int,
                }
            }
        }
        _ => {}
    }
    zval_ptr_dtor_nogc(&raw mut z_msgs);
    zval_ptr_dtor_nogc(rv as *mut zval);
    if php_zend_type_core::ptr_is_present(id.is_null()) {
        _efree(id as *mut ::core::ffi::c_void);
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn redis_xclaim_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut count: ::core::ffi::c_int = 0;
    if !(read_mbulk_header(redis_sock, &raw mut count) < 0 as ::core::ffi::c_int) {
        if !(redis_read_xclaim_reply(
            redis_sock,
            count,
            (ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
                == REDIS_CTX_XAUTOCLAIM as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int,
            &raw mut z_ret,
        ) < 0 as ::core::ffi::c_int)
        {
            if redis_sock_is_atomic(redis_sock) {
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = &raw mut z_ret;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
            } else {
                zend_hash_next_index_insert_new(
                    (*z_tab).value.arr as *mut HashTable,
                    &raw mut z_ret,
                );
            }
            return 0 as ::core::ffi::c_int;
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn redis_read_xinfo_response_depth(
    mut redis_sock: *mut RedisSock,
    mut z_ret: *mut zval,
    mut elements: ::core::ffi::c_int,
    mut depth: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut li: ::core::ffi::c_longlong = 0;
    i = 0 as ::core::ffi::c_int;
    loop {
        if !(i < elements) {
            current_block = 6417057564578538666;
            break;
        }
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut li)
            < 0 as ::core::ffi::c_int
        {
            current_block = 382857035346003898;
            break;
        }
        match type_0 as ::core::ffi::c_int {
            36 => {
                data = redis_sock_read_bulk_reply(redis_sock, li as ::core::ffi::c_int);
                if php_zend_type_core::ptr_is_absent(data.is_null()) {
                    if php_zend_type_core::ptr_is_absent(key.is_null()) {
                        current_block = 382857035346003898;
                        break;
                    }
                    add_assoc_null_ex(z_ret, key, len as size_t);
                    _efree(key as *mut ::core::ffi::c_void);
                    key = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else if php_zend_type_core::ptr_is_present(key.is_null()) {
                    add_assoc_stringl_ex(z_ret, key, len as size_t, data, li as size_t);
                    _efree(data as *mut ::core::ffi::c_void);
                    _efree(key as *mut ::core::ffi::c_void);
                    key = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else {
                    key = data;
                    len = li as ::core::ffi::c_int;
                }
            }
            58 => {
                if php_zend_type_core::ptr_is_present(key.is_null()) {
                    redis_zval_long_long(&raw mut zv, li);
                    add_assoc_zval_ex(z_ret, key, len as size_t, &raw mut zv);
                    _efree(key as *mut ::core::ffi::c_void);
                    key = ::core::ptr::null_mut::<::core::ffi::c_char>();
                } else {
                    len = zend_spprintf(
                        &raw mut key,
                        0 as size_t,
                        b"%lld\0" as *const u8 as *const ::core::ffi::c_char,
                        li,
                    ) as ::core::ffi::c_int;
                }
            }
            42 => {
                if depth >= REDIS_REPLY_MAX_DEPTH {
                    redis_reply_depth_exceeded(redis_sock);
                    current_block = 382857035346003898;
                    break;
                } else {
                    redis_array_init_reply(&raw mut zv, li);
                    if redis_read_xinfo_response_depth(
                        redis_sock,
                        &raw mut zv,
                        li as ::core::ffi::c_int,
                        depth + 1 as ::core::ffi::c_int,
                    ) != SUCCESS as ::core::ffi::c_int
                    {
                        zval_ptr_dtor_nogc(&raw mut zv);
                        current_block = 382857035346003898;
                        break;
                    } else if php_zend_type_core::ptr_is_present(key.is_null()) {
                        add_assoc_zval_ex(z_ret, key, len as size_t, &raw mut zv);
                        _efree(key as *mut ::core::ffi::c_void);
                        key = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    } else if add_next_index_zval(z_ret, &raw mut zv)
                        as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
                    {
                        zval_ptr_dtor_nogc(&raw mut zv);
                    }
                }
            }
            _ => {
                current_block = 382857035346003898;
                break;
            }
        }
        i += 1;
    }
    match current_block {
        382857035346003898 => {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            return FAILURE as ::core::ffi::c_int;
        }
        _ => {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            return SUCCESS as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_xinfo_response(
    mut redis_sock: *mut RedisSock,
    mut z_ret: *mut zval,
    mut elements: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return redis_read_xinfo_response_depth(
        redis_sock,
        z_ret,
        elements,
        1 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_vinfo_response(
    mut redis_sock: *mut RedisSock,
    mut z_ret: *mut zval,
    mut count: ::core::ffi::c_longlong,
) -> ::core::ffi::c_int {
    let mut kbuf: [::core::ffi::c_char; 256] = [0; 256];
    let mut vbuf: [::core::ffi::c_char; 256] = [0; 256];
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut klen: size_t = 0;
    let mut vlen: size_t = 0;
    let mut lval: ::core::ffi::c_longlong = 0;
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if count < 0 as ::core::ffi::c_longlong
        || count % 2 as ::core::ffi::c_longlong != 0 as ::core::ffi::c_longlong
        || zval_get_type(z_ret) as ::core::ffi::c_int != IS_ARRAY
    {
        zend_error_noreturn(
            E_ERROR,
            b"Internal vinfo handler error\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut i: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    while i < count {
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut lval)
            < 0 as ::core::ffi::c_int
            || type_0 as ::core::ffi::c_int != TYPE_LINE as ::core::ffi::c_int
            || redis_sock_gets(
                redis_sock,
                &raw mut kbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                    as ::core::ffi::c_int,
                &raw mut klen,
            ) < 0 as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut lval)
            < 0 as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        match type_0 as ::core::ffi::c_int {
            43 => {
                if redis_sock_gets(
                    redis_sock,
                    &raw mut vbuf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                        as ::core::ffi::c_int,
                    &raw mut vlen,
                ) < 0 as ::core::ffi::c_int
                {
                    return FAILURE as ::core::ffi::c_int;
                }
                add_assoc_stringl_ex(
                    z_ret,
                    &raw mut kbuf as *mut ::core::ffi::c_char,
                    klen,
                    &raw mut vbuf as *mut ::core::ffi::c_char,
                    vlen,
                );
            }
            58 => {
                redis_zval_long_long(&raw mut zv, lval);
                add_assoc_zval_ex(
                    z_ret,
                    &raw mut kbuf as *mut ::core::ffi::c_char,
                    klen,
                    &raw mut zv,
                );
            }
            _ => return FAILURE as ::core::ffi::c_int,
        }
        i += 2 as ::core::ffi::c_longlong;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_vinfo_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut count: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut count) < 0 as ::core::ffi::c_int
        || count < 0 as ::core::ffi::c_int
        || count % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
    {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    redis_array_init_reply(
        &raw mut z_ret,
        (count / 2 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
    );
    if redis_read_vinfo_response(
        redis_sock,
        &raw mut z_ret,
        count as ::core::ffi::c_longlong,
    ) != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_vemb_response(
    mut redis_sock: *mut RedisSock,
    mut z_ret: *mut zval,
    mut count: ::core::ffi::c_longlong,
) -> ::core::ffi::c_int {
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut kbuf: [::core::ffi::c_char; 256] = [0; 256];
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut klen: size_t = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    let mut tlen: ::core::ffi::c_longlong = 0;
    if count < 0 as ::core::ffi::c_longlong
        || zval_get_type(z_ret) as ::core::ffi::c_int != IS_ARRAY
    {
        zend_error_noreturn(
            E_ERROR,
            b"Internal vemb handler error\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut i: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    while i < count {
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut tlen)
            < 0 as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        if type_0 as ::core::ffi::c_int == TYPE_LINE as ::core::ffi::c_int {
            if redis_sock_gets(
                redis_sock,
                &raw mut kbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                    as ::core::ffi::c_int,
                &raw mut klen,
            ) < 0 as ::core::ffi::c_int
            {
                return FAILURE as ::core::ffi::c_int;
            }
            add_next_index_stringl(
                z_ret,
                &raw mut kbuf as *mut ::core::ffi::c_char,
                klen,
            );
        } else if type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int {
            str = redis_sock_read_bulk_reply(redis_sock, tlen as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(str.is_null()) {
                return FAILURE as ::core::ffi::c_int;
            }
            if is_numeric_string(
                str,
                tlen as size_t,
                ::core::ptr::null_mut::<zend_long>(),
                &raw mut dval,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int == IS_DOUBLE
            {
                add_next_index_double(z_ret, dval);
            } else {
                add_next_index_stringl(z_ret, str, tlen as size_t);
            }
            _efree(str as *mut ::core::ffi::c_void);
        } else {
            return FAILURE as ::core::ffi::c_int
        }
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_vemb_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut count: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut count) < 0 as ::core::ffi::c_int
        || count < 1 as ::core::ffi::c_int
    {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    redis_array_init_reply(&raw mut z_ret, count as ::core::ffi::c_longlong);
    if redis_read_vemb_response(
        redis_sock,
        &raw mut z_ret,
        count as ::core::ffi::c_longlong,
    ) != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_vlinks_response(
    mut redis_sock: *mut RedisSock,
    mut z_ret: *mut zval,
    mut elements: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut z_ele: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut links: ::core::ffi::c_int = 0;
    redis_array_init_reply(z_ret, elements);
    i = 0 as ::core::ffi::c_longlong;
    while i < elements {
        if read_mbulk_header(redis_sock, &raw mut links) < 0 as ::core::ffi::c_int {
            return FAILURE as ::core::ffi::c_int;
        }
        redis_array_init_reply(&raw mut z_ele, links as ::core::ffi::c_longlong);
        redis_mbulk_reply_loop(redis_sock, &raw mut z_ele, links, UNSERIALIZE_KEYS);
        if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
            == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            array_zip_values_and_scores(redis_sock, &raw mut z_ele, SCORE_DECODE_DOUBLE);
        }
        add_next_index_zval(z_ret, &raw mut z_ele);
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_vlinks_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut elements: ::core::ffi::c_int = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    z_ret.u1.type_info = IS_FALSE as uint32_t;
    if !(read_mbulk_header(redis_sock, &raw mut elements) < 0 as ::core::ffi::c_int) {
        if elements < 0 as ::core::ffi::c_int {
            if redis_sock_is_atomic(redis_sock) {
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = &raw mut z_ret;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
            } else {
                zend_hash_next_index_insert_new(
                    (*z_tab).value.arr as *mut HashTable,
                    &raw mut z_ret,
                );
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        if !(redis_read_vlinks_response(
            redis_sock,
            &raw mut z_ret,
            elements as ::core::ffi::c_longlong,
            ctx,
        ) != SUCCESS as ::core::ffi::c_int)
        {
            if redis_sock_is_atomic(redis_sock) {
                let mut _z1_0: *mut zval = return_value;
                let mut _z2_0: *const zval = &raw mut z_ret;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
            } else {
                zend_hash_next_index_insert_new(
                    (*z_tab).value.arr as *mut HashTable,
                    &raw mut z_ret,
                );
            }
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_ret);
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_deserialize_vgetattr_reply(
    mut zret: *mut zval,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    if php_json_decode(
        zret,
        str,
        len,
        1 as ::core::ffi::c_int != 0,
        PHP_JSON_PARSER_DEFAULT_DEPTH as zend_long,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to deserialize attributes\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_vgetattr_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut attr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    attr = redis_sock_read(redis_sock, &raw mut len);
    if php_zend_type_core::ptr_is_absent(attr.is_null()) {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if len == 0 as ::core::ffi::c_int {
        z_ret.u1.type_info = IS_FALSE as uint32_t;
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DECODE_JSON as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if redis_deserialize_vgetattr_reply(&raw mut z_ret, attr, len as size_t)
            != SUCCESS as ::core::ffi::c_int
        {
            let mut __z: *mut zval = &raw mut z_ret;
            let mut __s: *mut zend_string = zend_string_init(
                attr,
                len as size_t,
                0 as ::core::ffi::c_int != 0,
            ) as *mut zend_string;
            (*__z).value.str_0 = __s as *mut zend_string;
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
    } else {
        let mut __z_0: *mut zval = &raw mut z_ret;
        let mut __s_0: *mut zend_string = zend_string_init(
            attr,
            len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    _efree(attr as *mut ::core::ffi::c_void);
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_xinfo_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut elements: ::core::ffi::c_int = 0;
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_VARIANT_STRINGS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_read_variant_reply_strings(
            execute_data,
            return_value,
            redis_sock,
            z_tab,
            ctx,
        );
    }
    if read_mbulk_header(redis_sock, &raw mut elements) == SUCCESS as ::core::ffi::c_int
    {
        redis_array_init_reply(&raw mut z_ret, elements as ::core::ffi::c_longlong);
        if redis_read_xinfo_response(redis_sock, &raw mut z_ret, elements)
            == SUCCESS as ::core::ffi::c_int
        {
            if redis_sock_is_atomic(redis_sock) {
                let mut _z1: *mut zval = return_value;
                let mut _z2: *const zval = &raw mut z_ret;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
            } else {
                zend_hash_next_index_insert_new(
                    (*z_tab).value.arr as *mut HashTable,
                    &raw mut z_ret,
                );
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        zval_ptr_dtor_nogc(&raw mut z_ret);
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
    } else {
        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_acl_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        4 => {
            return redis_read_variant_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        1 => {
            return redis_boolean_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        2 => {
            return redis_string_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        3 => {
            return redis_long_response(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        9 => {
            return redis_acl_getuser_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        10 => {
            return redis_acl_log_reply(
                execute_data,
                return_value,
                redis_sock,
                z_tab,
                redis_empty_ctx,
            );
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_acl_log_reply(
    mut redis_sock: *mut RedisSock,
    mut zret: *mut zval,
    mut count: ::core::ffi::c_long,
) -> ::core::ffi::c_int {
    let mut zsub: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut nsub: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_long) < count {
        if read_mbulk_header(redis_sock, &raw mut nsub) < 0 as ::core::ffi::c_int
            || nsub % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        redis_array_init_reply(&raw mut zsub, nsub as ::core::ffi::c_longlong);
        if redis_mbulk_reply_zipped_raw_variant(redis_sock, &raw mut zsub, nsub)
            == FAILURE as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut zsub);
            return FAILURE as ::core::ffi::c_int;
        }
        add_next_index_zval(zret, &raw mut zsub);
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_acl_getuser_reply(
    mut redis_sock: *mut RedisSock,
    mut zret: *mut zval,
    mut count: ::core::ffi::c_long,
) -> ::core::ffi::c_int {
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut vlen: ::core::ffi::c_longlong = 0;
    let mut klen: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_long) < count {
        key = redis_sock_read(redis_sock, &raw mut klen);
        if php_zend_type_core::ptr_is_absent(key.is_null())
            || redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut vlen)
                < 0 as ::core::ffi::c_int
            || type_0 as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
                && type_0 as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
            || vlen > INT_MAX as ::core::ffi::c_longlong
        {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            return FAILURE as ::core::ffi::c_int;
        }
        if type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int {
            val = redis_sock_read_bulk_reply(redis_sock, vlen as ::core::ffi::c_int);
            if php_zend_type_core::ptr_is_absent(val.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
                return FAILURE as ::core::ffi::c_int;
            }
            add_assoc_stringl_ex(zret, key, klen as size_t, val, vlen as size_t);
            _efree(val as *mut ::core::ffi::c_void);
        } else {
            redis_array_init_reply(&raw mut zv, vlen);
            redis_mbulk_reply_loop(
                redis_sock,
                &raw mut zv,
                vlen as ::core::ffi::c_int,
                UNSERIALIZE_NONE,
            );
            add_assoc_zval_ex(zret, key, klen as size_t, &raw mut zv);
        }
        _efree(key as *mut ::core::ffi::c_void);
        i += 2 as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_acl_custom_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
    mut cb: Option<
        unsafe extern "C" fn(
            *mut RedisSock,
            *mut zval,
            ::core::ffi::c_long,
        ) -> ::core::ffi::c_int,
    >,
) -> ::core::ffi::c_int {
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut res: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut len: ::core::ffi::c_longlong = 0;
    if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut len)
        == 0 as ::core::ffi::c_int
        && type_0 as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
    {
        redis_array_init_reply(&raw mut zret, len);
        res = cb
            .expect(
                "non-null function pointer",
            )(redis_sock, &raw mut zret, len as ::core::ffi::c_long);
        if res == FAILURE as ::core::ffi::c_int {
            zval_ptr_dtor_nogc(&raw mut zret);
            zret.u1.type_info = IS_FALSE as uint32_t;
        }
    } else {
        zret.u1.type_info = IS_FALSE as uint32_t;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut zret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut zret,
        );
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn redis_acl_getuser_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_acl_custom_reply(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        ctx,
        Some(
            redis_read_acl_getuser_reply
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_long,
                ) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_acl_log_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_acl_custom_reply(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        ctx,
        Some(
            redis_read_acl_log_reply
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_long,
                ) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_zipped_raw(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_mbulk_reply_zipped(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        UNSERIALIZE_NONE,
        SCORE_DECODE_NONE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_zipped_keys_int(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_mbulk_reply_zipped(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        UNSERIALIZE_KEYS,
        SCORE_DECODE_INT,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_zipped_keys_dbl(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_mbulk_reply_zipped(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        UNSERIALIZE_KEYS,
        SCORE_DECODE_DOUBLE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_zipped_vals(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return redis_mbulk_reply_zipped(
        execute_data,
        return_value,
        redis_sock,
        z_tab,
        UNSERIALIZE_VALS,
        SCORE_DECODE_NONE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_1_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut ret: zend_bool = 0 as ::core::ffi::c_int != 0;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_present(response.is_null()) {
        ret = *response.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '1' as i32;
        _efree(response as *mut ::core::ffi::c_void);
    }
    if redis_sock_is_atomic(redis_sock) {
        (*return_value).u1.type_info = (if php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
    } else {
        add_next_index_bool(z_tab, ret as bool);
    }
    return if php_zend_type_core::value_is_nonzero(ret as ::core::ffi::c_int) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
unsafe extern "C" fn redis_bulk_resp_to_zval(
    mut redis_sock: *mut RedisSock,
    mut zdst: *mut zval,
    mut dstlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    resp = redis_sock_read(redis_sock, &raw mut len);
    if php_zend_type_core::ptr_is_present(dstlen.is_null()) {
        *dstlen = len;
    }
    if php_zend_type_core::ptr_is_absent(resp.is_null()) {
        (*zdst).u1.type_info = IS_FALSE as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    }
    redis_unpack(redis_sock, resp, len, zdst);
    _efree(resp as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_string_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut ret: ::core::ffi::c_int = 0;
    ret = redis_bulk_resp_to_zval(
        redis_sock,
        &raw mut zret,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut zret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut zret,
        );
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn redis_bulk_withmeta_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut zret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zbulk: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut len: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    ret = redis_bulk_resp_to_zval(redis_sock, &raw mut zbulk, &raw mut len);
    redis_with_metadata(&raw mut zret, &raw mut zbulk, len as zend_long);
    if redis_sock_is_atomic(redis_sock) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut zret;
        if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if 0 as ::core::ffi::c_int != 0 && 1 as ::core::ffi::c_int == 0 {
                let mut _z1: *mut zval = __z;
                let mut _z2: *const zval = __zv;
                let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                let mut _t: uint32_t = (*_z2).u1.type_info;
                (*_z1).value.counted = _gc;
                (*_z1).u1.type_info = _t;
                if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc).gc);
                }
            } else {
                let mut _z1_0: *mut zval = __z;
                let mut _z2_0: *const zval = __zv;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
            }
        } else {
            let mut _z1_1: *mut zval = __z;
            let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
            let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
            let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
            (*_z1_1).value.counted = _gc_1;
            (*_z1_1).u1.type_info = _t_1;
            if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc_1).gc);
            }
            if 1 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
                zval_ptr_dtor(__zv as *mut zval);
            }
        }
    } else {
        add_next_index_zval(z_tab, &raw mut zret);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn redis_ping_response(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    response = redis_sock_read(redis_sock, &raw mut response_len);
    if php_zend_type_core::ptr_is_absent(response.is_null()) {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            response,
            response_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        add_next_index_stringl(z_tab, response, response_len as size_t);
    }
    _efree(response as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_configure(
    mut redis_sock: *mut RedisSock,
    mut opts: *mut HashTable,
) -> ::core::ffi::c_int {
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut __ht: *const HashTable = opts;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zkey = __key;
            val = _z;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                if (zval_get_type(val) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long != 0
                {
                    val = &raw mut (*(*val).value.ref_0).val as *mut zval;
                }
                if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"host\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_STRING {
                        zend_value_error(
                            b"Invalid host\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    if php_zend_type_core::ptr_is_present((*redis_sock).host.is_null()) {
                        zend_string_release((*redis_sock).host as *mut zend_string);
                    }
                    (*redis_sock).host = zval_get_string(val as *mut zval);
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"port\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG {
                        zend_value_error(
                            b"Invalid port\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).port = zval_get_long(val) as ::core::ffi::c_int;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"connectTimeout\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG
                        && zval_get_type(val) as ::core::ffi::c_int != IS_DOUBLE
                    {
                        zend_value_error(
                            b"Invalid connect timeout\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).timeout = zval_get_double(val);
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"readTimeout\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG
                        && zval_get_type(val) as ::core::ffi::c_int != IS_DOUBLE
                    {
                        zend_value_error(
                            b"Invalid read timeout\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).read_timeout = zval_get_double(val);
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"persistent\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int == IS_STRING {
                        if php_zend_type_core::ptr_is_present((*redis_sock).persistent_id.is_null()) {
                            zend_string_release(
                                (*redis_sock).persistent_id as *mut zend_string,
                            );
                        }
                        (*redis_sock).persistent_id = zval_get_string(val as *mut zval);
                        (*redis_sock).persistent = 1 as ::core::ffi::c_int != 0;
                    } else {
                        (*redis_sock).persistent = zend_is_true(val) as zend_bool;
                    }
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"maxRetries\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG
                        || php_zend_type_core::value_is_negative((*val).value.lval)
                    {
                        zend_value_error(
                            b"Max retries must be a non-negative integer\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).max_retries = zval_get_long(val) as ::core::ffi::c_int;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"retryInterval\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG
                        && zval_get_type(val) as ::core::ffi::c_int != IS_DOUBLE
                    {
                        zend_value_error(
                            b"Invalid retry interval\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).retry_interval = zval_get_long(val)
                        as ::core::ffi::c_long;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if redis_sock_set_context_zval(redis_sock, val)
                        != SUCCESS as ::core::ffi::c_int
                    {
                        zend_value_error(
                            b"Invalid SSL context options\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"auth\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_STRING
                        && zval_get_type(val) as ::core::ffi::c_int != IS_ARRAY
                    {
                        zend_value_error(
                            b"Invalid auth credentials\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    redis_sock_set_auth_zval(redis_sock, val);
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"database\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if zval_get_type(val) as ::core::ffi::c_int != IS_LONG
                        || php_zend_type_core::value_is_negative((*val).value.lval)
                        || (*val).value.lval > INT_MAX as zend_long
                    {
                        zend_value_error(
                            b"Invalid database number\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).dbNumber = (*val).value.lval as ::core::ffi::c_long;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"backoff\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    if redis_sock_set_backoff(redis_sock, val)
                        != SUCCESS as ::core::ffi::c_int
                    {
                        zend_value_error(
                            b"Invalid backoff options\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Skip unknown option '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_create(
    mut type_0: RedisSockType,
    mut host: *const ::core::ffi::c_char,
    mut host_len: ::core::ffi::c_int,
    mut port: ::core::ffi::c_int,
    mut timeout: ::core::ffi::c_double,
    mut read_timeout: ::core::ffi::c_double,
    mut persistent: ::core::ffi::c_int,
    mut persistent_id: *const ::core::ffi::c_char,
    mut retry_interval: ::core::ffi::c_long,
) -> *mut RedisSock {
    let mut redis_sock: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    redis_sock = _ecalloc(1 as size_t, ::core::mem::size_of::<RedisSock>() as size_t)
        as *mut RedisSock;
    (*redis_sock).type_0 = type_0;
    (*redis_sock).host = zend_string_init(
        host,
        host_len as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*redis_sock).status = REDIS_SOCK_STATUS_DISCONNECTED;
    (*redis_sock).retry_interval = retry_interval * 1000 as ::core::ffi::c_long;
    (*redis_sock).max_retries = 10 as ::core::ffi::c_int;
    redis_initialize_backoff(
        &raw mut (*redis_sock).backoff,
        (*redis_sock).retry_interval as ::core::ffi::c_ulong,
    );
    (*redis_sock).persistent = php_zend_type_core::value_is_nonzero(persistent);
    if php_zend_type_core::value_is_nonzero(persistent) && php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        (*redis_sock).persistent_id = zend_string_init(
            persistent_id,
            strlen(persistent_id),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    (*redis_sock).port = port;
    (*redis_sock).timeout = timeout;
    (*redis_sock).read_timeout = read_timeout;
    (*redis_sock).serializer = REDIS_SERIALIZER_NONE;
    (*redis_sock).compression = REDIS_COMPRESSION_NONE;
    (*redis_sock).mode = ATOMIC as ::core::ffi::c_short;
    return redis_sock;
}
unsafe extern "C" fn redis_uniqid(
    mut buf: *mut ::core::ffi::c_char,
    mut buflen: size_t,
) -> ::core::ffi::c_int {
    static mut counter: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    gettimeofday(&raw mut tv, NULL_2);
    let fresh1 = counter;
    counter = counter.wrapping_add(1);
    return ap_php_snprintf(
        buf,
        buflen,
        b"phpredis:%08lx%05lx:%08lx\0" as *const u8 as *const ::core::ffi::c_char,
        tv.tv_sec,
        tv.tv_usec,
        fresh1,
    );
}
unsafe extern "C" fn redis_stream_liveness_check(
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    return if _php_stream_set_option(
        stream,
        12 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) == PHP_STREAM_OPTION_RETURN_OK
    {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
unsafe extern "C" fn redis_stream_fd_for_select(
    mut stream: *mut php_stream,
) -> php_socket_t {
    let mut fd: php_socket_t = 0;
    let mut flags: ::core::ffi::c_int = 0;
    flags = PHP_STREAM_AS_FD_FOR_SELECT | PHP_STREAM_CAST_INTERNAL;
    if _php_stream_cast(
        stream,
        flags,
        &raw mut fd as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        return -(1 as php_socket_t);
    }
    return fd;
}
unsafe extern "C" fn redis_detect_dirty_config() -> ::core::ffi::c_int {
    let val: ::core::ffi::c_int = zend_ini_long(
        b"redis.pconnect.pool_detect_dirty\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    if val >= 0 as ::core::ffi::c_int && val <= 2 as ::core::ffi::c_int {
        return val
    } else if val > 2 as ::core::ffi::c_int {
        return 2 as ::core::ffi::c_int
    } else {
        return 0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn redis_pool_poll_timeout() -> ::core::ffi::c_int {
    let val: ::core::ffi::c_int = zend_ini_long(
        b"redis.pconnect.pool_poll_timeout\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    if val >= 0 as ::core::ffi::c_int {
        return val;
    }
    return 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn redis_poll_fd_set(
    mut pfd: *mut php_pollfd,
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
) {
    (*pfd).fd = fd as ::core::ffi::c_int;
    (*pfd).events = events as ::core::ffi::c_short;
    (*pfd).revents = 0 as ::core::ffi::c_short;
}
unsafe extern "C" fn redis_stream_detect_dirty(
    mut stream: *mut php_stream,
) -> ::core::ffi::c_int {
    let mut fd: php_socket_t = 0;
    let mut pfd: php_pollfd = pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    };
    let mut rv: ::core::ffi::c_int = 0;
    let mut action: ::core::ffi::c_int = 0;
    action = redis_detect_dirty_config();
    if action == 0 as ::core::ffi::c_int {
        return SUCCESS as ::core::ffi::c_int;
    }
    if (*stream).readpos < (*stream).writepos {
        if action == 1 as ::core::ffi::c_int {
            return FAILURE as ::core::ffi::c_int;
        }
        let offset: zend_off_t = (*stream).writepos - (*stream).readpos;
        if _php_stream_seek(stream, offset, 1 as ::core::ffi::c_int)
            == FAILURE as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
    }
    fd = redis_stream_fd_for_select(stream);
    if fd == -(1 as ::core::ffi::c_int) {
        return FAILURE as ::core::ffi::c_int;
    }
    redis_poll_fd_set(&raw mut pfd, fd, PHP_POLLREADABLE);
    rv = poll(&raw mut pfd, 1 as nfds_t, redis_pool_poll_timeout());
    return if rv == 0 as ::core::ffi::c_int {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_gets_silent(
    mut redis_sock: *mut RedisSock,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: ::core::ffi::c_int,
    mut line_size: *mut size_t,
) -> ::core::ffi::c_int {
    if redis_sock_get_line(redis_sock, buf, buf_size as size_t, line_size).is_null()
        || *line_size < 2 as size_t
        || memcmp(
            buf.offset(*line_size as isize).offset(-(2 as ::core::ffi::c_int as isize))
                as *const ::core::ffi::c_void,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) != 0 as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    *line_size = (*line_size).wrapping_sub(2 as size_t);
    *buf.offset(*line_size as isize) = '\0' as i32 as ::core::ffi::c_char;
    return SUCCESS as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn redis_check_echo_response(
    mut redis_sock: *mut RedisSock,
    mut hdr: *const ::core::ffi::c_char,
    mut id: *const ::core::ffi::c_char,
    mut idlen: size_t,
) -> zend_bool {
    let mut buf: [::core::ffi::c_char; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut len: size_t = 0;
    if (*redis_sock).type_0 as ::core::ffi::c_uint
        == REDIS_SOCK_SENTINEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return redis_strncmp(
            hdr,
            b"-ERR unknown command\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int && !strstr(hdr, id).is_null();
    }
    return *hdr as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
        && atoi(hdr.offset(1 as ::core::ffi::c_int as isize)) as size_t == idlen
        && redis_sock_gets_silent(
            redis_sock,
            &raw mut buf as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 256]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            &raw mut len,
        ) == SUCCESS as ::core::ffi::c_int
        && redis_strncmp(&raw mut buf as *mut ::core::ffi::c_char, id, idlen)
            == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_sock_check_liveness(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut id: [::core::ffi::c_char; 64] = [0; 64];
    let mut inbuf: [::core::ffi::c_char; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let mut cmd: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut idlen: ::core::ffi::c_int = 0;
    let mut auth: ::core::ffi::c_int = 0;
    let mut len: size_t = 0;
    if !(redis_stream_liveness_check((*redis_sock).stream)
        != SUCCESS as ::core::ffi::c_int)
    {
        if !(redis_stream_detect_dirty((*redis_sock).stream)
            != SUCCESS as ::core::ffi::c_int)
        {
            (*redis_sock).status = REDIS_SOCK_STATUS_CONNECTED;
            if zend_ini_long(
                b"redis.pconnect.echo_check_liveness\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int,
            ) == 0
            {
                return SUCCESS as ::core::ffi::c_int;
            }
            auth = redis_sock_append_auth(redis_sock, &raw mut cmd);
            idlen = redis_uniqid(
                &raw mut id as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            );
            resp_str_cat_cmd(
                &raw mut cmd,
                1 as zend_ulong,
                b"ECHO\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
            );
            resp_str_cat_str(
                &raw mut cmd,
                &raw mut id as *mut ::core::ffi::c_char,
                idlen as zend_ulong,
            );
            if redis_sock_write_raw(
                redis_sock,
                &raw mut (*cmd.s).val as *mut ::core::ffi::c_char,
                (*cmd.s).len,
            ) as size_t != (*cmd.s).len
            {
                smart_str_free(&raw mut cmd);
            } else {
                smart_str_free(&raw mut cmd);
                if !(redis_sock_gets_silent(
                    redis_sock,
                    &raw mut inbuf as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 256]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                    &raw mut len,
                ) == FAILURE as ::core::ffi::c_int)
                {
                    if php_zend_type_core::value_is_nonzero(auth) {
                        if redis_strncmp(
                            &raw mut inbuf as *mut ::core::ffi::c_char,
                            b"+OK\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 4]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0 as ::core::ffi::c_int
                            || redis_strncmp(
                                &raw mut inbuf as *mut ::core::ffi::c_char,
                                b"-ERR Client sent AUTH\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 22]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                            ) == 0 as ::core::ffi::c_int
                        {
                            if redis_sock_gets_silent(
                                redis_sock,
                                &raw mut inbuf as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                &raw mut len,
                            ) == FAILURE as ::core::ffi::c_int
                            {
                                current_block = 7914905893702067333;
                            } else {
                                (*redis_sock).status = REDIS_SOCK_STATUS_AUTHENTICATED;
                                current_block = 10043043949733653460;
                            }
                        } else if redis_strncmp(
                            &raw mut inbuf as *mut ::core::ffi::c_char,
                            b"-NOAUTH\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0 as ::core::ffi::c_int
                        {
                            if redis_sock_gets_silent(
                                redis_sock,
                                &raw mut inbuf as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                                &raw mut len,
                            ) == FAILURE as ::core::ffi::c_int
                                || redis_strncmp(
                                    &raw mut inbuf as *mut ::core::ffi::c_char,
                                    b"-NOAUTH\0" as *const u8 as *const ::core::ffi::c_char,
                                    (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t),
                                ) != 0 as ::core::ffi::c_int
                            {
                                current_block = 7914905893702067333;
                            } else {
                                return SUCCESS as ::core::ffi::c_int
                            }
                        } else {
                            current_block = 7914905893702067333;
                        }
                    } else {
                        if redis_strncmp(
                            &raw mut inbuf as *mut ::core::ffi::c_char,
                            b"-NOAUTH\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 8]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                        ) == 0 as ::core::ffi::c_int
                        {
                            return SUCCESS as ::core::ffi::c_int;
                        }
                        current_block = 10043043949733653460;
                    }
                    match current_block {
                        7914905893702067333 => {}
                        _ => {
                            if redis_check_echo_response(
                                redis_sock,
                                &raw mut inbuf as *mut ::core::ffi::c_char,
                                &raw mut id as *mut ::core::ffi::c_char,
                                idlen as size_t,
                            ) {
                                return SUCCESS as ::core::ffi::c_int;
                            }
                        }
                    }
                }
            }
        }
    }
    (*redis_sock).status = REDIS_SOCK_STATUS_DISCONNECTED;
    if php_zend_type_core::ptr_is_present((*redis_sock).stream.is_null()) {
        _php_stream_free((*redis_sock).stream, PHP_STREAM_FREE_CLOSE_PERSISTENT);
        (*redis_sock).stream = ::core::ptr::null_mut::<php_stream>();
    }
    return FAILURE as ::core::ffi::c_int;
}
unsafe extern "C" fn alloc_stream_context(
    mut redis_sock: *const RedisSock,
) -> *mut php_stream_context {
    let mut ctx: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut z_ele: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent((*redis_sock).context.is_null()) {
        return ::core::ptr::null_mut::<php_stream_context>();
    }
    ctx = php_stream_context_alloc();
    let mut __ht: *const HashTable = (*redis_sock).context;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zkey = __key;
            z_ele = _z;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                php_stream_context_set_option(
                    ctx,
                    b"ssl\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    z_ele,
                );
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return ctx;
}
unsafe extern "C" fn redis_sock_apply_read_timeout(mut redis_sock: *mut RedisSock) {
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    tv.tv_sec = (*redis_sock).read_timeout as time_t as __time_t;
    tv.tv_usec = (((*redis_sock).read_timeout - tv.tv_sec as ::core::ffi::c_double)
        * 1000000 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int
        as __suseconds_t;
    if php_zend_type_core::value_is_zero(tv.tv_sec) && php_zend_type_core::value_is_zero(tv.tv_usec) {
        tv.tv_sec = zend_ini_long(
            b"default_socket_timeout\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) as __time_t;
    }
    _php_stream_set_option(
        (*redis_sock).stream,
        4 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut tv as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_read_timeout(
    mut redis_sock: *mut RedisSock,
    mut read_timeout: ::core::ffi::c_double,
) {
    (*redis_sock).read_timeout = read_timeout;
    if php_zend_type_core::ptr_is_present((*redis_sock).stream.is_null()) {
        redis_sock_apply_read_timeout(redis_sock);
    }
}
unsafe extern "C" fn redis_sock_connect_impl(
    mut redis_sock: *mut RedisSock,
    mut fresh: zend_bool,
) -> ::core::ffi::c_int {
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut tv_ptr: *mut timeval = ::core::ptr::null_mut::<timeval>();
    let mut persistent_id: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut estr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut host: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut scheme: [::core::ffi::c_char; 8] = [0; 8];
    let mut pos: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut address: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut fmtstr: *const ::core::ffi::c_char = b"%s://%s:%d\0" as *const u8
        as *const ::core::ffi::c_char;
    let mut host_len: ::core::ffi::c_int = 0;
    let mut usocket: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut err: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let tcp_flag: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut p: *mut ConnectionPool = ::core::ptr::null_mut::<ConnectionPool>();
    let mut ctx: *mut php_stream_context = ::core::ptr::null_mut::<php_stream_context>();
    static mut counter: ::core::ffi::c_ulonglong = 0 as ::core::ffi::c_ulonglong;
    if php_zend_type_core::ptr_is_present((*redis_sock).stream.is_null()) {
        redis_sock_disconnect(
            redis_sock,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    address = &raw mut (*(*redis_sock).host).val as *mut ::core::ffi::c_char;
    pos = strstr(address, b"://\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(pos.is_null()) {
        strcpy(
            &raw mut scheme as *mut ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present((*redis_sock).context.is_null()) {
                b"ssl\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"tcp\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    } else {
        ap_php_snprintf(
            &raw mut scheme as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
            b"%.*s\0" as *const u8 as *const ::core::ffi::c_char,
            pos.offset_from(address) as ::core::ffi::c_long as ::core::ffi::c_int,
            address,
        );
        address = pos
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
    }
    if *address.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '/' as i32 && (*redis_sock).port < 1 as ::core::ffi::c_int
    {
        host_len = ap_php_snprintf(
            &raw mut host as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            b"unix://%s\0" as *const u8 as *const ::core::ffi::c_char,
            address,
        );
        usocket = 1 as ::core::ffi::c_int;
    } else {
        if (*redis_sock).port == 0 as ::core::ffi::c_int {
            (*redis_sock).port = 6379 as ::core::ffi::c_int;
        }
        if !strchr(address, ':' as i32).is_null()
            && strchr(address, '[' as i32).is_null()
        {
            fmtstr = b"%s://[%s]:%d\0" as *const u8 as *const ::core::ffi::c_char;
        }
        host_len = ap_php_snprintf(
            &raw mut host as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            fmtstr,
            &raw mut scheme as *mut ::core::ffi::c_char,
            address,
            (*redis_sock).port,
        );
    }
    if (*redis_sock).persistent {
        if zend_ini_long(
            b"redis.pconnect.pooling_enabled\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) != 0
        {
            p = redis_sock_get_connection_pool(redis_sock);
            if !fresh && zend_llist_count(&raw mut (*p).list) > 0 as size_t {
                (*redis_sock).stream = *(zend_llist_get_last(&raw mut (*p).list)
                    as *mut *mut php_stream);
                zend_llist_remove_tail(&raw mut (*p).list);
                redis_sock_apply_read_timeout(redis_sock);
                if redis_sock_check_liveness(redis_sock) == SUCCESS as ::core::ffi::c_int
                {
                    return SUCCESS as ::core::ffi::c_int;
                }
                (*p).nb_active -= 1;
            }
            let limit: ::core::ffi::c_int = zend_ini_long(
                b"redis.pconnect.connection_limit\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
            if limit > 0 as ::core::ffi::c_int && (*p).nb_active >= limit {
                redis_sock_set_err(
                    redis_sock,
                    b"Connection limit reached\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            gettimeofday(&raw mut tv, NULL_2);
            counter = counter.wrapping_add(1);
            persistent_id = zend_strpprintf(
                0 as size_t,
                b"phpredis_%ld%ld:%llu\0" as *const u8 as *const ::core::ffi::c_char,
                tv.tv_sec,
                tv.tv_usec,
                counter,
            );
        } else if php_zend_type_core::ptr_is_present((*redis_sock).persistent_id.is_null()) {
            persistent_id = zend_strpprintf(
                0 as size_t,
                b"phpredis:%s:%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut host as *mut ::core::ffi::c_char,
                &raw mut (*(*redis_sock).persistent_id).val as *mut ::core::ffi::c_char,
            );
        } else {
            persistent_id = zend_strpprintf(
                0 as size_t,
                b"phpredis:%s:%f\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut host as *mut ::core::ffi::c_char,
                (*redis_sock).timeout,
            );
        }
    }
    tv.tv_sec = (*redis_sock).timeout as time_t as __time_t;
    tv.tv_usec = (((*redis_sock).timeout - tv.tv_sec as ::core::ffi::c_double)
        * 1000000 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int
        as __suseconds_t;
    if php_zend_type_core::value_is_nonzero(tv.tv_sec) || php_zend_type_core::value_is_nonzero(tv.tv_usec) {
        tv_ptr = &raw mut tv;
    }
    ctx = alloc_stream_context(redis_sock);
    (*redis_sock).stream = _php_stream_xport_create(
        &raw mut host as *mut ::core::ffi::c_char,
        host_len as size_t,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int | 2 as ::core::ffi::c_int,
        if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
            &raw mut (*persistent_id).val as *mut ::core::ffi::c_char
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        },
        tv_ptr,
        ctx,
        &raw mut estr,
        &raw mut err,
    );
    if php_zend_type_core::ptr_is_present(ctx.is_null()) {
        zend_list_delete((*ctx).res);
    }
    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        zend_string_release(persistent_id as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_absent((*redis_sock).stream.is_null()) {
        if php_zend_type_core::ptr_is_present(estr.is_null()) {
            redis_sock_set_err(
                redis_sock,
                &raw mut (*estr).val as *mut ::core::ffi::c_char,
                (*estr).len as ::core::ffi::c_int,
            );
            zend_string_release(estr as *mut zend_string);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        (*p).nb_active += 1;
    }
    if php_zend_type_core::value_is_zero(usocket) {
        let mut sock: *const php_netstream_data_t = (*(*redis_sock).stream).abstract_0
            as *const php_netstream_data_t;
        let tcp_keepalive: ::core::ffi::c_int = (*redis_sock).tcp_keepalive
            as ::core::ffi::c_int;
        err = setsockopt(
            (*sock).socket as ::core::ffi::c_int,
            IPPROTO_TCP as ::core::ffi::c_int,
            TCP_NODELAY,
            &raw const tcp_flag as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
        );
        err = setsockopt(
            (*sock).socket as ::core::ffi::c_int,
            SOL_SOCKET,
            SO_KEEPALIVE,
            &raw const tcp_keepalive as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
        );
    }
    (*(*redis_sock).stream).set___exposed(1 as uint16_t as uint16_t);
    redis_sock_apply_read_timeout(redis_sock);
    _php_stream_set_option(
        (*redis_sock).stream,
        3 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    );
    (*redis_sock).status = REDIS_SOCK_STATUS_CONNECTED;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_connect(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    return redis_sock_connect_impl(redis_sock, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_reconnect(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut max_retries: ::core::ffi::c_int = (*redis_sock).max_retries;
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    redis_sock_clear_err(redis_sock);
    (*redis_sock).max_retries = 0 as ::core::ffi::c_int;
    ret = redis_sock_connect_impl(redis_sock, 1 as ::core::ffi::c_int != 0);
    if ret == SUCCESS as ::core::ffi::c_int {
        ret = redis_sock_server_open(redis_sock);
    }
    (*redis_sock).max_retries = max_retries;
    if ret != SUCCESS as ::core::ffi::c_int {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        (*redis_sock).status = REDIS_SOCK_STATUS_FAILED;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_server_open(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(redis_sock.is_null()) {
        let mut current_block_5: u64;
        match (*redis_sock).status as ::core::ffi::c_int {
            -1 => return FAILURE as ::core::ffi::c_int,
            0 => {
                if redis_sock_connect(redis_sock) != SUCCESS as ::core::ffi::c_int {
                    current_block_5 = 11650488183268122163;
                } else {
                    (*redis_sock).status = REDIS_SOCK_STATUS_CONNECTED;
                    current_block_5 = 11425988700732901123;
                }
            }
            1 => {
                current_block_5 = 11425988700732901123;
            }
            2 => {
                current_block_5 = 9042582797994874883;
            }
            3 => {
                current_block_5 = 3945856837529401131;
            }
            _ => return FAILURE as ::core::ffi::c_int,
        }
        match current_block_5 {
            11425988700732901123 => {
                if redis_sock_auth(redis_sock) != SUCCESS as ::core::ffi::c_int {
                    current_block_5 = 11650488183268122163;
                } else {
                    (*redis_sock).status = REDIS_SOCK_STATUS_AUTHENTICATED;
                    current_block_5 = 9042582797994874883;
                }
            }
            _ => {}
        }
        match current_block_5 {
            9042582797994874883 => {
                if php_zend_type_core::value_is_nonzero((*redis_sock).dbNumber)
                    && redis_select_db(redis_sock) != SUCCESS as ::core::ffi::c_int
                {
                    current_block_5 = 11650488183268122163;
                } else {
                    (*redis_sock).status = REDIS_SOCK_STATUS_READY;
                    current_block_5 = 3945856837529401131;
                }
            }
            _ => {}
        }
        match current_block_5 {
            11650488183268122163 => {}
            _ => return SUCCESS as ::core::ffi::c_int,
        }
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_disconnect(
    mut redis_sock: *mut RedisSock,
    mut force: ::core::ffi::c_int,
    mut is_reset_mode: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        return FAILURE as ::core::ffi::c_int
    } else if php_zend_type_core::ptr_is_present((*redis_sock).stream.is_null()) {
        if (*redis_sock).persistent {
            let mut p: *mut ConnectionPool = ::core::ptr::null_mut::<ConnectionPool>();
            if zend_ini_long(
                b"redis.pconnect.pooling_enabled\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int,
            ) != 0
            {
                p = redis_sock_get_connection_pool(redis_sock);
            }
            if php_zend_type_core::value_is_nonzero(force) || !redis_sock_is_atomic(redis_sock) {
                _php_stream_free((*redis_sock).stream, PHP_STREAM_FREE_CLOSE_PERSISTENT);
                if php_zend_type_core::ptr_is_present(p.is_null()) {
                    (*p).nb_active -= 1;
                }
            } else if php_zend_type_core::ptr_is_present(p.is_null()) {
                zend_llist_prepend_element(
                    &raw mut (*p).list,
                    &raw mut (*redis_sock).stream as *const ::core::ffi::c_void,
                );
            }
        } else {
            _php_stream_free((*redis_sock).stream, PHP_STREAM_FREE_CLOSE);
        }
        (*redis_sock).stream = ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::value_is_nonzero(is_reset_mode) {
        redis_free_reply_callbacks(redis_sock);
        smart_string_free_ex(
            &raw mut (*redis_sock).pipeline_cmd,
            0 as ::core::ffi::c_int != 0,
        );
        (*redis_sock).mode = ATOMIC as ::core::ffi::c_short;
    }
    (*redis_sock).status = REDIS_SOCK_STATUS_DISCONNECTED;
    (*redis_sock).watching = 0 as ::core::ffi::c_int != 0;
    (*redis_sock).readonly = 0 as ::core::ffi::c_int != 0;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_err(
    mut redis_sock: *mut RedisSock,
    mut msg: *const ::core::ffi::c_char,
    mut msg_len: ::core::ffi::c_int,
) {
    redis_sock_clear_err(redis_sock);
    if php_zend_type_core::ptr_is_present(msg.is_null()) && msg_len > 0 as ::core::ffi::c_int {
        (*redis_sock).err = zend_string_init(
            msg,
            msg_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_clear_err(mut redis_sock: *mut RedisSock) {
    if php_zend_type_core::ptr_is_absent((*redis_sock).err.is_null()) {
        return;
    }
    zend_string_release((*redis_sock).err as *mut zend_string);
    (*redis_sock).err = ::core::ptr::null_mut::<zend_string>();
}
#[inline(always)]
unsafe extern "C" fn redis_gc_try_addref(mut ht: *mut HashTable) {
    zend_gc_try_addref(&raw mut (*ht).gc);
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_context(
    mut redis_sock: *mut RedisSock,
    mut ht: *mut HashTable,
) {
    redis_sock_free_context(redis_sock);
    if php_zend_type_core::ptr_is_absent(ht.is_null()) {
        return;
    }
    redis_gc_try_addref(ht);
    (*redis_sock).context = ht;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_context_zval(
    mut redis_sock: *mut RedisSock,
    mut zv: *const zval,
) -> ::core::ffi::c_int {
    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    ht = (if php_zend_type_core::ptr_is_present(zv.is_null()) && zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        (*zv).value.arr
    } else {
        ::core::ptr::null_mut::<zend_array>()
    }) as *mut HashTable;
    redis_sock_set_context(redis_sock, ht);
    return if php_zend_type_core::ptr_is_present(ht.is_null()) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_set_backoff(
    mut redis_sock: *mut RedisSock,
    mut options: *const zval,
) -> ::core::ffi::c_int {
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: zend_long = 0;
    let mut z_ele: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) || zval_get_type(options) as ::core::ffi::c_int != IS_ARRAY {
        return FAILURE as ::core::ffi::c_int;
    }
    let mut __ht: *const HashTable = (*options).value.arr;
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
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            zkey = __key;
            z_ele = _z;
            if php_zend_type_core::ptr_is_present(zkey.is_null()) {
                if (zval_get_type(z_ele) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
                {
                    z_ele = &raw mut (*(*z_ele).value.ref_0).val as *mut zval;
                }
                if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"algorithm\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    val = zval_get_long(z_ele);
                    if php_zend_type_core::value_is_negative(val)
                        || val >= REDIS_BACKOFF_ALGORITHMS as zend_long
                    {
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).backoff.algorithm = val as ::core::ffi::c_uint;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"base\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    val = zval_get_long(z_ele);
                    if php_zend_type_core::value_is_negative(val)
                        || val > ZEND_LONG_MAX as zend_long / 1000 as zend_long
                    {
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).backoff.base = (val * 1000 as zend_long) as zend_ulong;
                } else if (*zkey).len
                    == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                        .wrapping_sub(1 as usize)
                    && zend_binary_strcasecmp(
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                        (*zkey).len,
                        b"cap\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) == 0
                {
                    val = zval_get_long(z_ele);
                    if php_zend_type_core::value_is_negative(val)
                        || val > ZEND_LONG_MAX as zend_long / 1000 as zend_long
                    {
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*redis_sock).backoff.cap = (val * 1000 as zend_long) as zend_ulong;
                } else {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Skip unknown backoff option '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut (*zkey).val as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_read_multibulk_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut numElems: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if numElems == -(1 as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*redis_sock).null_mbulk_as_null as ::core::ffi::c_int)
    {
        z_multi_result.u1.type_info = IS_NULL as uint32_t;
    } else if numElems < 1 as ::core::ffi::c_int {
        let mut __z: *mut zval = &raw mut z_multi_result;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    } else {
        redis_array_init_reply(
            &raw mut z_multi_result,
            numElems as ::core::ffi::c_longlong,
        );
        redis_mbulk_reply_loop(
            redis_sock,
            &raw mut z_multi_result,
            numElems,
            UNSERIALIZE_ALL,
        );
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_multi_result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_multi_result,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_raw(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut numElems: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if numElems < 1 as ::core::ffi::c_int {
        let mut __z: *mut zval = &raw mut z_multi_result;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    } else {
        redis_array_init_reply(
            &raw mut z_multi_result,
            numElems as ::core::ffi::c_longlong,
        );
        if redis_mbulk_reply_loop(
            redis_sock,
            &raw mut z_multi_result,
            numElems,
            UNSERIALIZE_NONE,
        ) == FAILURE as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut z_multi_result);
            if redis_sock_is_atomic(redis_sock) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            } else {
                add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_multi_result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_multi_result,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_double(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut numElems: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    if numElems < 1 as ::core::ffi::c_int {
        let mut __z: *mut zval = &raw mut z_multi_result;
        (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
            as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY as uint32_t;
    } else {
        redis_array_init_reply(
            &raw mut z_multi_result,
            numElems as ::core::ffi::c_longlong,
        );
        i = 0 as ::core::ffi::c_int;
        while i < numElems {
            line = redis_sock_read(redis_sock, &raw mut len);
            if php_zend_type_core::ptr_is_absent(line.is_null()) {
                if redis_sock_read_failed(redis_sock) {
                    zval_ptr_dtor_nogc(&raw mut z_multi_result);
                    if redis_sock_is_atomic(redis_sock) {
                        (*return_value).u1.type_info = IS_FALSE as uint32_t;
                    } else {
                        add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
                    }
                    return FAILURE as ::core::ffi::c_int;
                }
                add_next_index_bool(
                    &raw mut z_multi_result,
                    0 as ::core::ffi::c_int != 0,
                );
            } else {
                add_next_index_double(&raw mut z_multi_result, atof(line));
                _efree(line as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_multi_result;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_multi_result,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_sock_read_bulk_zstr(
    mut redis_sock: *mut RedisSock,
    mut bytes: ::core::ffi::c_int,
) -> *mut zend_string {
    let mut offset: size_t = 0 as size_t;
    let mut nbytes: size_t = 0;
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut got: ssize_t = 0;
    if bytes < 0 as ::core::ffi::c_int || bytes > INT_MAX - 2 as ::core::ffi::c_int {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception_ex(
            redis_exception_ce,
            0 as zend_long,
            b"protocol error, invalid bulk length: %d\0" as *const u8
                as *const ::core::ffi::c_char,
            bytes,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    if -(1 as ::core::ffi::c_int)
        == redis_check_eof(
            redis_sock,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
        )
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    nbytes = (bytes + 2 as ::core::ffi::c_int) as size_t;
    zstr = zend_string_alloc(nbytes, 0 as ::core::ffi::c_int != 0) as *mut zend_string;
    while offset < nbytes {
        got = redis_sock_read_raw(
            redis_sock,
            (&raw mut (*zstr).val as *mut ::core::ffi::c_char).offset(offset as isize),
            nbytes.wrapping_sub(offset),
        );
        if php_zend_type_core::value_is_nonpositive(got) {
            break;
        }
        offset = offset.wrapping_add(got as size_t);
    }
    if offset < nbytes {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(
            redis_exception_ce,
            b"socket error on read socket\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        zend_string_release(zstr as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    if *(&raw mut (*zstr).val as *mut ::core::ffi::c_char).offset(bytes as isize)
        as ::core::ffi::c_int != '\r' as i32
        || *(&raw mut (*zstr).val as *mut ::core::ffi::c_char)
            .offset((bytes + 1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
            != '\n' as i32
    {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(
            redis_exception_ce,
            b"protocol error, bulk reply not terminated by CRLF\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        zend_string_release(zstr as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    (*zstr).len = bytes as size_t;
    *(&raw mut (*zstr).val as *mut ::core::ffi::c_char).offset(bytes as isize) = '\0'
        as i32 as ::core::ffi::c_char;
    return zstr;
}
unsafe extern "C" fn redis_sock_read_zstr(
    mut redis_sock: *mut RedisSock,
    mut reply_type: *mut REDIS_REPLY_TYPE,
) -> *mut zend_string {
    let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut len: size_t = 0;
    if redis_sock_gets(
        redis_sock,
        &raw mut inbuf as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int || len < 1 as size_t
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    *reply_type = inbuf[0 as ::core::ffi::c_int as usize] as REDIS_REPLY_TYPE;
    let mut current_block_30: u64;
    match *reply_type as ::core::ffi::c_int {
        45 => {
            redis_sock_set_err(
                redis_sock,
                (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                len.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
            );
            redis_error_throw(redis_sock);
            return ::core::ptr::null_mut::<zend_string>();
        }
        36 => {
            let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut n: ::core::ffi::c_longlong = 0;
            *__errno_location() = 0 as ::core::ffi::c_int;
            n = strtoll(
                (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                &raw mut endptr,
                10 as ::core::ffi::c_int,
            );
            if endptr
                == (&raw mut inbuf as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                || *__errno_location() == ERANGE
                || n < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                || n > INT_MAX as ::core::ffi::c_longlong
            {
                redis_sock_disconnect(
                    redis_sock,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                return ::core::ptr::null_mut::<zend_string>();
            }
            if n == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong {
                return ::core::ptr::null_mut::<zend_string>();
            }
            return redis_sock_read_bulk_zstr(redis_sock, n as ::core::ffi::c_int);
        }
        42 => {
            if len > 2 as size_t
                && memcmp(
                    (&raw mut inbuf as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    b"-1\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    2 as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            if len > 1 as size_t {
                return zend_string_init(
                    &raw mut inbuf as *mut ::core::ffi::c_char,
                    len,
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
            current_block_30 = 8774579418745179915;
        }
        43 | 58 => {
            current_block_30 = 8774579418745179915;
        }
        _ => {
            current_block_30 = 6637788630767443056;
        }
    }
    match current_block_30 {
        8774579418745179915 => {
            if len > 1 as size_t {
                return zend_string_init(
                    (&raw mut inbuf as *mut ::core::ffi::c_char)
                        .offset(1 as ::core::ffi::c_int as isize),
                    len.wrapping_sub(1 as size_t),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
        }
        _ => {}
    }
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    zend_throw_exception_ex(
        redis_exception_ce,
        0 as zend_long,
        b"protocol error, got '%c' as reply type byte\n\0" as *const u8
            as *const ::core::ffi::c_char,
        inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
    );
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_loop(
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut count: ::core::ffi::c_int,
    mut unserialize: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut reply_type: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut z_value: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut i: ::core::ffi::c_int = 0;
    let repack: ::core::ffi::c_int = ((*redis_sock).serializer as ::core::ffi::c_uint
        != REDIS_SERIALIZER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*redis_sock).compression != REDIS_COMPRESSION_NONE) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        zstr = redis_sock_read_zstr(redis_sock, &raw mut reply_type);
        if php_zend_type_core::ptr_is_absent(zstr.is_null()) {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
            if redis_sock_read_failed(redis_sock) {
                return FAILURE as ::core::ffi::c_int;
            }
        } else {
            let unwrap: ::core::ffi::c_int = (unserialize == UNSERIALIZE_ALL
                || unserialize == UNSERIALIZE_KEYS
                    && i % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                || unserialize == UNSERIALIZE_VALS
                    && i % 2 as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int;
            if php_zend_type_core::value_is_nonzero(unwrap) && php_zend_type_core::value_is_nonzero(repack)
                && reply_type as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
            {
                redis_unpack(
                    redis_sock,
                    &raw mut (*zstr).val as *mut ::core::ffi::c_char,
                    (*zstr).len as ::core::ffi::c_int,
                    &raw mut z_value,
                );
                zend_string_release(zstr as *mut zend_string);
            } else {
                let mut __z: *mut zval = &raw mut z_value;
                let mut __s: *mut zend_string = zstr;
                (*__z).value.str_0 = __s as *mut zend_string;
                (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                {
                    IS_INTERNED_STRING_EX
                } else {
                    IS_STRING_EX
                }) as uint32_t;
            }
            zend_hash_next_index_insert_new(
                (*z_tab).value.arr as *mut HashTable,
                &raw mut z_value,
            );
        }
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_mbulk_reply_zipped_raw_variant(
    mut redis_sock: *mut RedisSock,
    mut zret: *mut zval,
    mut count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut val: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut lval: zend_long = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    let mut vallen: ::core::ffi::c_longlong = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        key = redis_sock_read(redis_sock, &raw mut keylen);
        if php_zend_type_core::ptr_is_absent(key.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        if redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut vallen)
            < 0 as ::core::ffi::c_int
        {
            _efree(key as *mut ::core::ffi::c_void);
            return FAILURE as ::core::ffi::c_int;
        }
        if type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int {
            if vallen > INT_MAX as ::core::ffi::c_longlong
                || {
                    val = redis_sock_read_bulk_reply(
                        redis_sock,
                        vallen as ::core::ffi::c_int,
                    );
                    php_zend_type_core::ptr_is_absent(val.is_null())
                }
            {
                _efree(key as *mut ::core::ffi::c_void);
                return FAILURE as ::core::ffi::c_int;
            }
            match is_numeric_string(
                val,
                vallen as size_t,
                &raw mut lval,
                &raw mut dval,
                0 as ::core::ffi::c_int != 0,
            ) as ::core::ffi::c_int
            {
                IS_LONG => {
                    add_assoc_long_ex(zret, key, keylen as size_t, lval);
                }
                IS_DOUBLE => {
                    add_assoc_double_ex(zret, key, keylen as size_t, dval);
                }
                _ => {
                    add_assoc_stringl_ex(
                        zret,
                        key,
                        keylen as size_t,
                        val,
                        vallen as size_t,
                    );
                }
            }
            _efree(val as *mut ::core::ffi::c_void);
        } else if type_0 as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int {
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            redis_zval_long_long(&raw mut zv, vallen);
            add_assoc_zval_ex(zret, key, keylen as size_t, &raw mut zv);
        } else {
            add_assoc_null_ex(zret, key, keylen as size_t);
        }
        _efree(key as *mut ::core::ffi::c_void);
        i += 2 as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_mbulk_reply_assoc(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut htctx: *mut HashTable = ctx.c2rust_unnamed.ptr as *mut HashTable;
    let mut numElems: ::core::ffi::c_int = 0;
    let mut zfield: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut rresp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    if read_mbulk_header(redis_sock, &raw mut numElems) < 0 as ::core::ffi::c_int
        || zend_hash_num_elements(htctx) != numElems as uint32_t
    {
        if redis_sock_is_atomic(redis_sock) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        } else {
            add_next_index_bool(z_tab, 0 as ::core::ffi::c_int != 0);
        }
        return FAILURE as ::core::ffi::c_int;
    }
    let mut z_multi_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zunpacked: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    zend_gc_addref(&raw mut (*htctx).gc);
    let mut __ht: *const HashTable = htctx;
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
            zfield = _z;
            rresp = redis_sock_read(redis_sock, &raw mut len);
            if php_zend_type_core::ptr_is_present(rresp.is_null()) {
                redis_unpack(redis_sock, rresp, len, &raw mut zunpacked);
                _efree(rresp as *mut ::core::ffi::c_void);
            } else {
                zunpacked.u1.type_info = IS_FALSE as uint32_t;
            }
            let mut _z1: *mut zval = zfield;
            let mut _z2: *const zval = &raw mut zunpacked;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    let mut __arr: *mut zend_array = htctx as *mut zend_array;
    let mut __z: *mut zval = &raw mut z_multi_result;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1_0: *mut zval = return_value;
        let mut _z2_0: *const zval = &raw mut z_multi_result;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_multi_result,
        );
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_write(
    mut redis_sock: *mut RedisSock,
    mut cmd: *const ::core::ffi::c_char,
    mut sz: size_t,
) -> ::core::ffi::c_int {
    if redis_check_eof(
        redis_sock,
        0 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int != 0,
    ) != 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    if redis_sock_write_raw(redis_sock, cmd, sz) as size_t == sz {
        return sz as ::core::ffi::c_int;
    }
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    (*redis_sock).status = REDIS_SOCK_STATUS_FAILED;
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn redis_add_reply_callback(
    mut redis_sock: *mut RedisSock,
) -> *mut fold_item {
    if ((*redis_sock).reply_callback_count == (*redis_sock).reply_callback_capacity)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::value_is_zero((*redis_sock).reply_callback_capacity) {
            (*redis_sock).reply_callback_capacity = REDIS_CALLBACKS_INIT_SIZE as size_t;
        } else if (*redis_sock).reply_callback_capacity
            < REDIS_CALLBACKS_MAX_DOUBLE as size_t
        {
            (*redis_sock).reply_callback_capacity = (*redis_sock)
                .reply_callback_capacity
                .wrapping_mul(2 as size_t);
        } else {
            (*redis_sock).reply_callback_capacity = (*redis_sock)
                .reply_callback_capacity
                .wrapping_add(REDIS_CALLBACKS_ADD_SIZE as size_t);
        }
        (*redis_sock).reply_callback = _erealloc(
            (*redis_sock).reply_callback as *mut ::core::ffi::c_void,
            (*redis_sock)
                .reply_callback_capacity
                .wrapping_mul(::core::mem::size_of::<fold_item>() as size_t),
        ) as *mut fold_item;
    }
    let fresh0 = (*redis_sock).reply_callback_count;
    (*redis_sock).reply_callback_count = (*redis_sock)
        .reply_callback_count
        .wrapping_add(1);
    return (*redis_sock).reply_callback.offset(fresh0 as isize) as *mut fold_item;
}
#[no_mangle]
pub unsafe extern "C" fn redis_free_fold_items(
    mut items: *mut fold_item,
    mut count: size_t,
) {
    let mut i: size_t = 0;
    if php_zend_type_core::ptr_is_absent(items.is_null()) {
        return;
    }
    i = 0 as size_t;
    while i < count {
        redis_cmd_ctx_free((*items.offset(i as isize)).ctx);
        i = i.wrapping_add(1);
    }
    _efree(items as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn redis_free_reply_callbacks(mut redis_sock: *mut RedisSock) {
    if php_zend_type_core::ptr_is_present((*redis_sock).reply_callback.is_null()) {
        redis_free_fold_items(
            (*redis_sock).reply_callback as *mut fold_item,
            (*redis_sock).reply_callback_count,
        );
        (*redis_sock).reply_callback = ::core::ptr::null_mut::<fold_item>();
        (*redis_sock).reply_callback_count = 0 as size_t;
        (*redis_sock).reply_callback_capacity = 0 as size_t;
    }
}
unsafe extern "C" fn redis_sock_release_hello(mut hello: *mut RedisHello) {
    if php_zend_type_core::ptr_is_present((*hello).server.is_null()) {
        zend_string_release((*hello).server as *mut zend_string);
        (*hello).server = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present((*hello).version.is_null()) {
        zend_string_release((*hello).version as *mut zend_string);
        (*hello).version = ::core::ptr::null_mut::<zend_string>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_free_socket(mut redis_sock: *mut RedisSock) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present((*redis_sock).prefix.is_null()) {
        zend_string_release((*redis_sock).prefix as *mut zend_string);
    }
    smart_string_free_ex(
        &raw mut (*redis_sock).pipeline_cmd,
        0 as ::core::ffi::c_int != 0,
    );
    if php_zend_type_core::ptr_is_present((*redis_sock).err.is_null()) {
        zend_string_release((*redis_sock).err as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*redis_sock).persistent_id.is_null()) {
        zend_string_release((*redis_sock).persistent_id as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*redis_sock).host.is_null()) {
        zend_string_release((*redis_sock).host as *mut zend_string);
    }
    i = 0 as ::core::ffi::c_int;
    while i < REDIS_SUBS_BUCKETS {
        if !(*redis_sock).subs[i as usize].is_null() {
            zend_hash_destroy((*redis_sock).subs[i as usize]);
            _efree((*redis_sock).subs[i as usize] as *mut ::core::ffi::c_void);
            (*redis_sock).subs[i as usize] = ::core::ptr::null_mut::<HashTable>();
        }
        i += 1;
    }
    redis_sock_free_auth(redis_sock);
    redis_free_reply_callbacks(redis_sock);
    redis_sock_release_hello(&raw mut (*redis_sock).hello);
    redis_sock_free_context(redis_sock);
    _efree(redis_sock as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn crc8(
    mut input: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> uint8_t {
    let mut i: size_t = 0;
    let mut crc: uint8_t = 0xff as uint8_t;
    loop {
        let fresh2 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh2)) {
            break;
        }
        let fresh3 = input;
        input = input.offset(1);
        crc = (crc as ::core::ffi::c_int ^ *fresh3 as ::core::ffi::c_int) as uint8_t;
        i = 0 as size_t;
        while i < 8 as size_t {
            if crc as ::core::ffi::c_int & 0x80 as ::core::ffi::c_int != 0 {
                crc = (((crc as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint8_t as ::core::ffi::c_int ^ 0x31 as ::core::ffi::c_int)
                    as uint8_t;
            } else {
                crc = ((crc as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint8_t;
            }
            i = i.wrapping_add(1);
        }
    }
    return crc;
}
#[no_mangle]
pub unsafe extern "C" fn redis_compress(
    mut redis_sock: *const RedisSock,
    mut dst: *mut *mut ::core::ffi::c_char,
    mut dstlen: *mut size_t,
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    match (*redis_sock).compression {
        REDIS_COMPRESSION_LZF => {
            let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut res: uint32_t = 0;
            let mut size: ::core::ffi::c_double = 0.;
            size = len
                .wrapping_add(
                    (if ((2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                        .wrapping_mul(2 as ::core::ffi::c_uint)
                        .wrapping_add(1 as ::core::ffi::c_uint) as size_t)
                        .wrapping_sub(len)
                        < (if 128 as size_t > len.wrapping_div(25 as size_t) {
                            128 as size_t
                        } else {
                            len.wrapping_div(25 as size_t)
                        })
                    {
                        ((2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                            .wrapping_mul(2 as ::core::ffi::c_uint)
                            .wrapping_add(1 as ::core::ffi::c_uint) as size_t)
                            .wrapping_sub(len)
                    } else {
                        (if 128 as size_t > len.wrapping_div(25 as size_t) {
                            128 as size_t
                        } else {
                            len.wrapping_div(25 as size_t)
                        })
                    }),
                ) as ::core::ffi::c_double;
            data = (if 0 != 0 {
                if size <= 8 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_8()
                } else if size <= 16 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_16()
                } else if size <= 24 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_24()
                } else if size <= 32 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_32()
                } else if size <= 40 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_40()
                } else if size <= 48 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_48()
                } else if size <= 56 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_56()
                } else if size <= 64 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_64()
                } else if size <= 80 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_80()
                } else if size <= 96 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_96()
                } else if size <= 112 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_112()
                } else if size <= 128 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_128()
                } else if size <= 160 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_160()
                } else if size <= 192 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_192()
                } else if size <= 224 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_224()
                } else if size <= 256 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_256()
                } else if size <= 320 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_320()
                } else if size <= 384 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_384()
                } else if size <= 448 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_448()
                } else if size <= 512 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_512()
                } else if size <= 640 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_640()
                } else if size <= 768 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_768()
                } else if size <= 896 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_896()
                } else if size <= 1024 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_1024()
                } else if size <= 1280 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_1280()
                } else if size <= 1536 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_1536()
                } else if size <= 1792 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_1792()
                } else if size <= 2048 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_2048()
                } else if size <= 2560 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_2560()
                } else if size <= 3072 as ::core::ffi::c_int as ::core::ffi::c_double {
                    _emalloc_3072()
                } else if size <= ZEND_MM_MAX_LARGE_SIZE as ::core::ffi::c_double {
                    _emalloc_large(size as size_t)
                } else {
                    _emalloc_huge(size as size_t)
                }
            } else {
                _emalloc(size as size_t)
            }) as *mut ::core::ffi::c_char;
            res = lzf_compress(
                buf as *const ::core::ffi::c_void,
                len as ::core::ffi::c_uint,
                data as *mut ::core::ffi::c_void,
                size as ::core::ffi::c_uint,
            ) as uint32_t;
            if php_zend_type_core::value_is_positive(res) {
                *dst = data;
                *dstlen = res as size_t;
                return 1 as ::core::ffi::c_int;
            }
            _efree(data as *mut ::core::ffi::c_void);
        }
        REDIS_COMPRESSION_ZSTD => {
            let mut data_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut size_0: size_t = 0;
            let mut level: ::core::ffi::c_int = 0;
            if (*redis_sock).compression_level < 1 as ::core::ffi::c_int {
                level = ZSTD_CLEVEL_DEFAULT;
            } else if (*redis_sock).compression_level > ZSTD_maxCLevel() {
                level = ZSTD_maxCLevel();
            } else {
                level = (*redis_sock).compression_level;
            }
            size_0 = ZSTD_compressBound(len);
            data_0 = (if 0 != 0 {
                if size_0 <= 8 as size_t {
                    _emalloc_8()
                } else if size_0 <= 16 as size_t {
                    _emalloc_16()
                } else if size_0 <= 24 as size_t {
                    _emalloc_24()
                } else if size_0 <= 32 as size_t {
                    _emalloc_32()
                } else if size_0 <= 40 as size_t {
                    _emalloc_40()
                } else if size_0 <= 48 as size_t {
                    _emalloc_48()
                } else if size_0 <= 56 as size_t {
                    _emalloc_56()
                } else if size_0 <= 64 as size_t {
                    _emalloc_64()
                } else if size_0 <= 80 as size_t {
                    _emalloc_80()
                } else if size_0 <= 96 as size_t {
                    _emalloc_96()
                } else if size_0 <= 112 as size_t {
                    _emalloc_112()
                } else if size_0 <= 128 as size_t {
                    _emalloc_128()
                } else if size_0 <= 160 as size_t {
                    _emalloc_160()
                } else if size_0 <= 192 as size_t {
                    _emalloc_192()
                } else if size_0 <= 224 as size_t {
                    _emalloc_224()
                } else if size_0 <= 256 as size_t {
                    _emalloc_256()
                } else if size_0 <= 320 as size_t {
                    _emalloc_320()
                } else if size_0 <= 384 as size_t {
                    _emalloc_384()
                } else if size_0 <= 448 as size_t {
                    _emalloc_448()
                } else if size_0 <= 512 as size_t {
                    _emalloc_512()
                } else if size_0 <= 640 as size_t {
                    _emalloc_640()
                } else if size_0 <= 768 as size_t {
                    _emalloc_768()
                } else if size_0 <= 896 as size_t {
                    _emalloc_896()
                } else if size_0 <= 1024 as size_t {
                    _emalloc_1024()
                } else if size_0 <= 1280 as size_t {
                    _emalloc_1280()
                } else if size_0 <= 1536 as size_t {
                    _emalloc_1536()
                } else if size_0 <= 1792 as size_t {
                    _emalloc_1792()
                } else if size_0 <= 2048 as size_t {
                    _emalloc_2048()
                } else if size_0 <= 2560 as size_t {
                    _emalloc_2560()
                } else if size_0 <= 3072 as size_t {
                    _emalloc_3072()
                } else if size_0 <= ZEND_MM_MAX_LARGE_SIZE {
                    _emalloc_large(size_0)
                } else {
                    _emalloc_huge(size_0)
                }
            } else {
                _emalloc(size_0)
            }) as *mut ::core::ffi::c_char;
            size_0 = ZSTD_compress(
                data_0 as *mut ::core::ffi::c_void,
                size_0,
                buf as *const ::core::ffi::c_void,
                len,
                level,
            );
            if ZSTD_isError(size_0) == 0 {
                *dst = _erealloc(data_0 as *mut ::core::ffi::c_void, size_0)
                    as *mut ::core::ffi::c_char;
                *dstlen = size_0;
                return 1 as ::core::ffi::c_int;
            }
            _efree(data_0 as *mut ::core::ffi::c_void);
        }
        REDIS_COMPRESSION_LZ4 => {
            if !(len < 1 as size_t) {
                if len > INT_MAX as size_t {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"LZ4: compressing > %d bytes not supported\0" as *const u8
                            as *const ::core::ffi::c_char,
                        INT_MAX,
                    );
                } else {
                    let old_len: ::core::ffi::c_int = len as ::core::ffi::c_int;
                    let mut lz4len: ::core::ffi::c_int = 0;
                    let mut lz4bound: ::core::ffi::c_int = 0;
                    let crc: uint8_t = crc8(
                        &raw const old_len as *const ::core::ffi::c_uchar,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as uint8_t;
                    let mut lz4buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut lz4pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    lz4bound = LZ4_compressBound(len as ::core::ffi::c_int);
                    lz4buf = (if 0 != 0 {
                        if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 8 as usize
                        {
                            _emalloc_8()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 16 as usize
                        {
                            _emalloc_16()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 24 as usize
                        {
                            _emalloc_24()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 32 as usize
                        {
                            _emalloc_32()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 40 as usize
                        {
                            _emalloc_40()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 48 as usize
                        {
                            _emalloc_48()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 56 as usize
                        {
                            _emalloc_56()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 64 as usize
                        {
                            _emalloc_64()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 80 as usize
                        {
                            _emalloc_80()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 96 as usize
                        {
                            _emalloc_96()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 112 as usize
                        {
                            _emalloc_112()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 128 as usize
                        {
                            _emalloc_128()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 160 as usize
                        {
                            _emalloc_160()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 192 as usize
                        {
                            _emalloc_192()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 224 as usize
                        {
                            _emalloc_224()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 256 as usize
                        {
                            _emalloc_256()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 320 as usize
                        {
                            _emalloc_320()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 384 as usize
                        {
                            _emalloc_384()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 448 as usize
                        {
                            _emalloc_448()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 512 as usize
                        {
                            _emalloc_512()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 640 as usize
                        {
                            _emalloc_640()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 768 as usize
                        {
                            _emalloc_768()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 896 as usize
                        {
                            _emalloc_896()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 1024 as usize
                        {
                            _emalloc_1024()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 1280 as usize
                        {
                            _emalloc_1280()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 1536 as usize
                        {
                            _emalloc_1536()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 1792 as usize
                        {
                            _emalloc_1792()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 2048 as usize
                        {
                            _emalloc_2048()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 2560 as usize
                        {
                            _emalloc_2560()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= 3072 as usize
                        {
                            _emalloc_3072()
                        } else if (::core::mem::size_of::<uint8_t>() as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<::core::ffi::c_int>() as usize,
                            )
                            .wrapping_add(lz4bound as usize) <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (::core::mem::size_of::<uint8_t>() as size_t)
                                    .wrapping_add(
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    )
                                    .wrapping_add(lz4bound as size_t),
                            )
                        } else {
                            _emalloc_huge(
                                (::core::mem::size_of::<uint8_t>() as size_t)
                                    .wrapping_add(
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    )
                                    .wrapping_add(lz4bound as size_t),
                            )
                        }
                    } else {
                        _emalloc(
                            (::core::mem::size_of::<uint8_t>() as size_t)
                                .wrapping_add(
                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                )
                                .wrapping_add(lz4bound as size_t),
                        )
                    }) as *mut ::core::ffi::c_char;
                    lz4pos = lz4buf;
                    memcpy(
                        lz4pos as *mut ::core::ffi::c_void,
                        &raw const crc as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<uint8_t>() as size_t,
                    );
                    lz4pos = lz4pos
                        .offset(::core::mem::size_of::<uint8_t>() as usize as isize);
                    memcpy(
                        lz4pos as *mut ::core::ffi::c_void,
                        &raw const old_len as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    );
                    lz4pos = lz4pos
                        .offset(
                            ::core::mem::size_of::<::core::ffi::c_int>() as usize
                                as isize,
                        );
                    if (*redis_sock).compression_level <= 0 as ::core::ffi::c_int
                        || (*redis_sock).compression_level > REDIS_LZ4_MAX_CLEVEL
                    {
                        lz4len = LZ4_compress_default(buf, lz4pos, old_len, lz4bound);
                    } else {
                        lz4len = LZ4_compress_HC(
                            buf,
                            lz4pos,
                            old_len,
                            lz4bound,
                            (*redis_sock).compression_level,
                        );
                    }
                    if lz4len <= 0 as ::core::ffi::c_int {
                        _efree(lz4buf as *mut ::core::ffi::c_void);
                    } else {
                        *dst = lz4buf;
                        *dstlen = (lz4len as usize).wrapping_add(REDIS_LZ4_HDR_SIZE)
                            as size_t;
                        return 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
        _ => {}
    }
    *dst = buf;
    *dstlen = len;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_uncompress(
    mut redis_sock: *const RedisSock,
    mut dst: *mut *mut ::core::ffi::c_char,
    mut dstlen: *mut size_t,
    mut src: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    match (*redis_sock).compression {
        REDIS_COMPRESSION_LZF => {
            let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut res: uint32_t = 0;
            let mut i: ::core::ffi::c_int = 0;
            if !(php_zend_type_core::value_is_zero(len)) {
                *__errno_location() = E2BIG;
                i = 2 as ::core::ffi::c_int;
                while *__errno_location() == E2BIG {
                    data = _safe_erealloc(
                        data as *mut ::core::ffi::c_void,
                        len,
                        i as size_t,
                        1 as size_t,
                    ) as *mut ::core::ffi::c_char;
                    res = lzf_decompress(
                        src as *const ::core::ffi::c_void,
                        len as ::core::ffi::c_uint,
                        data as *mut ::core::ffi::c_void,
                        len.wrapping_mul(i as size_t) as ::core::ffi::c_uint,
                    ) as uint32_t;
                    if php_zend_type_core::value_is_positive(res) {
                        *data.offset(res as isize) = '\0' as i32 as ::core::ffi::c_char;
                        *dst = data;
                        *dstlen = res as size_t;
                        return 1 as ::core::ffi::c_int;
                    }
                    i *= 2 as ::core::ffi::c_int;
                }
                _efree(data as *mut ::core::ffi::c_void);
            }
        }
        REDIS_COMPRESSION_ZSTD => {
            let mut data_0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut zlen: ::core::ffi::c_ulonglong = 0;
            zlen = ZSTD_getFrameContentSize(src as *const ::core::ffi::c_void, len);
            if !(zlen == ZSTD_CONTENTSIZE_ERROR || zlen == ZSTD_CONTENTSIZE_UNKNOWN
                || zlen > INT_MAX as ::core::ffi::c_ulonglong)
            {
                data_0 = (if 0 != 0 {
                    if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 8 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_8()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 16 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_16()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 24 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_24()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 32 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_32()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 40 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_40()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 48 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_48()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 56 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_56()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 64 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_64()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 80 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_80()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 96 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_96()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 112 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_112()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 128 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_128()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 160 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_160()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 192 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_192()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 224 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_224()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 256 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_256()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 320 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_320()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 384 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_384()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 448 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_448()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 512 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_512()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 640 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_640()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 768 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_768()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 896 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_896()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 1024 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_1024()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 1280 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_1280()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 1536 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_1536()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 1792 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_1792()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 2048 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_2048()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 2560 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_2560()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= 3072 as ::core::ffi::c_ulonglong
                    {
                        _emalloc_3072()
                    } else if zlen.wrapping_add(1 as ::core::ffi::c_ulonglong)
                        <= ZEND_MM_MAX_LARGE_SIZE as ::core::ffi::c_ulonglong
                    {
                        _emalloc_large(
                            zlen.wrapping_add(1 as ::core::ffi::c_ulonglong) as size_t,
                        )
                    } else {
                        _emalloc_huge(
                            zlen.wrapping_add(1 as ::core::ffi::c_ulonglong) as size_t,
                        )
                    }
                } else {
                    _emalloc(zlen.wrapping_add(1 as ::core::ffi::c_ulonglong) as size_t)
                }) as *mut ::core::ffi::c_char;
                *dstlen = ZSTD_decompress(
                    data_0 as *mut ::core::ffi::c_void,
                    zlen as size_t,
                    src as *const ::core::ffi::c_void,
                    len,
                );
                if ZSTD_isError(*dstlen) != 0
                    || *dstlen as ::core::ffi::c_ulonglong != zlen
                {
                    _efree(data_0 as *mut ::core::ffi::c_void);
                } else {
                    *data_0.offset(*dstlen as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    *dst = data_0;
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
        REDIS_COMPRESSION_LZ4 => {
            let mut data_1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut datalen: ::core::ffi::c_int = 0;
            let mut res_0: ::core::ffi::c_int = 0;
            let mut lz4crc: uint8_t = 0;
            if !(len < REDIS_LZ4_HDR_SIZE
                || len > (INT_MAX as usize).wrapping_add(REDIS_LZ4_HDR_SIZE))
            {
                let mut copy: *const ::core::ffi::c_char = src;
                let mut copylen: size_t = len;
                memcpy(
                    &raw mut lz4crc as *mut ::core::ffi::c_void,
                    copy as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<uint8_t>() as size_t,
                );
                copy = copy.offset(::core::mem::size_of::<uint8_t>() as usize as isize);
                copylen = (copylen as ::core::ffi::c_ulong)
                    .wrapping_sub(
                        ::core::mem::size_of::<uint8_t>() as usize
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
                memcpy(
                    &raw mut datalen as *mut ::core::ffi::c_void,
                    copy as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                );
                copy = copy
                    .offset(
                        ::core::mem::size_of::<::core::ffi::c_int>() as usize as isize,
                    );
                copylen = (copylen as ::core::ffi::c_ulong)
                    .wrapping_sub(
                        ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            as ::core::ffi::c_ulong,
                    ) as size_t as size_t;
                if !(datalen <= 0 as ::core::ffi::c_int) {
                    if !(crc8(
                        &raw mut datalen as *const ::core::ffi::c_uchar,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    ) as ::core::ffi::c_int != lz4crc as ::core::ffi::c_int)
                    {
                        data_1 = (if 0 != 0 {
                            if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 8 as size_t
                            {
                                _emalloc_8()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 16 as size_t
                            {
                                _emalloc_16()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 24 as size_t
                            {
                                _emalloc_24()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 32 as size_t
                            {
                                _emalloc_32()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 40 as size_t
                            {
                                _emalloc_40()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 48 as size_t
                            {
                                _emalloc_48()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 56 as size_t
                            {
                                _emalloc_56()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 64 as size_t
                            {
                                _emalloc_64()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 80 as size_t
                            {
                                _emalloc_80()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 96 as size_t
                            {
                                _emalloc_96()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 112 as size_t
                            {
                                _emalloc_112()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 128 as size_t
                            {
                                _emalloc_128()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 160 as size_t
                            {
                                _emalloc_160()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 192 as size_t
                            {
                                _emalloc_192()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 224 as size_t
                            {
                                _emalloc_224()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 256 as size_t
                            {
                                _emalloc_256()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 320 as size_t
                            {
                                _emalloc_320()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 384 as size_t
                            {
                                _emalloc_384()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 448 as size_t
                            {
                                _emalloc_448()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 512 as size_t
                            {
                                _emalloc_512()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 640 as size_t
                            {
                                _emalloc_640()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 768 as size_t
                            {
                                _emalloc_768()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 896 as size_t
                            {
                                _emalloc_896()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 1024 as size_t
                            {
                                _emalloc_1024()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 1280 as size_t
                            {
                                _emalloc_1280()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 1536 as size_t
                            {
                                _emalloc_1536()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 1792 as size_t
                            {
                                _emalloc_1792()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 2048 as size_t
                            {
                                _emalloc_2048()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 2560 as size_t
                            {
                                _emalloc_2560()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= 3072 as size_t
                            {
                                _emalloc_3072()
                            } else if (datalen as size_t).wrapping_add(1 as size_t)
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (datalen as size_t).wrapping_add(1 as size_t),
                                )
                            } else {
                                _emalloc_huge((datalen as size_t).wrapping_add(1 as size_t))
                            }
                        } else {
                            _emalloc((datalen as size_t).wrapping_add(1 as size_t))
                        }) as *mut ::core::ffi::c_char;
                        res_0 = LZ4_decompress_safe(
                            copy,
                            data_1,
                            copylen as ::core::ffi::c_int,
                            datalen,
                        );
                        if res_0 == datalen {
                            *data_1.offset(res_0 as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            *dst = data_1;
                            *dstlen = res_0 as size_t;
                            return 1 as ::core::ffi::c_int;
                        }
                        _efree(data_1 as *mut ::core::ffi::c_void);
                    }
                }
            }
        }
        _ => {}
    }
    *dst = src as *mut ::core::ffi::c_char;
    *dstlen = len;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn serialize_generic_zval(
    mut dst: *mut *mut ::core::ffi::c_char,
    mut len: *mut size_t,
    mut zsrc: *mut zval,
) -> ::core::ffi::c_int {
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    zstr = zval_get_string_func(zsrc as *mut zval);
    if php_zend_type_core::flags_any_set(zval_gc_flags((*zstr).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        *dst = &raw mut (*zstr).val as *mut ::core::ffi::c_char;
        *len = (*zstr).len;
        return 0 as ::core::ffi::c_int;
    }
    *dst = _estrndup(&raw mut (*zstr).val as *mut ::core::ffi::c_char, (*zstr).len);
    *len = (*zstr).len;
    zend_string_release(zstr as *mut zend_string);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_pack(
    mut redis_sock: *const RedisSock,
    mut z: *mut zval,
    mut val: *mut *mut ::core::ffi::c_char,
    mut val_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut tmplen: size_t = 0;
    let mut tmpfree: ::core::ffi::c_int = 0;
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (php_zend_type_core::value_is_nonzero((*redis_sock).pack_ignore_numbers as ::core::ffi::c_int)
        && (zval_get_type(z) as ::core::ffi::c_int == 4 as ::core::ffi::c_int
            || zval_get_type(z) as ::core::ffi::c_int == 5 as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return serialize_generic_zval(val, val_len, z);
    }
    tmpfree = redis_serialize(redis_sock, z, &raw mut tmp, &raw mut tmplen);
    if redis_compress(redis_sock, val, val_len, tmp, tmplen) != 0 {
        if php_zend_type_core::value_is_nonzero(tmpfree) {
            _efree(tmp as *mut ::core::ffi::c_void);
        }
        return 1 as ::core::ffi::c_int;
    }
    return tmpfree;
}
unsafe extern "C" fn redis_unserialize_or_copy(
    mut redis_sock: *const RedisSock,
    mut src: *const ::core::ffi::c_char,
    mut len: size_t,
    mut zdst: *mut zval,
) {
    let mut ret: ::core::ffi::c_int = redis_unserialize(
        redis_sock,
        src,
        len as ::core::ffi::c_int,
        zdst,
    );
    if ret == 0 as ::core::ffi::c_int {
        let mut __z: *mut zval = zdst;
        let mut __s: *mut zend_string = zend_string_init_fast(src, len)
            as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    } else if ret < 0 as ::core::ffi::c_int {
        (*zdst).u1.type_info = IS_FALSE as uint32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn redis_unpack(
    mut redis_sock: *const RedisSock,
    mut src: *const ::core::ffi::c_char,
    mut srclen: ::core::ffi::c_int,
    mut zdst: *mut zval,
) -> ::core::ffi::c_int {
    let mut lval: zend_long = 0;
    let mut dval: ::core::ffi::c_double = 0.;
    let mut len: size_t = 0;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (((*redis_sock).serializer as ::core::ffi::c_uint
        != REDIS_SERIALIZER_NONE as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*redis_sock).compression != 0 as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*redis_sock).pack_ignore_numbers as ::core::ffi::c_int))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
        && srclen > 0 as ::core::ffi::c_int && srclen < 512 as ::core::ffi::c_int
    {
        match is_numeric_string(
            src,
            srclen as size_t,
            &raw mut lval,
            &raw mut dval,
            0 as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int
        {
            IS_LONG => {
                let mut __z: *mut zval = zdst;
                (*__z).value.lval = lval;
                (*__z).u1.type_info = IS_LONG as uint32_t;
                return 1 as ::core::ffi::c_int;
            }
            IS_DOUBLE => {
                let mut __z_0: *mut zval = zdst;
                (*__z_0).value.dval = dval;
                (*__z_0).u1.type_info = IS_DOUBLE as uint32_t;
                return 1 as ::core::ffi::c_int;
            }
            _ => {}
        }
    }
    if srclen == 0 as ::core::ffi::c_int {
        let mut __z_1: *mut zval = zdst;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z_1).value.str_0 = __s as *mut zend_string;
        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
        return 1 as ::core::ffi::c_int;
    }
    if redis_uncompress(redis_sock, &raw mut buf, &raw mut len, src, srclen as size_t)
        != 0
    {
        redis_unserialize_or_copy(redis_sock, buf, len, zdst);
        _efree(buf as *mut ::core::ffi::c_void);
        return 1 as ::core::ffi::c_int;
    }
    redis_unserialize_or_copy(redis_sock, src, srclen as size_t, zdst);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_serialize(
    mut redis_sock: *const RedisSock,
    mut z: *mut zval,
    mut val: *mut *mut ::core::ffi::c_char,
    mut val_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut ht: php_serialize_data_t = ::core::ptr::null_mut::<php_serialize_data>();
    let mut sstr: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    *val = b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    *val_len = 0 as size_t;
    match (*redis_sock).serializer as ::core::ffi::c_uint {
        0 => {
            match zval_get_type(z) as ::core::ffi::c_int {
                IS_STRING => {
                    *val = &raw mut (*(*z).value.str_0).val as *mut ::core::ffi::c_char;
                    *val_len = (*(*z).value.str_0).len;
                }
                IS_OBJECT => {
                    *val = b"Object\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    *val_len = 6 as size_t;
                }
                IS_ARRAY => {
                    *val = b"Array\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    *val_len = 5 as size_t;
                }
                _ => return serialize_generic_zval(val, val_len, z),
            }
        }
        1 => {
            ht = php_var_serialize_init();
            php_var_serialize(&raw mut sstr, z, &raw mut ht);
            php_var_serialize_destroy(ht);
            if php_zend_type_core::ptr_is_present(sstr.s.is_null()) {
                *val = _estrndup(
                    &raw mut (*sstr.s).val as *mut ::core::ffi::c_char,
                    (*sstr.s).len,
                );
                *val_len = (*sstr.s).len;
                smart_str_free(&raw mut sstr);
                return 1 as ::core::ffi::c_int;
            }
        }
        3 | 2 | 5 => {}
        4 => {
            php_json_encode(&raw mut sstr, z, PHP_JSON_OBJECT_AS_ARRAY);
            *val = _estrndup(
                &raw mut (*sstr.s).val as *mut ::core::ffi::c_char,
                (*sstr.s).len,
            );
            *val_len = (*sstr.s).len;
            smart_str_free(&raw mut sstr);
            return 1 as ::core::ffi::c_int;
        }
        _ => {
            unreachable!();
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_unserialize(
    mut redis_sock: *const RedisSock,
    mut val: *const ::core::ffi::c_char,
    mut val_len: ::core::ffi::c_int,
    mut z_ret: *mut zval,
) -> ::core::ffi::c_int {
    let mut var_hash: php_unserialize_data_t = ::core::ptr::null_mut::<
        php_unserialize_data,
    >();
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match (*redis_sock).serializer as ::core::ffi::c_uint {
        1 => {
            var_hash = php_var_unserialize_init();
            (*z_ret).u1.type_info = IS_UNDEF as uint32_t;
            ret = php_var_unserialize(
                z_ret,
                &raw mut val as *mut *const ::core::ffi::c_uchar,
                (val as *const ::core::ffi::c_uchar).offset(val_len as isize),
                &raw mut var_hash,
            );
            if php_zend_type_core::value_is_zero(ret) {
                zval_ptr_dtor(z_ret as *mut zval);
            }
            php_var_unserialize_destroy(var_hash);
        }
        0 | 3 | 2 | 5 => {}
        4 => {
            ret = (php_json_decode(
                z_ret,
                val as *mut ::core::ffi::c_char,
                val_len as size_t,
                1 as ::core::ffi::c_int != 0,
                PHP_JSON_PARSER_DEFAULT_DEPTH as zend_long,
            ) as u64 == 0) as ::core::ffi::c_int;
        }
        _ => {
            unreachable!();
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn redis_key_prefix(
    mut redis_sock: *const RedisSock,
    mut key: *mut *mut ::core::ffi::c_char,
    mut key_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut ret_len: size_t = 0;
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent((*redis_sock).prefix.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    ret_len = redis_concat_length((*(*redis_sock).prefix).len, *key_len);
    ret = (if 0 != 0 {
        if ret_len.wrapping_add(1 as size_t) <= 8 as size_t {
            _emalloc_8()
        } else if ret_len.wrapping_add(1 as size_t) <= 16 as size_t {
            _emalloc_16()
        } else if ret_len.wrapping_add(1 as size_t) <= 24 as size_t {
            _emalloc_24()
        } else if ret_len.wrapping_add(1 as size_t) <= 32 as size_t {
            _emalloc_32()
        } else if ret_len.wrapping_add(1 as size_t) <= 40 as size_t {
            _emalloc_40()
        } else if ret_len.wrapping_add(1 as size_t) <= 48 as size_t {
            _emalloc_48()
        } else if ret_len.wrapping_add(1 as size_t) <= 56 as size_t {
            _emalloc_56()
        } else if ret_len.wrapping_add(1 as size_t) <= 64 as size_t {
            _emalloc_64()
        } else if ret_len.wrapping_add(1 as size_t) <= 80 as size_t {
            _emalloc_80()
        } else if ret_len.wrapping_add(1 as size_t) <= 96 as size_t {
            _emalloc_96()
        } else if ret_len.wrapping_add(1 as size_t) <= 112 as size_t {
            _emalloc_112()
        } else if ret_len.wrapping_add(1 as size_t) <= 128 as size_t {
            _emalloc_128()
        } else if ret_len.wrapping_add(1 as size_t) <= 160 as size_t {
            _emalloc_160()
        } else if ret_len.wrapping_add(1 as size_t) <= 192 as size_t {
            _emalloc_192()
        } else if ret_len.wrapping_add(1 as size_t) <= 224 as size_t {
            _emalloc_224()
        } else if ret_len.wrapping_add(1 as size_t) <= 256 as size_t {
            _emalloc_256()
        } else if ret_len.wrapping_add(1 as size_t) <= 320 as size_t {
            _emalloc_320()
        } else if ret_len.wrapping_add(1 as size_t) <= 384 as size_t {
            _emalloc_384()
        } else if ret_len.wrapping_add(1 as size_t) <= 448 as size_t {
            _emalloc_448()
        } else if ret_len.wrapping_add(1 as size_t) <= 512 as size_t {
            _emalloc_512()
        } else if ret_len.wrapping_add(1 as size_t) <= 640 as size_t {
            _emalloc_640()
        } else if ret_len.wrapping_add(1 as size_t) <= 768 as size_t {
            _emalloc_768()
        } else if ret_len.wrapping_add(1 as size_t) <= 896 as size_t {
            _emalloc_896()
        } else if ret_len.wrapping_add(1 as size_t) <= 1024 as size_t {
            _emalloc_1024()
        } else if ret_len.wrapping_add(1 as size_t) <= 1280 as size_t {
            _emalloc_1280()
        } else if ret_len.wrapping_add(1 as size_t) <= 1536 as size_t {
            _emalloc_1536()
        } else if ret_len.wrapping_add(1 as size_t) <= 1792 as size_t {
            _emalloc_1792()
        } else if ret_len.wrapping_add(1 as size_t) <= 2048 as size_t {
            _emalloc_2048()
        } else if ret_len.wrapping_add(1 as size_t) <= 2560 as size_t {
            _emalloc_2560()
        } else if ret_len.wrapping_add(1 as size_t) <= 3072 as size_t {
            _emalloc_3072()
        } else if ret_len.wrapping_add(1 as size_t) <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(ret_len.wrapping_add(1 as size_t))
        } else {
            _emalloc_huge(ret_len.wrapping_add(1 as size_t))
        }
    } else {
        _emalloc(ret_len.wrapping_add(1 as size_t))
    }) as *mut ::core::ffi::c_char;
    memcpy(
        ret as *mut ::core::ffi::c_void,
        &raw mut (*(*redis_sock).prefix).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*(*redis_sock).prefix).len,
    );
    if *key_len != 0 {
        memcpy(
            ret.offset((*(*redis_sock).prefix).len as isize) as *mut ::core::ffi::c_void,
            *key as *const ::core::ffi::c_void,
            *key_len,
        );
    }
    *ret.offset(ret_len as isize) = '\0' as i32 as ::core::ffi::c_char;
    *key = ret;
    *key_len = ret_len;
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_key_prefix_zstr(
    mut redis_sock: *const RedisSock,
    mut key: *mut zend_string,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_absent((*redis_sock).prefix.is_null()) {
        return zend_string_copy(key as *mut zend_string) as *mut zend_string;
    }
    return redis_string_concat2(
        &raw mut (*(*redis_sock).prefix).val as *mut ::core::ffi::c_char,
        (*(*redis_sock).prefix).len,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_sock_gets(
    mut redis_sock: *mut RedisSock,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: ::core::ffi::c_int,
    mut line_size: *mut size_t,
) -> ::core::ffi::c_int {
    if -(1 as ::core::ffi::c_int)
        == redis_check_eof(
            redis_sock,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
        )
    {
        return -(1 as ::core::ffi::c_int);
    }
    if redis_sock_gets_silent(redis_sock, buf, buf_size, line_size)
        == FAILURE as ::core::ffi::c_int
    {
        if (*redis_sock).port < 0 as ::core::ffi::c_int {
            ap_php_snprintf(
                buf,
                buf_size as size_t,
                b"read error on connection to %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*redis_sock).host).val as *mut ::core::ffi::c_char,
            );
        } else {
            ap_php_snprintf(
                buf,
                buf_size as size_t,
                b"read error on connection to %s:%d\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*(*redis_sock).host).val as *mut ::core::ffi::c_char,
                (*redis_sock).port,
            );
        }
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(redis_exception_ce, buf, 0 as zend_long);
        return FAILURE as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_reply_depth_exceeded(mut redis_sock: *mut RedisSock) {
    redis_sock_disconnect(redis_sock, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    zend_throw_exception(
        redis_exception_ce,
        b"protocol error, reply nesting depth exceeded\0" as *const u8
            as *const ::core::ffi::c_char,
        0 as zend_long,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_reply_type(
    mut redis_sock: *mut RedisSock,
    mut reply_type: *mut REDIS_REPLY_TYPE,
    mut reply_info: *mut ::core::ffi::c_longlong,
) -> ::core::ffi::c_int {
    let mut nread: size_t = 0;
    if -(1 as ::core::ffi::c_int)
        == redis_check_eof(
            redis_sock,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
        )
    {
        *reply_type = TYPE_EOF;
        return -(1 as ::core::ffi::c_int);
    }
    *reply_type = redis_sock_getc(redis_sock) as REDIS_REPLY_TYPE;
    if *reply_type as ::core::ffi::c_int == EOF {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception(
            redis_exception_ce,
            b"socket error on read socket\0" as *const u8 as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if *reply_type as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int
        || *reply_type as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
        || *reply_type as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
    {
        let mut inbuf: [::core::ffi::c_char; 255] = [0; 255];
        if redis_sock_gets(
            redis_sock,
            &raw mut inbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 255]>() as ::core::ffi::c_int,
            &raw mut nread,
        ) < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        *__errno_location() = 0 as ::core::ffi::c_int;
        *reply_info = strtoll(
            &raw mut inbuf as *mut ::core::ffi::c_char,
            &raw mut endptr,
            10 as ::core::ffi::c_int,
        );
        if endptr == &raw mut inbuf as *mut ::core::ffi::c_char
            || endptr
                != (&raw mut inbuf as *mut ::core::ffi::c_char).offset(nread as isize)
            || *__errno_location() == ERANGE
            || inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                != '+' as i32
                && inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    != '-' as i32
                && ((inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
                    < '0' as i32
                    || inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        > '9' as i32)
        {
            redis_sock_disconnect(
                redis_sock,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_throw_exception(
                redis_exception_ce,
                b"protocol error, invalid integer or reply length\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if *reply_type as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
            && (*reply_info < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                || *reply_info
                    > (INT_MAX - 2 as ::core::ffi::c_int) as ::core::ffi::c_longlong)
            || *reply_type as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
                && (*reply_info < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                    || *reply_info > INT_MAX as ::core::ffi::c_longlong)
        {
            redis_sock_disconnect(
                redis_sock,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            zend_throw_exception_ex(
                redis_exception_ce,
                0 as zend_long,
                b"protocol error, invalid reply length\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        *reply_info = 0 as ::core::ffi::c_longlong;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_read_variant_line(
    mut redis_sock: *mut RedisSock,
    mut reply_type: REDIS_REPLY_TYPE,
    mut as_string: ::core::ffi::c_int,
    mut z_ret: *mut zval,
) -> ::core::ffi::c_int {
    let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut len: size_t = 0;
    if redis_sock_gets(
        redis_sock,
        &raw mut inbuf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
        &raw mut len,
    ) < 0 as ::core::ffi::c_int
    {
        (*z_ret).u1.type_info = IS_FALSE as uint32_t;
        return -(1 as ::core::ffi::c_int);
    }
    if reply_type as ::core::ffi::c_int == TYPE_ERR as ::core::ffi::c_int {
        redis_sock_set_err(
            redis_sock,
            &raw mut inbuf as *mut ::core::ffi::c_char,
            len as ::core::ffi::c_int,
        );
        redis_error_throw(redis_sock);
        (*z_ret).u1.type_info = IS_FALSE as uint32_t;
    } else if php_zend_type_core::value_is_nonzero(as_string) {
        let mut __z: *mut zval = z_ret;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut inbuf as *mut ::core::ffi::c_char,
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        (*z_ret).u1.type_info = IS_TRUE as uint32_t;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_variant_bulk(
    mut redis_sock: *mut RedisSock,
    mut size: ::core::ffi::c_long,
    mut z_ret: *mut zval,
) -> ::core::ffi::c_int {
    let mut bytes: ::core::ffi::c_int = 0;
    if size < -(1 as ::core::ffi::c_int) as ::core::ffi::c_long
        || size > (INT_MAX - 2 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        zend_throw_exception_ex(
            redis_exception_ce,
            0 as zend_long,
            b"protocol error, invalid bulk length: %ld\0" as *const u8
                as *const ::core::ffi::c_char,
            size,
        );
        (*z_ret).u1.type_info = IS_FALSE as uint32_t;
        return -(1 as ::core::ffi::c_int);
    }
    bytes = size as ::core::ffi::c_int;
    let mut bulk_resp: *mut ::core::ffi::c_char = redis_sock_read_bulk_reply(
        redis_sock,
        bytes,
    );
    if php_zend_type_core::ptr_is_absent(bulk_resp.is_null()) {
        (*z_ret).u1.type_info = IS_FALSE as uint32_t;
        return -(1 as ::core::ffi::c_int);
    }
    let mut __z: *mut zval = z_ret;
    let mut __s: *mut zend_string = zend_string_init(
        bulk_resp,
        bytes as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    _efree(bulk_resp as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_read_multibulk_depth(
    mut redis_sock: *mut RedisSock,
    mut elements: ::core::ffi::c_longlong,
    mut status_strings: ::core::ffi::c_int,
    mut z_ret: *mut zval,
    mut depth: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut reply_info: ::core::ffi::c_longlong = 0;
    let mut reply_type: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut z_subelem: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut res: ::core::ffi::c_int = 0;
    while elements > 0 as ::core::ffi::c_longlong {
        if redis_read_reply_type(redis_sock, &raw mut reply_type, &raw mut reply_info)
            < 0 as ::core::ffi::c_int
        {
            zend_throw_exception_ex(
                redis_exception_ce,
                0 as zend_long,
                b"protocol error, couldn't parse MULTI-BULK response\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
        match reply_type as ::core::ffi::c_int {
            45 | 43 => {
                redis_read_variant_line(
                    redis_sock,
                    reply_type,
                    status_strings,
                    &raw mut z_subelem,
                );
                add_next_index_zval(z_ret, &raw mut z_subelem);
            }
            58 => {
                redis_zval_long_long(&raw mut z_subelem, reply_info);
                add_next_index_zval(z_ret, &raw mut z_subelem);
            }
            36 => {
                redis_read_variant_bulk(
                    redis_sock,
                    reply_info as ::core::ffi::c_long,
                    &raw mut z_subelem,
                );
                add_next_index_zval(z_ret, &raw mut z_subelem);
            }
            42 => {
                if reply_info < 0 as ::core::ffi::c_longlong
                    && php_zend_type_core::value_is_nonzero((*redis_sock).null_mbulk_as_null as ::core::ffi::c_int)
                {
                    add_next_index_null(z_ret);
                } else {
                    if depth >= REDIS_REPLY_MAX_DEPTH {
                        redis_reply_depth_exceeded(redis_sock);
                        return FAILURE as ::core::ffi::c_int;
                    }
                    redis_array_init_reply(&raw mut z_subelem, reply_info);
                    res = redis_read_multibulk_depth(
                        redis_sock,
                        reply_info,
                        status_strings,
                        &raw mut z_subelem,
                        depth + 1 as ::core::ffi::c_int,
                    );
                    add_next_index_zval(z_ret, &raw mut z_subelem);
                    if res != SUCCESS as ::core::ffi::c_int {
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
            }
            _ => {}
        }
        elements -= 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_multibulk_recursive(
    mut redis_sock: *mut RedisSock,
    mut elements: ::core::ffi::c_longlong,
    mut status_strings: ::core::ffi::c_int,
    mut z_ret: *mut zval,
) -> ::core::ffi::c_int {
    return redis_read_multibulk_depth(
        redis_sock,
        elements,
        status_strings,
        z_ret,
        1 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn variant_reply_generic(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut status_strings: ::core::ffi::c_int,
    mut null_mbulk_as_null: ::core::ffi::c_int,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut reply_type: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut reply_info: ::core::ffi::c_longlong = 0;
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut res: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    if redis_read_reply_type(redis_sock, &raw mut reply_type, &raw mut reply_info)
        < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    match reply_type as ::core::ffi::c_int {
        45 | 43 => {
            res = redis_read_variant_line(
                redis_sock,
                reply_type,
                status_strings,
                &raw mut z_ret,
            );
        }
        58 => {
            redis_zval_long_long(&raw mut z_ret, reply_info);
        }
        36 => {
            res = redis_read_variant_bulk(
                redis_sock,
                reply_info as ::core::ffi::c_long,
                &raw mut z_ret,
            );
        }
        42 => {
            if reply_info > -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong {
                redis_array_init_reply(&raw mut z_ret, reply_info);
                res = redis_read_multibulk_recursive(
                    redis_sock,
                    reply_info,
                    status_strings,
                    &raw mut z_ret,
                );
            } else if php_zend_type_core::value_is_nonzero(null_mbulk_as_null) {
                z_ret.u1.type_info = IS_NULL as uint32_t;
            } else {
                let mut __z: *mut zval = &raw mut z_ret;
                (*__z).value.arr = &raw const zend_empty_array as *mut zend_array
                    as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY as uint32_t;
            }
        }
        _ => {
            zend_throw_exception_ex(
                redis_exception_ce,
                0 as zend_long,
                b"protocol error, got '%c' as reply-type byte\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                reply_type as ::core::ffi::c_int,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    if redis_sock_is_atomic(redis_sock) {
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = &raw mut z_ret;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
    } else {
        zend_hash_next_index_insert_new(
            (*z_tab).value.arr as *mut HashTable,
            &raw mut z_ret,
        );
    }
    return if res < 0 as ::core::ffi::c_int {
        FAILURE as ::core::ffi::c_int
    } else {
        SUCCESS as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_raw_variant_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return variant_reply_generic(
        execute_data,
        return_value,
        redis_sock,
        (*redis_sock).reply_literal as ::core::ffi::c_int,
        (*redis_sock).null_mbulk_as_null as ::core::ffi::c_int,
        z_tab,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_variant_reply(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return variant_reply_generic(
        execute_data,
        return_value,
        redis_sock,
        (ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
            == REDIS_CTX_VARIANT_STRINGS as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int,
        (*redis_sock).null_mbulk_as_null as ::core::ffi::c_int,
        z_tab,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn redis_read_variant_reply_strings(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut redis_sock: *mut RedisSock,
    mut z_tab: *mut zval,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    return variant_reply_generic(
        execute_data,
        return_value,
        redis_sock,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        z_tab,
        ctx,
    );
}
unsafe extern "C" fn redisTrySetAuthArg(
    mut dst: *mut *mut zend_string,
    mut zsrc: *mut zval,
) -> ::core::ffi::c_int {
    if zval_get_type(zsrc) as ::core::ffi::c_int == IS_NULL
        || zval_get_type(zsrc) as ::core::ffi::c_int == IS_FALSE
    {
        return FAILURE as ::core::ffi::c_int;
    }
    *dst = zval_get_string(zsrc as *mut zval);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_extract_auth_info(
    mut ztest: *mut zval,
    mut user: *mut *mut zend_string,
    mut pass: *mut *mut zend_string,
) -> ::core::ffi::c_int {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ht: *const HashTable = ::core::ptr::null::<HashTable>();
    let mut num: ::core::ffi::c_int = 0;
    *pass = ::core::ptr::null_mut::<zend_string>();
    *user = *pass;
    if php_zend_type_core::ptr_is_absent(ztest.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    if zval_get_type(ztest) as ::core::ffi::c_int != IS_ARRAY {
        return redisTrySetAuthArg(pass, ztest);
    }
    ht = (*ztest).value.arr;
    num = zend_hash_num_elements(ht) as ::core::ffi::c_int;
    if num != 1 as ::core::ffi::c_int && num != 2 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"When passing an array as auth it must have one or two elements!\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if num == 2 as ::core::ffi::c_int {
        zv = zend_hash_str_find(
            ht,
            b"user\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(zv.is_null())
            || {
                zv = zend_hash_index_find(ht, 0 as zend_ulong) as *mut zval;
                php_zend_type_core::ptr_is_present(zv.is_null())
            }
        {
            redisTrySetAuthArg(user, zv);
        }
        zv = zend_hash_str_find(
            ht,
            b"pass\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(zv.is_null())
            || {
                zv = zend_hash_index_find(ht, 1 as zend_ulong) as *mut zval;
                php_zend_type_core::ptr_is_present(zv.is_null())
            }
        {
            redisTrySetAuthArg(pass, zv);
        }
    } else {
        zv = zend_hash_str_find(
            ht,
            b"pass\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as *mut zval;
        if php_zend_type_core::ptr_is_present(zv.is_null())
            || {
                zv = zend_hash_index_find(ht, 0 as zend_ulong) as *mut zval;
                php_zend_type_core::ptr_is_present(zv.is_null())
            }
        {
            redisTrySetAuthArg(pass, zv);
        }
    }
    if php_zend_type_core::ptr_is_present((*pass).is_null()) {
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*user).is_null()) {
        zend_string_release(*user);
    }
    *user = ::core::ptr::null_mut::<zend_string>();
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_with_metadata(
    mut zdst: *mut zval,
    mut zsrc: *mut zval,
    mut length: zend_long,
) {
    let mut z_sub: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 2 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(2 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(2 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = zdst;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_next_index_zval(zdst, zsrc);
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 1 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(1 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(1 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut z_sub;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_long_ex(
        &raw mut z_sub,
        b"length\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        length,
    );
    add_next_index_zval(zdst, &raw mut z_sub);
}
#[no_mangle]
pub unsafe extern "C" fn redis_hash_str_find_type(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut type_0: ::core::ffi::c_int,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen as size_t) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) || zval_get_type(zv) as ::core::ffi::c_int != type_0 {
        return ::core::ptr::null_mut::<zval>();
    }
    return zv;
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_double(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut dval: *mut ::core::ffi::c_double,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen as size_t) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    *dval = zval_get_double(zv);
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_bool(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut ival: *mut ::core::ffi::c_int,
) {
    let mut zstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    redis_conf_string(ht, key, keylen as size_t, &raw mut zstr);
    if php_zend_type_core::ptr_is_absent(zstr.is_null()) {
        return;
    }
    *ival = ((*zstr).len
        == (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && zend_binary_strcasecmp(
            &raw mut (*zstr).val as *mut ::core::ffi::c_char,
            (*zstr).len,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0
        || (*zstr).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*zstr).val as *mut ::core::ffi::c_char,
                (*zstr).len,
                b"yes\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        || (*zstr).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*zstr).val as *mut ::core::ffi::c_char,
                (*zstr).len,
                b"1\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0) as ::core::ffi::c_int;
    zend_string_release(zstr as *mut zend_string);
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_zend_bool(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut bval: *mut zend_bool,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen as size_t) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    *bval = zend_is_true(zv) as zend_bool;
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_long(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut lval: *mut zend_long,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen as size_t) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    *lval = zval_get_long(zv);
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_int(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: ::core::ffi::c_int,
    mut ival: *mut ::core::ffi::c_int,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen as size_t) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    *ival = zval_get_long(zv) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_string(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: size_t,
    mut sval: *mut *mut zend_string,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    *sval = zval_get_string(zv as *mut zval);
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_zval(
    mut ht: *mut HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: size_t,
    mut zret: *mut zval,
    mut copy: ::core::ffi::c_int,
    mut dtor: ::core::ffi::c_int,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    let mut __z: *mut zval = zret;
    let mut __zv: *mut zval = zv;
    if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if php_zend_type_core::value_is_nonzero(copy) && php_zend_type_core::value_is_zero(dtor) {
            let mut _z1: *mut zval = __z;
            let mut _z2: *const zval = __zv;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
        } else {
            let mut _z1_0: *mut zval = __z;
            let mut _z2_0: *const zval = __zv;
            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
            (*_z1_0).value.counted = _gc_0;
            (*_z1_0).u1.type_info = _t_0;
        }
    } else {
        let mut _z1_1: *mut zval = __z;
        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
        (*_z1_1).value.counted = _gc_1;
        (*_z1_1).u1.type_info = _t_1;
        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&raw mut (*_gc_1).gc);
        }
        if php_zend_type_core::value_is_nonzero(dtor) || php_zend_type_core::value_is_zero(copy) {
            zval_ptr_dtor(__zv as *mut zval);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn redis_conf_auth(
    mut ht: *const HashTable,
    mut key: *const ::core::ffi::c_char,
    mut keylen: size_t,
    mut user: *mut *mut zend_string,
    mut pass: *mut *mut zend_string,
) {
    let mut zv: *mut zval = zend_hash_str_find(ht, key, keylen) as *mut zval;
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        return;
    }
    redis_extract_auth_info(zv, user, pass);
}
#[no_mangle]
pub unsafe extern "C" fn redisSetScanCursor(mut zv: *mut zval, mut cursor: uint64_t) {
    let mut tmp: [::core::ffi::c_char; 21] = [0; 21];
    let mut len: size_t = 0;
    if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
        zend_string_release((*zv).value.str_0 as *mut zend_string);
    }
    if cursor > ZEND_LONG_MAX as uint64_t {
        len = ap_php_snprintf(
            &raw mut tmp as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t,
            b"%llu\0" as *const u8 as *const ::core::ffi::c_char,
            cursor as ::core::ffi::c_ulonglong,
        ) as size_t;
        let mut __z: *mut zval = zv;
        let mut __s: *mut zend_string = zend_string_init(
            &raw mut tmp as *mut ::core::ffi::c_char,
            len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        let mut __z_0: *mut zval = zv;
        (*__z_0).value.lval = cursor as zend_long;
        (*__z_0).u1.type_info = IS_LONG as uint32_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn redisGetScanCursor(
    mut zv: *mut zval,
    mut was_zero: *mut zend_bool,
) -> uint64_t {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_NULL {
        convert_to_long(zv as *mut zval);
        *was_zero = 0 as ::core::ffi::c_int != 0;
        return 0 as uint64_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
        *was_zero = (*(*zv).value.str_0).len == 1 as size_t
            && *(&raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char)
                .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '0' as i32;
        return strtoull(
            &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
            ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
            10 as ::core::ffi::c_int,
        ) as uint64_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_LONG {
        *was_zero = php_zend_type_core::value_is_zero((*zv).value.lval);
        return (*zv).value.lval as uint64_t;
    }
    zend_type_error(
        b"Scan cursor must be of type int|string|null, %s given\0" as *const u8
            as *const ::core::ffi::c_char,
        zend_zval_type_name(zv),
    );
    *was_zero = 0 as ::core::ffi::c_int != 0;
    return 0 as uint64_t;
}
pub const TCP_NODELAY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_POLLREADABLE: ::core::ffi::c_int = POLLIN | POLLERR | POLLHUP;
pub const ZSTD_CLEVEL_DEFAULT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZSTD_CONTENTSIZE_UNKNOWN: ::core::ffi::c_ulonglong = (0
    as ::core::ffi::c_ulonglong)
    .wrapping_sub(1 as ::core::ffi::c_ulonglong);
pub const ZSTD_CONTENTSIZE_ERROR: ::core::ffi::c_ulonglong = (0
    as ::core::ffi::c_ulonglong)
    .wrapping_sub(2 as ::core::ffi::c_ulonglong);
pub const LZ4HC_CLEVEL_MAX: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn redis_zval_long_long(
    mut zv: *mut zval,
    mut value: ::core::ffi::c_longlong,
) {
    let mut __z: *mut zval = zv;
    (*__z).value.lval = value as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
}
#[inline]
unsafe extern "C" fn redis_sock_read_failed(
    mut redis_sock: *const RedisSock,
) -> zend_bool {
    return php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) || php_zend_type_core::ptr_is_absent((*redis_sock).stream.is_null())
        || (*redis_sock).status as ::core::ffi::c_int
            == REDIS_SOCK_STATUS_FAILED as ::core::ffi::c_int;
}
pub const REDIS_REPLY_MAX_DEPTH: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn redis_array_init_reply(
    mut z: *mut zval,
    mut count: ::core::ffi::c_longlong,
) {
    let mut __arr: *mut zend_array = if 0 != 0 {
        if (if count > 0 as ::core::ffi::c_longlong {
            (if count < 1024 as ::core::ffi::c_longlong {
                count
            } else {
                1024 as ::core::ffi::c_longlong
            })
        } else {
            0 as ::core::ffi::c_longlong
        }) as uint32_t <= 8 as uint32_t
        {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(
                (if count > 0 as ::core::ffi::c_longlong {
                    if count < 1024 as ::core::ffi::c_longlong {
                        count
                    } else {
                        1024 as ::core::ffi::c_longlong
                    }
                } else {
                    0 as ::core::ffi::c_longlong
                }) as uint32_t,
            ) as *mut zend_array
        }
    } else {
        _zend_new_array(
            (if count > 0 as ::core::ffi::c_longlong {
                if count < 1024 as ::core::ffi::c_longlong {
                    count
                } else {
                    1024 as ::core::ffi::c_longlong
                }
            } else {
                0 as ::core::ffi::c_longlong
            }) as uint32_t,
        ) as *mut zend_array
    };
    let mut __z: *mut zval = z;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
}
#[inline]
unsafe extern "C" fn redis_sock_get_line(
    mut redis_sock: *mut RedisSock,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
    mut nread: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let res: *mut ::core::ffi::c_char = _php_stream_get_line(
        (*redis_sock).stream,
        buf,
        buf_size,
        nread,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(res.is_null()) {
        (*redis_sock).rxBytes = (*redis_sock).rxBytes.wrapping_add(*nread);
    }
    return res;
}
#[inline]
unsafe extern "C" fn redis_sock_getc(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let res: ::core::ffi::c_int = _php_stream_getc((*redis_sock).stream)
        as ::core::ffi::c_int;
    if res != EOF {
        (*redis_sock).rxBytes = (*redis_sock).rxBytes.wrapping_add(1);
    }
    return res;
}
#[inline]
unsafe extern "C" fn redis_sock_read_raw(
    mut redis_sock: *mut RedisSock,
    mut buf: *mut ::core::ffi::c_char,
    mut buf_size: size_t,
) -> ssize_t {
    let nread: ssize_t = _php_stream_read((*redis_sock).stream, buf, buf_size)
        as ssize_t;
    if php_zend_type_core::value_is_positive(nread) {
        (*redis_sock).rxBytes = (*redis_sock).rxBytes.wrapping_add(nread as size_t);
    }
    return nread;
}
#[inline]
unsafe extern "C" fn redis_sock_write_raw(
    mut redis_sock: *mut RedisSock,
    mut buf: *const ::core::ffi::c_char,
    mut buf_size: size_t,
) -> ssize_t {
    let nwritten: ssize_t = _php_stream_write((*redis_sock).stream, buf, buf_size)
        as ssize_t;
    if php_zend_type_core::value_is_positive(nwritten) {
        (*redis_sock).txBytes = (*redis_sock).txBytes.wrapping_add(nwritten as size_t);
    }
    return nwritten;
}
#[inline]
unsafe extern "C" fn redis_cmd_free(mut cmd: *mut RedisCmd) {
    redis_cmd_free_ex(cmd, 0 as ::core::ffi::c_int);
}
pub const PHP_JSON_OBJECT_AS_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const PHP_JSON_PARSER_DEFAULT_DEPTH: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn php_json_decode(
    mut return_value: *mut zval,
    mut str: *const ::core::ffi::c_char,
    mut str_len: size_t,
    mut assoc: bool,
    mut depth: zend_long,
) -> zend_result {
    return php_json_decode_ex(
        return_value,
        str,
        str_len,
        (if php_zend_type_core::value_is_nonzero(assoc as ::core::ffi::c_int) {
            PHP_JSON_OBJECT_AS_ARRAY
        } else {
            0 as ::core::ffi::c_int
        }) as zend_long,
        depth,
    );
}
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const LONG_MIN: ::core::ffi::c_long = -__LONG_MAX__ - 1 as ::core::ffi::c_long;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const E2BIG: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_KEEPALIVE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = ::core::ffi::c_long::MAX;
