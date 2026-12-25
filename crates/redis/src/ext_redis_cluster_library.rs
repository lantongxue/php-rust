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
    fn rand() -> ::core::ffi::c_int;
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
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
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
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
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
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_calloc(nmemb: size_t, len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_llist_init(
        l: *mut zend_llist,
        size: size_t,
        dtor: llist_dtor_func_t,
        persistent: ::core::ffi::c_uchar,
    );
    fn zend_llist_add_element(l: *mut zend_llist, element: *const ::core::ffi::c_void);
    fn zend_llist_destroy(l: *mut zend_llist);
    fn zend_llist_count(l: *mut zend_llist) -> size_t;
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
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
    fn zend_hash_index_update(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_fupdate(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_add_empty_element(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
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
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_is_true(op: *const zval) -> bool;
    static mut executor_globals: zend_executor_globals;
    fn zend_register_persistent_resource_ex(
        key: *mut zend_string,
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
    fn _php_stream_write(
        stream: *mut php_stream,
        buf: *const ::core::ffi::c_char,
        count: size_t,
    ) -> ssize_t;
    fn _php_stream_getc(stream: *mut php_stream) -> ::core::ffi::c_int;
    fn gettimeofday(
        __tv: *mut timeval,
        __tz: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    static redis_empty_ctx: RedisCmdCtx;
    fn redis_cmd_create(
        redis_sock: *mut RedisSock,
        kw: *const ::core::ffi::c_char,
        kwlen: size_t,
    ) -> *mut RedisCmd;
    fn redis_cmd_free_ex(cmd: *mut RedisCmd, free_ctx: ::core::ffi::c_int);
    fn redis_cmd_cat_str(
        cmd: *mut RedisCmd,
        str: *const ::core::ffi::c_char,
        len: size_t,
    );
    fn redis_with_metadata(zdst: *mut zval, zsrc: *mut zval, length: zend_long);
    fn redis_sock_read(
        redis_sock: *mut RedisSock,
        buf_len: *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn redis_sock_gets(
        redis_sock: *mut RedisSock,
        buf: *mut ::core::ffi::c_char,
        buf_size: ::core::ffi::c_int,
        line_len: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn redis_sock_gets_silent(
        redis_sock: *mut RedisSock,
        buf: *mut ::core::ffi::c_char,
        buf_size: ::core::ffi::c_int,
        line_size: *mut size_t,
    ) -> ::core::ffi::c_int;
    fn redis_parse_info_response(response: *mut ::core::ffi::c_char, z_ret: *mut zval);
    fn redis_parse_client_list_response(
        response: *mut ::core::ffi::c_char,
        z_ret: *mut zval,
    );
    fn redis_sock_create(
        type_0: RedisSockType,
        host: *const ::core::ffi::c_char,
        host_len: ::core::ffi::c_int,
        port: ::core::ffi::c_int,
        timeout: ::core::ffi::c_double,
        read_timeout: ::core::ffi::c_double,
        persistent: ::core::ffi::c_int,
        persistent_id: *const ::core::ffi::c_char,
        retry_interval: ::core::ffi::c_long,
    ) -> *mut RedisSock;
    fn redis_sock_reconnect(redis_sock: *mut RedisSock) -> ::core::ffi::c_int;
    fn redis_sock_server_open(redis_sock: *mut RedisSock) -> ::core::ffi::c_int;
    fn redis_sock_set_auth(
        redis_sock: *mut RedisSock,
        user: *mut zend_string,
        pass: *mut zend_string,
    );
    fn redis_sock_free_auth(redis_sock: *mut RedisSock);
    fn redis_sock_disconnect(
        redis_sock: *mut RedisSock,
        force: ::core::ffi::c_int,
        is_reset_mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn redis_sock_set_read_timeout(
        redis_sock: *mut RedisSock,
        read_timeout: ::core::ffi::c_double,
    );
    fn redis_sock_read_bulk_reply(
        redis_sock: *mut RedisSock,
        bytes: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn redis_read_xclaim_reply(
        redis_sock: *mut RedisSock,
        count: ::core::ffi::c_int,
        is_xautoclaim: ::core::ffi::c_int,
        rv: *mut zval,
    ) -> ::core::ffi::c_int;
    fn redis_read_vinfo_response(
        redis_sock: *mut RedisSock,
        z_ret: *mut zval,
        count: ::core::ffi::c_longlong,
    ) -> ::core::ffi::c_int;
    fn redis_read_vemb_response(
        redis_sock: *mut RedisSock,
        z_ret: *mut zval,
        count: ::core::ffi::c_longlong,
    ) -> ::core::ffi::c_int;
    fn redis_read_vlinks_response(
        redis_sock: *mut RedisSock,
        z_ret: *mut zval,
        elements: ::core::ffi::c_longlong,
        ctx: RedisCmdCtx,
    ) -> ::core::ffi::c_int;
    fn redis_deserialize_vgetattr_reply(
        z_ret: *mut zval,
        reply: *const ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn redis_sock_write(
        redis_sock: *mut RedisSock,
        cmd: *const ::core::ffi::c_char,
        sz: size_t,
    ) -> ::core::ffi::c_int;
    fn redis_check_eof(
        redis_sock: *mut RedisSock,
        no_retry: zend_bool,
        no_throw: zend_bool,
    ) -> ::core::ffi::c_int;
    fn redis_free_socket(redis_sock: *mut RedisSock);
    fn redis_sock_set_context(redis_sock: *mut RedisSock, ht: *mut HashTable);
    fn redis_sock_free_context(redis_sock: *mut RedisSock);
    fn redis_key_prefix_zstr(
        redis_sock: *const RedisSock,
        key: *mut zend_string,
    ) -> *mut zend_string;
    fn redis_unpack(
        redis_sock: *const RedisSock,
        val: *const ::core::ffi::c_char,
        val_len: ::core::ffi::c_int,
        z_ret: *mut zval,
    ) -> ::core::ffi::c_int;
    fn redis_read_stream_messages(
        redis_sock: *mut RedisSock,
        count: ::core::ffi::c_int,
        z_ret: *mut zval,
    ) -> ::core::ffi::c_int;
    fn redis_read_stream_messages_multi(
        redis_sock: *mut RedisSock,
        count: ::core::ffi::c_int,
        z_ret: *mut zval,
    ) -> ::core::ffi::c_int;
    fn redis_read_xinfo_response(
        redis_sock: *mut RedisSock,
        z_ret: *mut zval,
        elements: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn redis_read_mpop_response(
        redis_sock: *mut RedisSock,
        zdst: *mut zval,
        elements: ::core::ffi::c_int,
        ctx: RedisCmdCtx,
    ) -> ::core::ffi::c_int;
    fn redis_read_acl_getuser_reply(
        redis_sock: *mut RedisSock,
        zret: *mut zval,
        len: ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn redis_read_acl_log_reply(
        redis_sock: *mut RedisSock,
        zret: *mut zval,
        count: ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn redis_read_reply_type(
        redis_sock: *mut RedisSock,
        reply_type: *mut REDIS_REPLY_TYPE,
        reply_info: *mut ::core::ffi::c_longlong,
    ) -> ::core::ffi::c_int;
    fn redis_reply_depth_exceeded(redis_sock: *mut RedisSock);
    fn redis_read_geosearch_response(
        zdst: *mut zval,
        redis_sock: *mut RedisSock,
        elements: ::core::ffi::c_longlong,
        options: uintptr_t,
    ) -> ::core::ffi::c_int;
    fn redis_read_lpos_response(
        zdst: *mut zval,
        redis_sock: *mut RedisSock,
        reply_type: ::core::ffi::c_char,
        elements: ::core::ffi::c_longlong,
        ctx: RedisCmdCtx,
    ) -> ::core::ffi::c_int;
    static mut redis_cluster_exception_ce: *mut zend_class_entry;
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
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type ssize_t = isize;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> (),
>;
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
pub struct RedisCmd {
    pub redis_sock: *mut RedisSock,
    pub slot: ::core::ffi::c_short,
    pub s: smart_string,
    pub ctx: RedisCmdCtx,
    pub argc: uint32_t,
    pub head: *mut ::core::ffi::c_char,
}
pub type CLUSTER_REDIR_TYPE = ::core::ffi::c_uint;
pub const REDIR_ASK: CLUSTER_REDIR_TYPE = 2;
pub const REDIR_MOVED: CLUSTER_REDIR_TYPE = 1;
pub const REDIR_NONE: CLUSTER_REDIR_TYPE = 0;
pub type mbulk_cb = Option<
    unsafe extern "C" fn(
        *mut RedisSock,
        *mut zval,
        ::core::ffi::c_longlong,
        RedisCmdCtx,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisSlotRange {
    pub low: ::core::ffi::c_ushort,
    pub high: ::core::ffi::c_ushort,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisCachedHost {
    pub addr: *mut zend_string,
    pub port: ::core::ffi::c_ushort,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisCachedMaster {
    pub host: redisCachedHost,
    pub slot: *mut redisSlotRange,
    pub slots: size_t,
    pub slave: *mut redisCachedHost,
    pub slaves: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisCachedCluster {
    pub hash: *mut zend_string,
    pub master: *mut redisCachedMaster,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisClusterNode {
    pub sock: *mut RedisSock,
    pub slot: ::core::ffi::c_short,
    pub slots: zend_llist,
    pub slave: ::core::ffi::c_ushort,
    pub slaves: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clusterFoldItem {
    pub callback: cluster_cb,
    pub slot: ::core::ffi::c_ushort,
    pub ctx: RedisCmdCtx,
    pub next: *mut clusterFoldItem,
    pub flags: uint8_t,
}
pub type cluster_cb = Option<
    unsafe extern "C" fn(
        *mut zend_execute_data,
        *mut zval,
        *mut redisCluster,
        RedisCmdCtx,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisCluster {
    pub flags: *mut RedisSock,
    pub waitms: ::core::ffi::c_long,
    pub readonly: ::core::ffi::c_short,
    pub failover: ::core::ffi::c_short,
    pub session_key_missing: zend_bool,
    pub seeds: *mut HashTable,
    pub master: [*mut redisClusterNode; 16384],
    pub nodes: *mut HashTable,
    pub multi_head: *mut clusterFoldItem,
    pub multi_curr: *mut clusterFoldItem,
    pub multi_len: [::core::ffi::c_schar; 16384],
    pub multi_resp: zval,
    pub clusterdown: ::core::ffi::c_short,
    pub cache_key: *mut zend_string,
    pub redirections: uint64_t,
    pub err: *mut zend_string,
    pub cmd_slot: ::core::ffi::c_ushort,
    pub cmd_sock: *mut RedisSock,
    pub subscribed_slot: ::core::ffi::c_short,
    pub line_reply: [::core::ffi::c_char; 1024],
    pub reply_type: REDIS_REPLY_TYPE,
    pub reply_len: ::core::ffi::c_longlong,
    pub redir_type: CLUSTER_REDIR_TYPE,
    pub redir_host: [::core::ffi::c_char; 255],
    pub redir_host_len: ::core::ffi::c_int,
    pub redir_slot: ::core::ffi::c_ushort,
    pub redir_port: ::core::ffi::c_ushort,
    pub std: zend_object,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clusterDistList {
    pub keys: *mut *mut zend_string,
    pub len: size_t,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clusterMultiCtx {
    pub z_multi: zval,
    pub count: ::core::ffi::c_int,
    pub last: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clusterMultiCmd {
    pub kw: *const ::core::ffi::c_char,
    pub kw_len: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub cmd: *mut RedisCmd,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clusterReply {
    pub type_0: REDIS_REPLY_TYPE,
    pub integer: ::core::ffi::c_longlong,
    pub len: ::core::ffi::c_longlong,
    pub str_0: *mut ::core::ffi::c_char,
    pub elements: ::core::ffi::c_longlong,
    pub element: *mut *mut clusterReply,
}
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
pub const RAND_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atof(
    mut __nptr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    return strtod(__nptr, NULL as *mut *mut ::core::ffi::c_char);
}
pub const INT64_MAX: i64 = i64::MAX;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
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
#[inline(always)]
unsafe extern "C" fn add_assoc_bool(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut b: bool,
) {
    add_assoc_bool_ex(arg, key, strlen(key), b);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_zval(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut value: *mut zval,
) {
    add_assoc_zval_ex(arg, key, strlen(key), value);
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
#[inline(always)]
unsafe extern "C" fn zend_llist_get_first(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_first_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
}
#[inline(always)]
unsafe extern "C" fn zend_llist_get_next(
    mut l: *mut zend_llist,
) -> *mut ::core::ffi::c_void {
    return zend_llist_get_next_ex(l, ::core::ptr::null_mut::<zend_llist_position>());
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
pub const HASH_NOMEM: *mut zval = -(1 as ::core::ffi::c_int) as *mut zval;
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
unsafe extern "C" fn zend_hash_index_fupdate_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut fallible: bool,
) -> *mut ::core::ffi::c_void {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    if fallible {
        zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if (zv == -(1 as ::core::ffi::c_int) as *mut zval) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return HASH_NOMEM as *mut ::core::ffi::c_void;
        }
    } else {
        zv = zend_hash_index_update(ht, h, &raw mut tmp);
    }
    return (*zv).value.ptr;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_update_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    return zend_hash_index_fupdate_ptr(ht, h, pData, php_zend_type_core::value_is_nonzero(false_0));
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
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL_1 };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_ptr(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_index_find(ht, h);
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
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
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
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 5845218878545276843;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 5845218878545276843;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        5845218878545276843 => {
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
pub const REDIS_FAILOVER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_FAILOVER_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REDIS_FAILOVER_DISTRIBUTE_SLAVES: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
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
pub const RESP_MULTI_CMD: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<
        [u8; 16],
        [::core::ffi::c_char; 16],
    >(*b"*1\r\n$5\r\nMULTI\r\n\0")
};
#[inline]
unsafe extern "C" fn redis_cmd_free(mut cmd: *mut RedisCmd) {
    redis_cmd_free_ex(cmd, 0 as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn redis_zval_long_long(
    mut zv: *mut zval,
    mut value: ::core::ffi::c_longlong,
) {
    let mut __z: *mut zval = zv;
    (*__z).value.lval = value as zend_long;
    (*__z).u1.type_info = IS_LONG as uint32_t;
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
pub const REDIS_CLUSTER_SLOTS: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
pub const REDIS_CLUSTER_MOD: ::core::ffi::c_int = REDIS_CLUSTER_SLOTS
    - 1 as ::core::ffi::c_int;
pub const RESP_CLUSTER_SLOTS_CMD: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<
        [u8; 29],
        [::core::ffi::c_char; 29],
    >(*b"*2\r\n$7\r\nCLUSTER\r\n$5\r\nSLOTS\r\n\0")
};
#[inline(always)]
unsafe extern "C" fn cluster_is_moved(
    mut p: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    return len
        >= (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize)
        && memcmp(
            p as *const ::core::ffi::c_void,
            b"MOVED \0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn cluster_is_ask(
    mut p: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    return len
        >= (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize)
        && memcmp(
            p as *const ::core::ffi::c_void,
            b"ASK \0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0;
}
pub const MOVED_LEN: usize = (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
    as usize)
    .wrapping_sub(1 as usize);
pub const ASK_LEN: usize = (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
    .wrapping_sub(1 as usize);
pub const CLUSTER_KEYDIST_ALLOC: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn cluster_redir_matches(
    mut c: *const redisCluster,
    mut sock: *const RedisSock,
) -> zend_bool {
    return (*sock).port == (*c).redir_port as ::core::ffi::c_int
        && (*(*sock).host).len == (*c).redir_host_len as size_t
        && memcmp(
            &raw mut (*(*sock).host).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            &raw const (*c).redir_host as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (*c).redir_host_len as size_t,
        ) == 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_clear_error(mut c: *mut redisCluster) {
    if php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        zend_string_release((*c).err as *mut zend_string);
        (*c).err = ::core::ptr::null_mut::<zend_string>();
    }
    (*c).clusterdown = 0 as ::core::ffi::c_short;
}
#[inline(always)]
unsafe extern "C" fn cluster_clear_reply(mut c: *mut redisCluster) {
    *(&raw mut (*c).line_reply as *mut ::core::ffi::c_char) = '\0' as i32
        as ::core::ffi::c_char;
    (*c).reply_len = 0 as ::core::ffi::c_longlong;
}
#[inline(always)]
unsafe extern "C" fn cluster_slot(
    mut c: *const redisCluster,
    mut slot: ::core::ffi::c_ushort,
) -> *mut redisClusterNode {
    return (*c).master[slot as usize];
}
#[inline(always)]
unsafe extern "C" fn cluster_slot_master_sock(
    mut c: *const redisCluster,
    mut slot: ::core::ffi::c_ushort,
) -> *mut RedisSock {
    return (*cluster_slot(c, slot)).sock;
}
#[inline(always)]
unsafe extern "C" fn cluster_slot_slaves(
    mut c: *const redisCluster,
    mut slot: ::core::ffi::c_ushort,
) -> *mut HashTable {
    return (*cluster_slot(c, slot)).slaves;
}
#[inline(always)]
unsafe extern "C" fn cluster_node_is_master(
    mut c: *const redisCluster,
    mut node: *const redisClusterNode,
) -> zend_bool {
    return php_zend_type_core::value_is_positive((*node).slots.count)
        || (*c).master[(*node).slot as usize] == node as *mut redisClusterNode;
}
#[inline(always)]
unsafe extern "C" fn cluster_is_atomic(mut c: *const redisCluster) -> zend_bool {
    return (*(*c).flags).mode as ::core::ffi::c_int != MULTI;
}
#[no_mangle]
pub static mut le_cluster_slot_cache: ::core::ffi::c_int = 0;
unsafe extern "C" fn cluster_parse_reply_len(
    mut c: *mut redisCluster,
    mut reply_type: REDIS_REPLY_TYPE,
    mut line_len: size_t,
) -> ::core::ffi::c_int {
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if reply_type as ::core::ffi::c_int == TYPE_LINE as ::core::ffi::c_int {
        (*c).reply_len = line_len as ::core::ffi::c_longlong;
        return SUCCESS as ::core::ffi::c_int;
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    let n: ::core::ffi::c_longlong = strtoll(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_longlong;
    if !(endptr == &raw mut (*c).line_reply as *mut ::core::ffi::c_char
        || *endptr as ::core::ffi::c_int != '\0' as i32 || *__errno_location() == ERANGE)
    {
        if !(reply_type as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
            && (n < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                || n > (INT_MAX - 2 as ::core::ffi::c_int) as ::core::ffi::c_longlong)
            || reply_type as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
                && (n < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                    || n > INT_MAX as ::core::ffi::c_longlong))
        {
            (*c).reply_len = n;
            return SUCCESS as ::core::ffi::c_int;
        }
    }
    zend_throw_exception_ex(
        redis_cluster_exception_ce,
        0 as zend_long,
        b"protocol error, invalid reply length\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_free_reply(
    mut reply: *mut clusterReply,
    mut free_data: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_longlong = 0;
    match (*reply).type_0 as ::core::ffi::c_int {
        45 | 43 | 36 => {
            if php_zend_type_core::value_is_nonzero(free_data) && php_zend_type_core::ptr_is_present((*reply).str_0.is_null()) {
                _efree((*reply).str_0 as *mut ::core::ffi::c_void);
            }
        }
        42 => {
            if php_zend_type_core::ptr_is_present((*reply).element.is_null()) {
                if (*reply).elements > 0 as ::core::ffi::c_longlong {
                    i = 0 as ::core::ffi::c_longlong;
                    while i < (*reply).elements
                        && !(*(*reply).element.offset(i as isize)).is_null()
                    {
                        cluster_free_reply(
                            *(*reply).element.offset(i as isize) as *mut clusterReply,
                            free_data,
                        );
                        i += 1;
                    }
                }
                _efree((*reply).element as *mut ::core::ffi::c_void);
            }
        }
        _ => {}
    }
    _efree(reply as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cluster_multibulk_resp_recursive(
    mut sock: *mut RedisSock,
    mut elements: size_t,
    mut element: *mut *mut clusterReply,
    mut status_strings: ::core::ffi::c_int,
    mut depth: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut sz: size_t = 0;
    let mut r: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut len: ::core::ffi::c_longlong = 0;
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    i = 0 as ::core::ffi::c_int;
    while (i as size_t) < elements {
        let ref mut fresh0 = *element.offset(i as isize);
        *fresh0 = _ecalloc(1 as size_t, ::core::mem::size_of::<clusterReply>() as size_t)
            as *mut clusterReply;
        r = *fresh0;
        if redis_read_reply_type(sock, &raw mut (*r).type_0, &raw mut len)
            < 0 as ::core::ffi::c_int
        {
            return FAILURE as ::core::ffi::c_int;
        }
        (*r).len = len;
        match (*r).type_0 as ::core::ffi::c_int {
            45 | 43 => {
                if redis_sock_gets(
                    sock,
                    &raw mut buf as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        as ::core::ffi::c_int,
                    &raw mut sz,
                ) < 0 as ::core::ffi::c_int
                {
                    return FAILURE as ::core::ffi::c_int;
                }
                (*r).len = sz as ::core::ffi::c_longlong;
                if php_zend_type_core::value_is_nonzero(status_strings) {
                    (*r).str_0 = _estrndup(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        (*r).len as size_t,
                    );
                }
            }
            58 => {
                (*r).integer = len;
            }
            36 => {
                if (*r).len >= 0 as ::core::ffi::c_longlong {
                    (*r).str_0 = redis_sock_read_bulk_reply(
                        sock,
                        (*r).len as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_absent((*r).str_0.is_null()) {
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
            }
            42 => {
                (*r).elements = (*r).len;
                if (*r).elements > 0 as ::core::ffi::c_longlong {
                    if depth >= REDIS_REPLY_MAX_DEPTH {
                        redis_reply_depth_exceeded(sock);
                        return FAILURE as ::core::ffi::c_int;
                    }
                    (*r).element = _ecalloc(
                        (*r).len as size_t,
                        ::core::mem::size_of::<*mut clusterReply>() as size_t,
                    ) as *mut *mut clusterReply;
                    if cluster_multibulk_resp_recursive(
                        sock,
                        (*r).elements as size_t,
                        (*r).element as *mut *mut clusterReply,
                        status_strings,
                        depth + 1 as ::core::ffi::c_int,
                    ) < 0 as ::core::ffi::c_int
                    {
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
            }
            _ => return FAILURE as ::core::ffi::c_int,
        }
        i += 1;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_slot_sock(
    mut c: *const redisCluster,
    mut slot: ::core::ffi::c_ushort,
    mut slaveidx: zend_ulong,
) -> *mut RedisSock {
    let mut node: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    if php_zend_type_core::value_is_zero(slaveidx) {
        return cluster_slot_master_sock(c, slot);
    }
    if cluster_slot_slaves(c, slot).is_null()
        || {
            node = zend_hash_index_find_ptr(cluster_slot_slaves(c, slot), slaveidx)
                as *const redisClusterNode;
            php_zend_type_core::ptr_is_absent(node.is_null())
        }
    {
        return ::core::ptr::null_mut::<RedisSock>();
    }
    return (*node).sock;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_read_resp(
    mut c: *const redisCluster,
    mut status_strings: ::core::ffi::c_int,
) -> *mut clusterReply {
    return cluster_read_sock_resp(
        (*c).cmd_sock,
        (*c).reply_type,
        if php_zend_type_core::value_is_nonzero(status_strings) {
            &raw const (*c).line_reply as *const ::core::ffi::c_char
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
        (*c).reply_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_read_sock_resp(
    mut redis_sock: *mut RedisSock,
    mut type_0: REDIS_REPLY_TYPE,
    mut line_reply: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_longlong,
) -> *mut clusterReply {
    let mut r: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    r = _ecalloc(1 as size_t, ::core::mem::size_of::<clusterReply>() as size_t)
        as *mut clusterReply;
    (*r).type_0 = type_0;
    let mut current_block_24: u64;
    match (*r).type_0 as ::core::ffi::c_int {
        58 => {
            (*r).integer = len;
            current_block_24 = 224731115979188411;
        }
        43 => {
            if php_zend_type_core::ptr_is_present(line_reply.is_null()) {
                (*r).str_0 = _estrndup(line_reply, len as size_t);
                (*r).len = len;
            }
            current_block_24 = 11819618509374406965;
        }
        45 => {
            current_block_24 = 11819618509374406965;
        }
        36 => {
            (*r).len = len;
            (*r).str_0 = redis_sock_read_bulk_reply(
                redis_sock,
                len as ::core::ffi::c_int,
            );
            if (*r).len != -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                && php_zend_type_core::ptr_is_absent((*r).str_0.is_null())
            {
                cluster_free_reply(r, 1 as ::core::ffi::c_int);
                return ::core::ptr::null_mut::<clusterReply>();
            }
            current_block_24 = 224731115979188411;
        }
        42 => {
            (*r).elements = len;
            if (*r).elements > 0 as ::core::ffi::c_longlong {
                (*r).element = _ecalloc(
                    len as size_t,
                    ::core::mem::size_of::<*mut clusterReply>() as size_t,
                ) as *mut *mut clusterReply;
                if cluster_multibulk_resp_recursive(
                    redis_sock,
                    len as size_t,
                    (*r).element as *mut *mut clusterReply,
                    (line_reply != NULL_2 as *const ::core::ffi::c_char)
                        as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                ) < 0 as ::core::ffi::c_int
                {
                    cluster_free_reply(r, 1 as ::core::ffi::c_int);
                    return ::core::ptr::null_mut::<clusterReply>();
                }
            }
            current_block_24 = 224731115979188411;
        }
        _ => {
            cluster_free_reply(r, 1 as ::core::ffi::c_int);
            return ::core::ptr::null_mut::<clusterReply>();
        }
    }
    match current_block_24 {
        224731115979188411 => {}
        _ => return r,
    }
    return r;
}
#[inline(always)]
unsafe extern "C" fn cluster_sock_live(mut redis_sock: *mut RedisSock) -> zend_bool {
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        return 0 as ::core::ffi::c_int != 0;
    }
    if redis_sock_server_open(redis_sock) != 0 as ::core::ffi::c_int
        || php_zend_type_core::ptr_is_absent((*redis_sock).stream.is_null())
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return redis_check_eof(
        redis_sock,
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    ) == 0 as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_write_payload(
    mut redis_sock: *mut RedisSock,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    let nwritten: ssize_t = redis_sock_write_raw(redis_sock, buf, len) as ssize_t;
    return php_zend_type_core::value_is_nonnegative(nwritten) && nwritten as size_t == len;
}
#[inline(always)]
unsafe extern "C" fn cluster_send_payload(
    mut redis_sock: *mut RedisSock,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    return php_zend_type_core::value_is_nonzero(cluster_sock_live(redis_sock) as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(cluster_write_payload(redis_sock, buf, len) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_reply_type(
    mut redis_sock: *mut RedisSock,
    mut type_0: REDIS_REPLY_TYPE,
) -> zend_bool {
    if redis_check_eof(
        redis_sock,
        1 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    ) != 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int != 0;
    }
    return redis_sock_getc(redis_sock) == type_0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_send_direct(
    mut redis_sock: *mut RedisSock,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: size_t,
    mut type_0: REDIS_REPLY_TYPE,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut len: size_t = 0;
    if !cluster_send_payload(redis_sock, cmd, cmd_len) {
        return -(1 as ::core::ffi::c_int);
    }
    if !cluster_validate_reply_type(redis_sock, type_0)
        || redis_sock_gets_silent(
            redis_sock,
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
            &raw mut len,
        ) < 0 as ::core::ffi::c_int
    {
        redis_sock_disconnect(
            redis_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_send_asking(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    return cluster_send_direct(
        redis_sock,
        b"*1\r\n$6\r\nASKING\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as size_t)
            .wrapping_sub(1 as size_t),
        TYPE_LINE,
    );
}
unsafe extern "C" fn cluster_send_readonly(
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    if (*redis_sock).readonly {
        return 0 as ::core::ffi::c_int;
    }
    let ret: ::core::ffi::c_int = cluster_send_direct(
        redis_sock,
        b"*1\r\n$8\r\nREADONLY\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
            .wrapping_sub(1 as size_t),
        TYPE_LINE,
    ) as ::core::ffi::c_int;
    (*redis_sock).readonly = php_zend_type_core::value_is_zero(ret);
    return ret;
}
unsafe extern "C" fn cluster_send_replica_payload(
    mut redis_sock: *mut RedisSock,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    return php_zend_type_core::value_is_nonzero(cluster_sock_live(redis_sock) as ::core::ffi::c_int)
        && cluster_send_readonly(redis_sock) == 0 as ::core::ffi::c_int
        && php_zend_type_core::value_is_nonzero(cluster_write_payload(redis_sock, buf, len) as ::core::ffi::c_int);
}
unsafe extern "C" fn cluster_send_multi(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
) -> ::core::ffi::c_int {
    if cluster_send_direct(
        cluster_slot_master_sock(c, slot as ::core::ffi::c_ushort),
        b"*1\r\n$5\r\nMULTI\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
        TYPE_LINE,
    ) == 0 as ::core::ffi::c_int
    {
        (*(*c).flags).txBytes = ((*(*c).flags).txBytes as ::core::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        (*(*c).cmd_sock).mode = MULTI as ::core::ffi::c_short;
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_send_exec(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
) -> ::core::ffi::c_int {
    let retval: ::core::ffi::c_int = cluster_send_slot(
        c,
        slot,
        b"*1\r\n$4\r\nEXEC\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        TYPE_MULTIBULK,
    ) as ::core::ffi::c_int;
    (*c).multi_len[(*(*c).master[slot as usize]).slot as usize] = (if (*c).reply_len
        > 0 as ::core::ffi::c_longlong
    {
        1 as ::core::ffi::c_int
    } else {
        -(1 as ::core::ffi::c_int)
    }) as ::core::ffi::c_schar;
    return retval;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_send_discard(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
) -> ::core::ffi::c_int {
    if cluster_send_direct(
        cluster_slot_master_sock(c, slot as ::core::ffi::c_ushort),
        b"*1\r\n$7\r\nDISCARD\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
            .wrapping_sub(1 as size_t),
        TYPE_LINE,
    ) != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn cluster_dist_free_ht(mut p: *mut zval) {
    let mut dl: *mut clusterDistList = (*p).value.ptr as *mut clusterDistList;
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*dl).len {
        zend_string_release(*(*dl).keys.offset(i as isize) as *mut zend_string);
        i = i.wrapping_add(1);
    }
    _efree((*dl).keys as *mut ::core::ffi::c_void);
    _efree(dl as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_dist_create() -> *mut HashTable {
    let mut ret: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    ret = (if 0 != 0 {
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
        ret,
        0 as uint32_t,
        Some(cluster_dist_free_ht as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_dist_free(mut ht: *mut HashTable) {
    zend_hash_destroy(ht);
    _efree(ht as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cluster_dl_create() -> *mut clusterDistList {
    let mut dl: *mut clusterDistList = ::core::ptr::null_mut::<clusterDistList>();
    dl = (if 0 != 0 {
        if ::core::mem::size_of::<clusterDistList>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<clusterDistList>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<clusterDistList>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<clusterDistList>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<clusterDistList>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<clusterDistList>() as size_t)
    }) as *mut clusterDistList;
    (*dl).keys = (if 0 != 0 {
        if (8 as usize).wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (8 as usize)
            .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (8 as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as size_t),
            )
        } else {
            _emalloc_huge(
                (8 as size_t)
                    .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as size_t),
            )
        }
    } else {
        _emalloc(
            (8 as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as size_t),
        )
    }) as *mut *mut zend_string;
    (*dl).size = CLUSTER_KEYDIST_ALLOC as size_t;
    (*dl).len = 0 as size_t;
    return dl;
}
unsafe extern "C" fn cluster_dl_add_key(
    mut dl: *mut clusterDistList,
    mut key: *mut zend_string,
) {
    if (*dl).len == (*dl).size {
        (*dl).keys = _safe_erealloc(
            (*dl).keys as *mut ::core::ffi::c_void,
            (*dl).size,
            (2 as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut zend_string>() as size_t),
            0 as size_t,
        ) as *mut *mut zend_string;
        (*dl).size = (*dl).size.wrapping_mul(2 as size_t);
    }
    let fresh1 = (*dl).len;
    (*dl).len = (*dl).len.wrapping_add(1);
    let ref mut fresh2 = *(*dl).keys.offset(fresh1 as isize);
    *fresh2 = key;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_dist_add_key(
    mut c: *const redisCluster,
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
) -> ::core::ffi::c_int {
    let mut dl: *mut clusterDistList = ::core::ptr::null_mut::<clusterDistList>();
    key = redis_key_prefix_zstr((*c).flags, key);
    let slot: ::core::ffi::c_short = cluster_hash_key_zstr(key) as ::core::ffi::c_short;
    if (*c).master[slot as usize].is_null() {
        zend_string_release(key as *mut zend_string);
        return FAILURE as ::core::ffi::c_int;
    }
    dl = zend_hash_index_find_ptr(ht, slot as zend_ulong) as *mut clusterDistList;
    if php_zend_type_core::ptr_is_absent(dl.is_null()) {
        dl = cluster_dl_create();
        zend_hash_index_update_ptr(
            ht,
            slot as zend_ulong,
            dl as *mut ::core::ffi::c_void,
        );
    }
    cluster_dl_add_key(dl, key);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_multi_free(mut mc: *mut clusterMultiCmd) {
    redis_cmd_free((*mc).cmd);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_multi_add(
    mut mc: *mut clusterMultiCmd,
    mut data: *const ::core::ffi::c_char,
    mut data_len: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_absent((*mc).cmd.is_null()) {
        (*mc).cmd = redis_cmd_create(
            ::core::ptr::null_mut::<RedisSock>(),
            (*mc).kw,
            (*mc).kw_len as size_t,
        );
    }
    (*mc).argc += 1;
    redis_cmd_cat_str((*mc).cmd, data, data_len as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_multi_fini(mut mc: *mut clusterMultiCmd) {
    if php_zend_type_core::ptr_is_absent((*mc).cmd.is_null()) {
        (*mc).cmd = redis_cmd_create(
            ::core::ptr::null_mut::<RedisSock>(),
            (*mc).kw,
            (*mc).kw_len as size_t,
        );
    }
}
unsafe extern "C" fn cluster_set_err(
    mut c: *mut redisCluster,
    mut err: *const ::core::ffi::c_char,
    mut err_len: ::core::ffi::c_int,
) {
    if php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        zend_string_release((*c).err as *mut zend_string);
        (*c).err = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_present(err.is_null()) && err_len > 0 as ::core::ffi::c_int {
        (*c).err = zend_string_init(err, err_len as size_t, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
        if err_len as usize
            >= (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize)
            && memcmp(
                err as *const ::core::ffi::c_void,
                b"CLUSTERDOWN\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            (*c).clusterdown = 1 as ::core::ffi::c_short;
        }
    }
}
unsafe extern "C" fn ht_free_slave(mut data: *mut zval) {
    let mut node: *mut redisClusterNode = (*data).value.ptr as *mut redisClusterNode;
    if php_zend_type_core::ptr_is_present(node.is_null()) {
        cluster_free_node(node);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_hash_key(
    mut key: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_ushort {
    let mut s: ::core::ffi::c_int = 0;
    let mut e: ::core::ffi::c_int = 0;
    s = 0 as ::core::ffi::c_int;
    while s < len {
        if *key.offset(s as isize) as ::core::ffi::c_int == '{' as i32 {
            break;
        }
        s += 1;
    }
    if s == len {
        return (crc16(key, len) as ::core::ffi::c_int & REDIS_CLUSTER_MOD)
            as ::core::ffi::c_ushort;
    }
    e = s + 1 as ::core::ffi::c_int;
    while e < len {
        if *key.offset(e as isize) as ::core::ffi::c_int == '}' as i32 {
            break;
        }
        e += 1;
    }
    if e == len || e == s + 1 as ::core::ffi::c_int {
        return (crc16(key, len) as ::core::ffi::c_int & REDIS_CLUSTER_MOD)
            as ::core::ffi::c_ushort;
    }
    return (crc16(
        key.offset(s as isize).offset(1 as ::core::ffi::c_int as isize),
        e - s - 1 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int & REDIS_CLUSTER_MOD) as ::core::ffi::c_ushort;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_hash_key_zstr(
    mut key: *const zend_string,
) -> ::core::ffi::c_ushort {
    return cluster_hash_key(
        &raw const (*key).val as *const ::core::ffi::c_char,
        (*key).len as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn mstime() -> ::core::ffi::c_longlong {
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut mst: ::core::ffi::c_longlong = 0;
    gettimeofday(&raw mut tv, NULL_2);
    mst = tv.tv_sec as ::core::ffi::c_longlong * 1000 as ::core::ffi::c_longlong;
    mst += (tv.tv_usec / 1000 as __suseconds_t) as ::core::ffi::c_longlong;
    return mst;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_hash_key_zval(
    mut z_key: *const zval,
) -> ::core::ffi::c_ushort {
    let mut kptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut buf: [::core::ffi::c_char; 255] = [0; 255];
    let mut klen: ::core::ffi::c_int = 0;
    match zval_get_type(z_key) as ::core::ffi::c_int {
        IS_STRING => {
            kptr = &raw mut (*(*z_key).value.str_0).val as *mut ::core::ffi::c_char;
            klen = (*(*z_key).value.str_0).len as ::core::ffi::c_int;
        }
        IS_LONG => {
            klen = ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 255]>() as size_t,
                b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*z_key).value.lval,
            );
            kptr = &raw mut buf as *mut ::core::ffi::c_char;
        }
        IS_DOUBLE => {
            klen = ap_php_snprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 255]>() as size_t,
                b"%f\0" as *const u8 as *const ::core::ffi::c_char,
                (*z_key).value.dval,
            );
            kptr = &raw mut buf as *mut ::core::ffi::c_char;
        }
        IS_ARRAY => {
            kptr = b"Array\0" as *const u8 as *const ::core::ffi::c_char;
            klen = (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int;
        }
        IS_OBJECT => {
            kptr = b"Object\0" as *const u8 as *const ::core::ffi::c_char;
            klen = (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int;
        }
        _ => {
            kptr = b"\0" as *const u8 as *const ::core::ffi::c_char;
            klen = 0 as ::core::ffi::c_int;
        }
    }
    return cluster_hash_key(kptr, klen);
}
unsafe extern "C" fn fyshuffle(mut array: *mut ::core::ffi::c_int, mut len: size_t) {
    let mut temp: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = len as ::core::ffi::c_int;
    let mut r: size_t = 0;
    while n > 1 as ::core::ffi::c_int {
        let fresh8 = n;
        n = n - 1;
        r = (fresh8 as ::core::ffi::c_double
            * (rand() as ::core::ffi::c_double
                / (RAND_MAX as ::core::ffi::c_double + 1.0f64))) as ::core::ffi::c_int
            as size_t;
        temp = *array.offset(n as isize);
        *array.offset(n as isize) = *array.offset(r as isize);
        *array.offset(r as isize) = temp;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_get_slots(
    mut redis_sock: *mut RedisSock,
) -> *mut clusterReply {
    let mut r: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut type_0: REDIS_REPLY_TYPE = 0 as REDIS_REPLY_TYPE;
    let mut len: ::core::ffi::c_longlong = 0;
    if redis_sock_write(
        redis_sock,
        RESP_CLUSTER_SLOTS_CMD.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) < 0 as ::core::ffi::c_int
        || redis_read_reply_type(redis_sock, &raw mut type_0, &raw mut len)
            < 0 as ::core::ffi::c_int
    {
        return ::core::ptr::null_mut::<clusterReply>();
    }
    r = cluster_read_sock_resp(
        redis_sock,
        type_0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        len,
    );
    if php_zend_type_core::ptr_is_absent(r.is_null())
        || (*r).type_0 as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*r).elements < 1 as ::core::ffi::c_longlong
    {
        if php_zend_type_core::ptr_is_present(r.is_null()) {
            cluster_free_reply(r, 1 as ::core::ffi::c_int);
        }
        return ::core::ptr::null_mut::<clusterReply>();
    }
    return r;
}
unsafe extern "C" fn cluster_node_create(
    mut c: *const redisCluster,
    mut host: *const ::core::ffi::c_char,
    mut host_len: size_t,
    mut port: ::core::ffi::c_ushort,
    mut slot: ::core::ffi::c_ushort,
    mut slave: ::core::ffi::c_short,
) -> *mut redisClusterNode {
    let mut node: *mut redisClusterNode = (if 0 != 0 {
        if ::core::mem::size_of::<redisClusterNode>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<redisClusterNode>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<redisClusterNode>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<redisClusterNode>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<redisClusterNode>() as size_t)
    }) as *mut redisClusterNode;
    (*node).slot = slot as ::core::ffi::c_short;
    (*node).slave = slave as ::core::ffi::c_ushort;
    (*node).slaves = ::core::ptr::null_mut::<HashTable>();
    zend_llist_init(
        &raw mut (*node).slots,
        ::core::mem::size_of::<redisSlotRange>() as size_t,
        None,
        0 as ::core::ffi::c_uchar,
    );
    (*node).sock = redis_sock_create(
        REDIS_SOCK_CLUSTER,
        host,
        host_len as ::core::ffi::c_int,
        port as ::core::ffi::c_int,
        (*(*c).flags).timeout,
        (*(*c).flags).read_timeout,
        (*(*c).flags).persistent as ::core::ffi::c_int,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_long,
    );
    redis_sock_set_context((*node).sock, (*(*c).flags).context);
    redis_sock_set_auth((*node).sock, (*(*c).flags).user, (*(*c).flags).pass);
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_node_add_slave(
    mut master: *mut redisClusterNode,
    mut slave: *mut redisClusterNode,
) -> ::core::ffi::c_int {
    let mut index: zend_ulong = 0;
    if php_zend_type_core::ptr_is_absent((*master).slaves.is_null()) {
        (*master).slaves = (if 0 != 0 {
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
            (*master).slaves,
            0 as uint32_t,
            Some(ht_free_slave as unsafe extern "C" fn(*mut zval) -> ()),
            0 as ::core::ffi::c_int != 0,
        );
        index = 1 as zend_ulong;
    } else {
        index = (*(*master).slaves).nNextFreeElement as zend_ulong;
    }
    return (zend_hash_index_update_ptr(
        (*master).slaves,
        index,
        slave as *mut ::core::ffi::c_void,
    ) != NULL_2) as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_slots_outer(
    mut r: *const clusterReply,
) -> zend_bool {
    return (*r).type_0 as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
        && (*r).elements >= 3 as ::core::ffi::c_longlong
        && (**(*r).element.offset(0 as ::core::ffi::c_int as isize)).type_0
            as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int
        && (**(*r).element.offset(1 as ::core::ffi::c_int as isize)).type_0
            as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_slots_inner(
    mut r: *const clusterReply,
) -> zend_bool {
    return (*r).type_0 as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int
        && (*r).elements >= 2 as ::core::ffi::c_longlong
        && (**(*r).element.offset(0 as ::core::ffi::c_int as isize)).type_0
            as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
        && !(**(*r).element.offset(0 as ::core::ffi::c_int as isize)).str_0.is_null()
        && (**(*r).element.offset(0 as ::core::ffi::c_int as isize)).len
            > 0 as ::core::ffi::c_longlong
        && (**(*r).element.offset(1 as ::core::ffi::c_int as isize)).type_0
            as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_slot_range(
    mut low: size_t,
    mut high: size_t,
) -> ::core::ffi::c_int {
    return (low <= high && low < REDIS_CLUSTER_SLOTS as size_t
        && high < REDIS_CLUSTER_SLOTS as size_t) as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_port(mut port: size_t) -> ::core::ffi::c_int {
    return (port <= 65535 as size_t) as ::core::ffi::c_int;
}
#[inline(always)]
unsafe extern "C" fn cluster_validate_host(
    mut host: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    return (php_zend_type_core::value_is_positive(len)
        && len < ::core::mem::size_of::<[::core::ffi::c_char; 255]>() as usize
        && memchr(host as *const ::core::ffi::c_void, '\0' as i32, len).is_null())
        as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_map_slots(
    mut c: *mut redisCluster,
    mut r: *const clusterReply,
) -> ::core::ffi::c_int {
    let mut pnode: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut master: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut slave: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut range: redisSlotRange = redisSlotRange { low: 0, high: 0 };
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut klen: ::core::ffi::c_int = 0;
    let mut low: size_t = 0;
    let mut high: size_t = 0;
    let mut hlen: size_t = 0;
    let mut port: size_t = 0;
    let mut r2: *const clusterReply = ::core::ptr::null::<clusterReply>();
    let mut r3: *const clusterReply = ::core::ptr::null::<clusterReply>();
    let mut host: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut key: [::core::ffi::c_char; 1024] = [0; 1024];
    zend_hash_clean((*c).nodes);
    memset(
        &raw mut (*c).master as *mut *mut redisClusterNode as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut redisClusterNode; 16384]>() as size_t,
    );
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_longlong) < (*r).elements {
        r2 = *(*r).element.offset(i as isize);
        if !cluster_validate_slots_outer(r2)
            || !cluster_validate_slots_inner(
                *(*r2).element.offset(2 as ::core::ffi::c_int as isize),
            )
        {
            return -(1 as ::core::ffi::c_int);
        }
        r3 = *(*r2).element.offset(2 as ::core::ffi::c_int as isize);
        low = (**(*r2).element.offset(0 as ::core::ffi::c_int as isize)).integer
            as size_t;
        high = (**(*r2).element.offset(1 as ::core::ffi::c_int as isize)).integer
            as size_t;
        host = (**(*r3).element.offset(0 as ::core::ffi::c_int as isize)).str_0;
        hlen = (**(*r3).element.offset(0 as ::core::ffi::c_int as isize)).len as size_t;
        port = (**(*r3).element.offset(1 as ::core::ffi::c_int as isize)).integer
            as size_t;
        if cluster_validate_slot_range(low, high) == 0
            || cluster_validate_port(port) == 0 || cluster_validate_host(host, hlen) == 0
        {
            return -(1 as ::core::ffi::c_int);
        }
        klen = ap_php_snprintf(
            &raw mut key as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            b"%s:%zu\0" as *const u8 as *const ::core::ffi::c_char,
            host,
            port,
        );
        if klen < 0 as ::core::ffi::c_int
            || klen as usize
                >= ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize
        {
            return -(1 as ::core::ffi::c_int);
        }
        pnode = zend_hash_str_find_ptr(
            (*c).nodes,
            &raw mut key as *mut ::core::ffi::c_char,
            klen as size_t,
        ) as *mut redisClusterNode;
        if php_zend_type_core::ptr_is_absent(pnode.is_null()) {
            master = cluster_node_create(
                c,
                host,
                hlen,
                port as ::core::ffi::c_ushort,
                low as ::core::ffi::c_ushort,
                0 as ::core::ffi::c_short,
            );
            zend_hash_str_update_ptr(
                (*c).nodes,
                &raw mut key as *mut ::core::ffi::c_char,
                klen as size_t,
                master as *mut ::core::ffi::c_void,
            );
            j = 3 as ::core::ffi::c_int;
            while (j as ::core::ffi::c_longlong) < (*r2).elements {
                r3 = *(*r2).element.offset(j as isize);
                if cluster_validate_slots_inner(r3) {
                    if !(cluster_validate_port(
                        (**(*r3).element.offset(1 as ::core::ffi::c_int as isize))
                            .integer as size_t,
                    ) == 0
                        || cluster_validate_host(
                            (**(*r3).element.offset(0 as ::core::ffi::c_int as isize))
                                .str_0,
                            (**(*r3).element.offset(0 as ::core::ffi::c_int as isize))
                                .len as size_t,
                        ) == 0)
                    {
                        slave = cluster_node_create(
                            c,
                            (**(*r3).element.offset(0 as ::core::ffi::c_int as isize))
                                .str_0,
                            (**(*r3).element.offset(0 as ::core::ffi::c_int as isize))
                                .len as size_t,
                            (**(*r3).element.offset(1 as ::core::ffi::c_int as isize))
                                .integer as ::core::ffi::c_ushort,
                            low as ::core::ffi::c_ushort,
                            1 as ::core::ffi::c_short,
                        );
                        cluster_node_add_slave(master, slave);
                    }
                }
                j += 1;
            }
        } else {
            master = pnode;
        }
        j = low as ::core::ffi::c_int;
        while j as size_t <= high {
            (*c).master[j as usize] = master;
            j += 1;
        }
        range = redisSlotRange {
            low: low as ::core::ffi::c_ushort,
            high: high as ::core::ffi::c_ushort,
        };
        zend_llist_add_element(
            &raw mut (*master).slots,
            &raw mut range as *const ::core::ffi::c_void,
        );
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_free_node(mut node: *mut redisClusterNode) {
    if php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
        zend_hash_destroy((*node).slaves);
        _efree((*node).slaves as *mut ::core::ffi::c_void);
    }
    zend_llist_destroy(&raw mut (*node).slots);
    redis_free_socket((*node).sock);
    _efree(node as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cluster_get_asking_node(
    mut c: *mut redisCluster,
) -> *mut redisClusterNode {
    let mut pNode: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut key: [::core::ffi::c_char; 1024] = [0; 1024];
    let key_len: ::core::ffi::c_int = ap_php_snprintf(
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        b"%s:%u\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
        (*c).redir_port as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    pNode = zend_hash_str_find_ptr(
        (*c).nodes,
        &raw mut key as *mut ::core::ffi::c_char,
        key_len as size_t,
    ) as *mut redisClusterNode;
    if php_zend_type_core::ptr_is_present(pNode.is_null()) {
        return pNode;
    }
    pNode = cluster_node_create(
        c,
        &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
        (*c).redir_host_len as size_t,
        (*c).redir_port,
        (*c).redir_slot,
        0 as ::core::ffi::c_short,
    );
    zend_hash_str_update_ptr(
        (*c).nodes,
        &raw mut key as *mut ::core::ffi::c_char,
        key_len as size_t,
        pNode as *mut ::core::ffi::c_void,
    );
    return pNode;
}
unsafe extern "C" fn cluster_get_asking_sock(
    mut c: *mut redisCluster,
) -> *mut RedisSock {
    return (*cluster_get_asking_node(c)).sock;
}
unsafe extern "C" fn ht_free_seed(mut data: *mut zval) {
    let mut redis_sock: *mut RedisSock = (*data).value.ptr as *mut RedisSock;
    if php_zend_type_core::ptr_is_present(redis_sock.is_null()) {
        redis_free_socket(redis_sock);
    }
}
unsafe extern "C" fn ht_free_node(mut data: *mut zval) {
    let mut node: *mut redisClusterNode = (*data).value.ptr as *mut redisClusterNode;
    cluster_free_node(node);
}
unsafe extern "C" fn slot_range_list_clone(
    mut src: *mut zend_llist,
    mut count: *mut size_t,
) -> *mut redisSlotRange {
    let mut dst: *mut redisSlotRange = ::core::ptr::null_mut::<redisSlotRange>();
    let mut range: *const redisSlotRange = ::core::ptr::null::<redisSlotRange>();
    let mut i: size_t = 0 as size_t;
    *count = zend_llist_count(src);
    dst = (if 1 as ::core::ffi::c_int != 0 {
        __zend_malloc(
            (*count).wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t),
        )
    } else if 0 != 0 {
        if (*count).wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (*count)
            .wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (*count).wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t),
            )
        } else {
            _emalloc_huge(
                (*count).wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t),
            )
        }
    } else {
        _emalloc(
            (*count).wrapping_mul(::core::mem::size_of::<redisSlotRange>() as size_t),
        )
    }) as *mut redisSlotRange;
    range = zend_llist_get_first(src) as *const redisSlotRange;
    while php_zend_type_core::ptr_is_present(range.is_null()) {
        let fresh14 = i;
        i = i.wrapping_add(1);
        memcpy(
            dst.offset(fresh14 as isize) as *mut redisSlotRange
                as *mut ::core::ffi::c_void,
            range as *const ::core::ffi::c_void,
            ::core::mem::size_of::<redisSlotRange>() as size_t,
        );
        range = zend_llist_get_next(src) as *const redisSlotRange;
    }
    return dst;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_create(
    mut timeout: ::core::ffi::c_double,
    mut read_timeout: ::core::ffi::c_double,
    mut failover: ::core::ffi::c_int,
    mut persistent: ::core::ffi::c_int,
) -> *mut redisCluster {
    let mut c: *mut redisCluster = ::core::ptr::null_mut::<redisCluster>();
    c = _ecalloc(1 as size_t, ::core::mem::size_of::<redisCluster>() as size_t)
        as *mut redisCluster;
    (*c).flags = _ecalloc(1 as size_t, ::core::mem::size_of::<RedisSock>() as size_t)
        as *mut RedisSock;
    (*(*c).flags).type_0 = REDIS_SOCK_CLUSTER;
    (*(*c).flags).timeout = timeout;
    (*(*c).flags).read_timeout = read_timeout;
    (*(*c).flags).persistent = php_zend_type_core::value_is_nonzero(persistent);
    (*c).subscribed_slot = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    (*c).clusterdown = 0 as ::core::ffi::c_short;
    (*c).failover = failover as ::core::ffi::c_short;
    (*c).err = ::core::ptr::null_mut::<zend_string>();
    (*c).waitms = (1000 as ::core::ffi::c_int as ::core::ffi::c_double
        * (timeout + read_timeout)) as ::core::ffi::c_long;
    (*c).seeds = (if 0 != 0 {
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
        (*c).seeds,
        0 as uint32_t,
        Some(ht_free_seed as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    (*c).nodes = (if 0 != 0 {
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
        (*c).nodes,
        0 as uint32_t,
        Some(ht_free_node as unsafe extern "C" fn(*mut zval) -> ()),
        0 as ::core::ffi::c_int != 0,
    );
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_free(
    mut c: *mut redisCluster,
    mut free_ctx: ::core::ffi::c_int,
) {
    cluster_disconnect(c, 0 as ::core::ffi::c_int);
    if !(*(*c).flags).prefix.is_null() {
        zend_string_release((*(*c).flags).prefix as *mut zend_string);
    }
    redis_sock_free_auth((*c).flags);
    redis_sock_free_context((*c).flags);
    _efree((*c).flags as *mut ::core::ffi::c_void);
    zend_hash_destroy((*c).seeds);
    zend_hash_destroy((*c).nodes);
    _efree((*c).seeds as *mut ::core::ffi::c_void);
    _efree((*c).nodes as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        zend_string_release((*c).err as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*c).cache_key.is_null()) {
        if php_zend_type_core::value_is_nonzero((*c).redirections) {
            zend_hash_del(
                &raw mut executor_globals.persistent_list,
                (*c).cache_key as *mut zend_string,
            );
        }
        zend_string_release((*c).cache_key as *mut zend_string);
    }
    if php_zend_type_core::value_is_nonzero(free_ctx) {
        _efree(c as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_cache_create(
    mut hash: *mut zend_string,
    mut nodes: *mut HashTable,
) -> *mut redisCachedCluster {
    let mut cc: *mut redisCachedCluster = ::core::ptr::null_mut::<redisCachedCluster>();
    let mut cm: *mut redisCachedMaster = ::core::ptr::null_mut::<redisCachedMaster>();
    let mut node: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut slave: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    cc = (if 1 as ::core::ffi::c_int != 0 {
        __zend_calloc(
            1 as size_t,
            ::core::mem::size_of::<redisCachedCluster>() as size_t,
        )
    } else {
        _ecalloc(1 as size_t, ::core::mem::size_of::<redisCachedCluster>() as size_t)
    }) as *mut redisCachedCluster;
    (*cc).hash = zend_string_dup(hash as *mut zend_string, 1 as ::core::ffi::c_int != 0)
        as *mut zend_string;
    (*cc).master = (if 1 as ::core::ffi::c_int != 0 {
        __zend_calloc(
            zend_hash_num_elements(nodes) as size_t,
            ::core::mem::size_of::<redisCachedMaster>() as size_t,
        )
    } else {
        _ecalloc(
            zend_hash_num_elements(nodes) as size_t,
            ::core::mem::size_of::<redisCachedMaster>() as size_t,
        )
    }) as *mut redisCachedMaster;
    let mut __ht: *const HashTable = nodes;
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
            node = (*_z).value.ptr as *mut redisClusterNode;
            if !(php_zend_type_core::value_is_nonzero((*node).slave)) {
                cm = (*cc).master.offset((*cc).count as isize) as *mut redisCachedMaster;
                (*cm).host.addr = zend_string_dup(
                    (*(*node).sock).host as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
                (*cm).host.port = (*(*node).sock).port as ::core::ffi::c_ushort;
                (*cm).slot = slot_range_list_clone(
                    &raw mut (*node).slots,
                    &raw mut (*cm).slots,
                );
                if php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
                    (*cm).slave = (if 1 as ::core::ffi::c_int != 0 {
                        __zend_calloc(
                            zend_hash_num_elements((*node).slaves) as size_t,
                            ::core::mem::size_of::<redisCachedHost>() as size_t,
                        )
                    } else {
                        _ecalloc(
                            zend_hash_num_elements((*node).slaves) as size_t,
                            ::core::mem::size_of::<redisCachedHost>() as size_t,
                        )
                    }) as *mut redisCachedHost;
                    let mut __ht_0: *const HashTable = (*node).slaves;
                    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
                    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count_0) {
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            slave = (*_z_0).value.ptr as *const redisClusterNode;
                            let ref mut fresh13 = (*(*cm)
                                .slave
                                .offset((*cm).slaves as isize))
                                .addr;
                            *fresh13 = zend_string_dup(
                                (*(*slave).sock).host as *mut zend_string,
                                1 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                            (*(*cm).slave.offset((*cm).slaves as isize)).port = (*(*slave)
                                .sock)
                                .port as ::core::ffi::c_ushort;
                            (*cm).slaves = (*cm).slaves.wrapping_add(1);
                        }
                        _z_0 = (_z_0 as *mut ::core::ffi::c_char)
                            .offset(_size_0 as isize) as *mut zval;
                        _count_0 = _count_0.wrapping_sub(1);
                    }
                }
                (*cc).count = (*cc).count.wrapping_add(1);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return cc;
}
unsafe extern "C" fn cluster_free_cached_master(mut cm: *mut redisCachedMaster) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*cm).slaves {
        zend_string_release((*(*cm).slave.offset(i as isize)).addr as *mut zend_string);
        i = i.wrapping_add(1);
    }
    zend_string_release((*cm).host.addr as *mut zend_string);
    if 1 as ::core::ffi::c_int != 0 {
        free((*cm).slave as *mut ::core::ffi::c_void);
    } else {
        _efree((*cm).slave as *mut ::core::ffi::c_void);
    };
    if 1 as ::core::ffi::c_int != 0 {
        free((*cm).slot as *mut ::core::ffi::c_void);
    } else {
        _efree((*cm).slot as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn cached_master_clone(
    mut c: *const redisCluster,
    mut cm: *const redisCachedMaster,
) -> *mut redisClusterNode {
    let mut node: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut i: size_t = 0;
    node = cluster_node_create(
        c,
        &raw mut (*(*cm).host.addr).val as *mut ::core::ffi::c_char,
        (*(*cm).host.addr).len,
        (*cm).host.port,
        (*(*cm).slot.offset(0 as ::core::ffi::c_int as isize)).low,
        0 as ::core::ffi::c_short,
    );
    i = 0 as size_t;
    while i < (*cm).slots {
        zend_llist_add_element(
            &raw mut (*node).slots,
            (*cm).slot.offset(i as isize) as *mut redisSlotRange
                as *const ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_cache_free(mut rcc: *mut redisCachedCluster) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*rcc).count {
        cluster_free_cached_master(
            (*rcc).master.offset(i as isize) as *mut redisCachedMaster,
        );
        i = i.wrapping_add(1);
    }
    zend_string_release((*rcc).hash as *mut zend_string);
    if 1 as ::core::ffi::c_int != 0 {
        free((*rcc).master as *mut ::core::ffi::c_void);
    } else {
        _efree((*rcc).master as *mut ::core::ffi::c_void);
    };
    if 1 as ::core::ffi::c_int != 0 {
        free(rcc as *mut ::core::ffi::c_void);
    } else {
        _efree(rcc as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_init_cache(
    mut c: *mut redisCluster,
    mut cc: *const redisCachedCluster,
) {
    let mut sock: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    let mut mnode: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut slave: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut cm: *const redisCachedMaster = ::core::ptr::null::<redisCachedMaster>();
    let mut key: [::core::ffi::c_char; 64] = [0; 64];
    let mut keylen: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut s: size_t = 0;
    let mut map: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    map = (if 0 != 0 {
        if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul((*cc).count as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cc).count),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*cc).count),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul((*cc).count),
        )
    }) as *mut ::core::ffi::c_int;
    i = 0 as size_t;
    while i < (*cc).count {
        *map.offset(i as isize) = i as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    fyshuffle(map, (*cc).count);
    (*c).cache_key = zend_string_copy((*cc).hash as *mut zend_string)
        as *mut zend_string;
    i = 0 as size_t;
    while i < (*cc).count {
        cm = (*cc).master.offset(*map.offset(i as isize) as isize)
            as *mut redisCachedMaster;
        keylen = ap_php_snprintf(
            &raw mut key as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t,
            b"%s:%u\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*cm).host.addr).val as *mut ::core::ffi::c_char,
            (*cm).host.port as ::core::ffi::c_int,
        ) as size_t;
        sock = redis_sock_create(
            REDIS_SOCK_CLUSTER,
            &raw mut (*(*cm).host.addr).val as *mut ::core::ffi::c_char,
            (*(*cm).host.addr).len as ::core::ffi::c_int,
            (*cm).host.port as ::core::ffi::c_int,
            (*(*c).flags).timeout,
            (*(*c).flags).read_timeout,
            (*(*c).flags).persistent as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_long,
        );
        redis_sock_set_context(sock, (*(*c).flags).context);
        zend_hash_str_update_ptr(
            (*c).seeds,
            &raw mut key as *mut ::core::ffi::c_char,
            keylen,
            sock as *mut ::core::ffi::c_void,
        );
        mnode = cached_master_clone(c, cm);
        zend_hash_str_update_ptr(
            (*c).nodes,
            &raw mut key as *mut ::core::ffi::c_char,
            keylen,
            mnode as *mut ::core::ffi::c_void,
        );
        s = 0 as size_t;
        while s < (*cm).slaves {
            let mut host: *const zend_string = (*(*cm).slave.offset(s as isize)).addr;
            slave = cluster_node_create(
                c,
                &raw const (*host).val as *const ::core::ffi::c_char,
                (*host).len,
                (*(*cm).slave.offset(s as isize)).port,
                0 as ::core::ffi::c_ushort,
                1 as ::core::ffi::c_short,
            );
            cluster_node_add_slave(mnode, slave);
            s = s.wrapping_add(1);
        }
        j = 0 as size_t;
        while j < (*cm).slots {
            s = (*(*cm).slot.offset(j as isize)).low as size_t;
            while s <= (*(*cm).slot.offset(j as isize)).high as size_t {
                (*c).master[s as usize] = mnode;
                s = s.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    _efree(map as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_init_seeds(
    mut c: *mut redisCluster,
    mut seeds: *const *mut zend_string,
    mut nseeds: uint32_t,
) {
    let mut sock: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    let mut seed: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut sep: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut key: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut key_len: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut map: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    map = _ecalloc(
        nseeds as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < nseeds {
        *map.offset(i as isize) = i;
        i += 1;
    }
    fyshuffle(map, nseeds as size_t);
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < nseeds {
        seed = &raw mut (**seeds.offset(*map.offset(i as isize) as isize)).val
            as *mut ::core::ffi::c_char;
        sep = strrchr(seed, ':' as i32);
        sock = redis_sock_create(
            REDIS_SOCK_CLUSTER,
            seed,
            sep.offset_from(seed) as ::core::ffi::c_long as ::core::ffi::c_int,
            atoi(sep.offset(1 as ::core::ffi::c_int as isize)),
            (*(*c).flags).timeout,
            (*(*c).flags).read_timeout,
            (*(*c).flags).persistent as ::core::ffi::c_int,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_long,
        );
        redis_sock_set_auth(sock, (*(*c).flags).user, (*(*c).flags).pass);
        redis_sock_set_context(sock, (*(*c).flags).context);
        key_len = ap_php_snprintf(
            &raw mut key as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
            b"%s:%u\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*sock).host).val as *mut ::core::ffi::c_char,
            (*sock).port,
        );
        zend_hash_str_update_ptr(
            (*c).seeds,
            &raw mut key as *mut ::core::ffi::c_char,
            key_len as size_t,
            sock as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    _efree(map as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_map_keyspace(
    mut c: *mut redisCluster,
) -> ::core::ffi::c_int {
    let mut seed: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    let mut slots: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut mapped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut __ht: *const HashTable = (*c).seeds;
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
            seed = (*_z).value.ptr as *mut RedisSock;
            if !(php_zend_type_core::ptr_is_absent(seed.is_null())
                || redis_sock_server_open(seed) != SUCCESS as ::core::ffi::c_int)
            {
                slots = cluster_get_slots(seed);
                if php_zend_type_core::ptr_is_present(slots.is_null()) {
                    mapped = (cluster_map_slots(c, slots) == 0) as ::core::ffi::c_int;
                    if php_zend_type_core::value_is_zero(mapped) {
                        memset(
                            &raw mut (*c).master as *mut *mut redisClusterNode
                                as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            ::core::mem::size_of::<[*mut redisClusterNode; 16384]>()
                                as size_t,
                        );
                    }
                    cluster_free_reply(slots, 1 as ::core::ffi::c_int);
                }
                redis_sock_disconnect(
                    seed,
                    0 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                if php_zend_type_core::value_is_nonzero(mapped) {
                    break;
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_zero(mapped) {
        zend_throw_exception(
            redis_cluster_exception_ce,
            b"Couldn't map cluster keyspace using any provided seed\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_set_redirection(
    mut c: *mut redisCluster,
    mut msg: *mut ::core::ffi::c_char,
    mut moved: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut host: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut port: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::value_is_nonzero(moved) {
        (*c).redirections = (*c).redirections.wrapping_add(1);
    }
    msg = msg.offset((if php_zend_type_core::value_is_nonzero(moved) { MOVED_LEN } else { ASK_LEN }) as isize);
    host = strchr(msg, ' ' as i32);
    if php_zend_type_core::ptr_is_absent(host.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    let fresh6 = host;
    host = host.offset(1);
    *fresh6 = '\0' as i32 as ::core::ffi::c_char;
    port = strrchr(host, ':' as i32);
    if php_zend_type_core::ptr_is_absent(port.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    let fresh7 = port;
    port = port.offset(1);
    *fresh7 = '\0' as i32 as ::core::ffi::c_char;
    if (port.offset_from(host) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
        as usize >= ::core::mem::size_of::<[::core::ffi::c_char; 255]>() as usize
    {
        return -(1 as ::core::ffi::c_int);
    }
    let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    *__errno_location() = 0 as ::core::ffi::c_int;
    let slot_val: ::core::ffi::c_long = strtol(
        msg,
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_long;
    if endptr == msg || *__errno_location() == ERANGE
        || slot_val < 0 as ::core::ffi::c_long
        || slot_val >= REDIS_CLUSTER_SLOTS as ::core::ffi::c_long
    {
        return -(1 as ::core::ffi::c_int);
    }
    *__errno_location() = 0 as ::core::ffi::c_int;
    let port_val: ::core::ffi::c_long = strtol(
        port,
        &raw mut endptr,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_long;
    if endptr == port || *__errno_location() == ERANGE
        || port_val <= 0 as ::core::ffi::c_long
        || port_val > 65535 as ::core::ffi::c_long
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*c).redir_type = (if php_zend_type_core::value_is_nonzero(moved) {
        REDIR_MOVED as ::core::ffi::c_int
    } else {
        REDIR_ASK as ::core::ffi::c_int
    }) as CLUSTER_REDIR_TYPE;
    (*c).redir_host_len = (port.offset_from(host) as ::core::ffi::c_long
        - 1 as ::core::ffi::c_long) as ::core::ffi::c_int;
    memcpy(
        &raw mut (*c).redir_host as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        host as *const ::core::ffi::c_void,
        (*c).redir_host_len as size_t,
    );
    (*c).redir_host[(*c).redir_host_len as usize] = '\0' as i32 as ::core::ffi::c_char;
    (*c).redir_slot = slot_val as ::core::ffi::c_ushort;
    (*c).redir_port = port_val as ::core::ffi::c_ushort;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_is_reply_type(
    mut type_0: REDIS_REPLY_TYPE,
) -> ::core::ffi::c_int {
    return (type_0 as ::core::ffi::c_int == TYPE_LINE as ::core::ffi::c_int
        || type_0 as ::core::ffi::c_int == TYPE_INT as ::core::ffi::c_int
        || type_0 as ::core::ffi::c_int == TYPE_ERR as ::core::ffi::c_int
        || type_0 as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
        || type_0 as ::core::ffi::c_int == TYPE_MULTIBULK as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
unsafe extern "C" fn cluster_check_response(
    mut c: *mut redisCluster,
    mut reply_type: *mut REDIS_REPLY_TYPE,
) -> ::core::ffi::c_int {
    let mut sz: size_t = 0;
    cluster_clear_error(c);
    cluster_clear_reply(c);
    if !(-(1 as ::core::ffi::c_int)
        == redis_check_eof(
            (*c).cmd_sock,
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        )
        || {
            *reply_type = redis_sock_getc((*c).cmd_sock) as REDIS_REPLY_TYPE;
            EOF == *reply_type as ::core::ffi::c_int
        } || cluster_is_reply_type(*reply_type) == 0)
    {
        if *reply_type as ::core::ffi::c_int == TYPE_ERR as ::core::ffi::c_int {
            let mut inbuf: [::core::ffi::c_char; 4096] = [0; 4096];
            let mut nbytes: size_t = 0;
            let mut moved: ::core::ffi::c_int = 0;
            if !(redis_sock_gets(
                (*c).cmd_sock,
                &raw mut inbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>()
                    as ::core::ffi::c_int,
                &raw mut nbytes,
            ) < 0 as ::core::ffi::c_int)
            {
                moved = cluster_is_moved(
                    &raw mut inbuf as *mut ::core::ffi::c_char,
                    nbytes,
                ) as ::core::ffi::c_int;
                if php_zend_type_core::value_is_nonzero(moved)
                    || cluster_is_ask(&raw mut inbuf as *mut ::core::ffi::c_char, nbytes)
                        as ::core::ffi::c_int != 0
                {
                    return if cluster_set_redirection(
                        c,
                        &raw mut inbuf as *mut ::core::ffi::c_char,
                        moved,
                    ) == 0
                    {
                        1 as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                }
                cluster_set_err(
                    c,
                    &raw mut inbuf as *mut ::core::ffi::c_char,
                    nbytes as ::core::ffi::c_int,
                );
                return 0 as ::core::ffi::c_int;
            }
        } else if !(redis_sock_gets(
            (*c).cmd_sock,
            &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
            &raw mut sz,
        ) < 0 as ::core::ffi::c_int)
        {
            if !(cluster_parse_reply_len(c, *reply_type, sz)
                == FAILURE as ::core::ffi::c_int)
            {
                cluster_clear_error(c);
                return 0 as ::core::ffi::c_int;
            }
        }
    }
    redis_sock_disconnect(
        (*c).cmd_sock,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_disconnect(
    mut c: *mut redisCluster,
    mut force: ::core::ffi::c_int,
) {
    let mut node: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut slave: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut __ht: *const HashTable = (*c).nodes;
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
            node = (*_z).value.ptr as *const redisClusterNode;
            if php_zend_type_core::ptr_is_present(node.is_null()) {
                redis_sock_disconnect((*node).sock, force, 1 as ::core::ffi::c_int);
                if php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
                    let mut __ht_0: *const HashTable = (*node).slaves;
                    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
                    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count_0) {
                        if !((zval_get_type(_z_0) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            slave = (*_z_0).value.ptr as *const redisClusterNode;
                            redis_sock_disconnect(
                                (*slave).sock,
                                force,
                                1 as ::core::ffi::c_int,
                            );
                        }
                        _z_0 = (_z_0 as *mut ::core::ffi::c_char)
                            .offset(_size_0 as isize) as *mut zval;
                        _count_0 = _count_0.wrapping_sub(1);
                    }
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_set_read_timeout(mut c: *mut redisCluster) {
    let mut node: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut slave: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut seed: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    let mut __ht: *const HashTable = (*c).seeds;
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
            seed = (*_z).value.ptr as *mut RedisSock;
            redis_sock_set_read_timeout(seed, (*(*c).flags).read_timeout);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    let mut __ht_0: *const HashTable = (*c).nodes;
    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count_0) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            node = (*_z_0).value.ptr as *const redisClusterNode;
            if php_zend_type_core::ptr_is_present(node.is_null()) {
                redis_sock_set_read_timeout((*node).sock, (*(*c).flags).read_timeout);
                if php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
                    let mut __ht_1: *const HashTable = (*node).slaves;
                    let mut _count_1: uint32_t = (*__ht_1).nNumUsed;
                    let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_1: *mut zval = (*__ht_1).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count_1) {
                        if !((zval_get_type(_z_1) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            slave = (*_z_1).value.ptr as *const redisClusterNode;
                            redis_sock_set_read_timeout(
                                (*slave).sock,
                                (*(*c).flags).read_timeout,
                            );
                        }
                        _z_1 = (_z_1 as *mut ::core::ffi::c_char)
                            .offset(_size_1 as isize) as *mut zval;
                        _count_1 = _count_1.wrapping_sub(1);
                    }
                }
            }
        }
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
        _count_0 = _count_0.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_reconnect(
    mut c: *mut redisCluster,
) -> ::core::ffi::c_int {
    let mut node: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut slave: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let mut socks: *mut *mut RedisSock = ::core::ptr::null_mut::<*mut RedisSock>();
    let mut count: size_t = 0 as size_t;
    let mut capacity: size_t = zend_hash_num_elements((*c).nodes) as size_t;
    let mut ret: ::core::ffi::c_int = SUCCESS as ::core::ffi::c_int;
    let mut __ht: *const HashTable = (*c).nodes;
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
            node = (*_z).value.ptr as *const redisClusterNode;
            if php_zend_type_core::ptr_is_present(node.is_null()) && php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
                capacity = capacity
                    .wrapping_add(zend_hash_num_elements((*node).slaves) as size_t);
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    socks = _safe_emalloc(
        capacity,
        ::core::mem::size_of::<*mut RedisSock>() as size_t,
        0 as size_t,
    ) as *mut *mut RedisSock;
    let mut __ht_0: *const HashTable = (*c).nodes;
    let mut _count_0: uint32_t = (*__ht_0).nNumUsed;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
        .wrapping_add(
            ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                .wrapping_mul(
                    (::core::mem::size_of::<Bucket>() as size_t)
                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                ),
        );
    let mut _z_0: *mut zval = (*__ht_0).c2rust_unnamed.arPacked as *mut zval;
    while php_zend_type_core::value_is_positive(_count_0) {
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long != 0)
        {
            node = (*_z_0).value.ptr as *const redisClusterNode;
            if !(php_zend_type_core::ptr_is_absent(node.is_null()) || !cluster_node_is_master(c, node)) {
                let fresh9 = count;
                count = count.wrapping_add(1);
                let ref mut fresh10 = *socks.offset(fresh9 as isize);
                *fresh10 = (*node).sock;
                if php_zend_type_core::ptr_is_present((*node).slaves.is_null()) {
                    let mut __ht_1: *const HashTable = (*node).slaves;
                    let mut _count_1: uint32_t = (*__ht_1).nNumUsed;
                    let mut _size_1: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht_1).u.flags & HASH_FLAG_PACKED as uint32_t)
                                as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z_1: *mut zval = (*__ht_1).c2rust_unnamed.arPacked
                        as *mut zval;
                    while php_zend_type_core::value_is_positive(_count_1) {
                        if !((zval_get_type(_z_1) as ::core::ffi::c_int
                            == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0)
                        {
                            slave = (*_z_1).value.ptr as *const redisClusterNode;
                            if !(*(*slave).sock).stream.is_null() {
                                let fresh11 = count;
                                count = count.wrapping_add(1);
                                let ref mut fresh12 = *socks.offset(fresh11 as isize);
                                *fresh12 = (*slave).sock;
                            }
                        }
                        _z_1 = (_z_1 as *mut ::core::ffi::c_char)
                            .offset(_size_1 as isize) as *mut zval;
                        _count_1 = _count_1.wrapping_sub(1);
                    }
                }
            }
        }
        _z_0 = (_z_0 as *mut ::core::ffi::c_char).offset(_size_0 as isize) as *mut zval;
        _count_0 = _count_0.wrapping_sub(1);
    }
    cluster_disconnect(c, 1 as ::core::ffi::c_int);
    cluster_clear_error(c);
    let mut i: size_t = 0 as size_t;
    while i < count {
        if redis_sock_reconnect(*socks.offset(i as isize))
            != SUCCESS as ::core::ffi::c_int
        {
            if php_zend_type_core::ptr_is_absent(executor_globals.exception.is_null())
                || !instanceof_function(
                    (*executor_globals.exception).ce,
                    redis_cluster_exception_ce,
                )
            {
                zend_throw_exception(
                    redis_cluster_exception_ce,
                    if !(**socks.offset(i as isize)).err.is_null() {
                        &raw mut (*(**socks.offset(i as isize)).err).val
                            as *mut ::core::ffi::c_char as *const ::core::ffi::c_char
                    } else {
                        b"Failed to reconnect\0" as *const u8
                            as *const ::core::ffi::c_char
                    },
                    0 as zend_long,
                );
            }
            cluster_disconnect(c, 1 as ::core::ffi::c_int);
            ret = FAILURE as ::core::ffi::c_int;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    _efree(socks as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn cluster_dist_write(
    mut c: *mut redisCluster,
    mut cmd: *const ::core::ffi::c_char,
    mut sz: size_t,
    mut nomaster: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut stack_nodes: [::core::ffi::c_int; 16] = [0; 16];
    let mut nodes: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut redis_sock: *mut RedisSock = ::core::ptr::null_mut::<RedisSock>();
    if !(*(*c).master[(*c).cmd_slot as usize]).slaves.is_null() {
        count = (count as uint32_t)
            .wrapping_add(
                zend_hash_num_elements((*(*c).master[(*c).cmd_slot as usize]).slaves),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
    }
    nodes = (if count
        <= (::core::mem::size_of::<[::core::ffi::c_int; 16]>() as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_int
    {
        &raw mut stack_nodes as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void
    } else if 0 != 0 {
        if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 8 as usize
        {
            _emalloc_8()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 16 as usize
        {
            _emalloc_16()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 24 as usize
        {
            _emalloc_24()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 32 as usize
        {
            _emalloc_32()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 40 as usize
        {
            _emalloc_40()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 48 as usize
        {
            _emalloc_48()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 56 as usize
        {
            _emalloc_56()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 64 as usize
        {
            _emalloc_64()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 80 as usize
        {
            _emalloc_80()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 96 as usize
        {
            _emalloc_96()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 112 as usize
        {
            _emalloc_112()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 128 as usize
        {
            _emalloc_128()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 160 as usize
        {
            _emalloc_160()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 192 as usize
        {
            _emalloc_192()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 224 as usize
        {
            _emalloc_224()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 256 as usize
        {
            _emalloc_256()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 320 as usize
        {
            _emalloc_320()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 384 as usize
        {
            _emalloc_384()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 448 as usize
        {
            _emalloc_448()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 512 as usize
        {
            _emalloc_512()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 640 as usize
        {
            _emalloc_640()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 768 as usize
        {
            _emalloc_768()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 896 as usize
        {
            _emalloc_896()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 1024 as usize
        {
            _emalloc_1024()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 1280 as usize
        {
            _emalloc_1280()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 1536 as usize
        {
            _emalloc_1536()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 1792 as usize
        {
            _emalloc_1792()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 2048 as usize
        {
            _emalloc_2048()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 2560 as usize
        {
            _emalloc_2560()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= 3072 as usize
        {
            _emalloc_3072()
        } else if (::core::mem::size_of::<::core::ffi::c_int>() as usize)
            .wrapping_mul(count as usize) <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(count as size_t),
            )
        } else {
            _emalloc_huge(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(count as size_t),
            )
        }
    } else {
        _emalloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(count as size_t),
        )
    }) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *nodes.offset(i as isize) = i;
        i += 1;
    }
    fyshuffle(nodes, count as size_t);
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if !(php_zend_type_core::value_is_nonzero(nomaster) && *nodes.offset(i as isize) == 0 as ::core::ffi::c_int) {
            redis_sock = cluster_slot_sock(
                c,
                (*c).cmd_slot,
                *nodes.offset(i as isize) as zend_ulong,
            );
            if php_zend_type_core::ptr_is_present(redis_sock.is_null()) {
                if if *nodes.offset(i as isize) == 0 as ::core::ffi::c_int {
                    cluster_send_payload(redis_sock, cmd, sz) as ::core::ffi::c_int
                } else {
                    cluster_send_replica_payload(redis_sock, cmd, sz)
                        as ::core::ffi::c_int
                } != 0
                {
                    (*c).cmd_sock = redis_sock;
                    if nodes != &raw mut stack_nodes as *mut ::core::ffi::c_int {
                        _efree(nodes as *mut ::core::ffi::c_void);
                    }
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        i += 1;
    }
    if nodes != &raw mut stack_nodes as *mut ::core::ffi::c_int {
        _efree(nodes as *mut ::core::ffi::c_void);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn cluster_sock_write(
    mut c: *mut redisCluster,
    mut cmd: *const ::core::ffi::c_char,
    mut sz: size_t,
    mut direct: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut seed_node: *const redisClusterNode = ::core::ptr::null::<redisClusterNode>();
    let redis_sock: *mut RedisSock = (*c).cmd_sock;
    let failover: ::core::ffi::c_int = if php_zend_type_core::value_is_nonzero((*c).readonly as ::core::ffi::c_int)
        && (*c).failover as ::core::ffi::c_int != REDIS_FAILOVER_NONE
    {
        (*c).failover as ::core::ffi::c_int
    } else {
        REDIS_FAILOVER_NONE
    };
    if (*c).redir_type as ::core::ffi::c_uint
        == REDIR_ASK as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if cluster_send_asking((*c).cmd_sock) < 0 as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if failover == REDIS_FAILOVER_NONE {
        if cluster_send_payload(redis_sock, cmd, sz) {
            return 0 as ::core::ffi::c_int;
        }
    } else if failover == REDIS_FAILOVER_ERROR {
        if php_zend_type_core::value_is_nonzero(cluster_send_payload(redis_sock, cmd, sz) as ::core::ffi::c_int)
            || cluster_dist_write(c, cmd, sz, 1 as ::core::ffi::c_int) == 0
        {
            return 0 as ::core::ffi::c_int;
        }
    } else {
        let nomaster: ::core::ffi::c_int = (failover == REDIS_FAILOVER_DISTRIBUTE_SLAVES)
            as ::core::ffi::c_int;
        if cluster_dist_write(c, cmd, sz, nomaster) == 0 {
            return 0 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonzero(direct) {
        return -(1 as ::core::ffi::c_int);
    }
    let mut __ht: *const HashTable = (*c).nodes;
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
            seed_node = (*_z).value.ptr as *const redisClusterNode;
            if !(php_zend_type_core::ptr_is_absent(seed_node.is_null()) || (*seed_node).sock == redis_sock
                || php_zend_type_core::value_is_nonzero((*seed_node).slave as ::core::ffi::c_int))
            {
                if cluster_send_payload((*seed_node).sock, cmd, sz) {
                    (*c).cmd_slot = (*seed_node).slot as ::core::ffi::c_ushort;
                    (*c).cmd_sock = (*seed_node).sock;
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn cluster_find_node(
    mut c: *const redisCluster,
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_ushort,
) -> *mut redisClusterNode {
    let mut key: [::core::ffi::c_char; 1024] = [0; 1024];
    let key_len: ::core::ffi::c_int = ap_php_snprintf(
        &raw mut key as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
        b"%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
        host,
        port as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    return zend_hash_str_find_ptr(
        (*c).nodes,
        &raw mut key as *mut ::core::ffi::c_char,
        key_len as size_t,
    ) as *mut redisClusterNode;
}
unsafe extern "C" fn cluster_update_slot(
    mut c: *mut redisCluster,
) -> ::core::ffi::c_int {
    let mut node: *mut redisClusterNode = ::core::ptr::null_mut::<redisClusterNode>();
    let mut key: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut klen: size_t = 0;
    if !(*c).master[(*c).redir_slot as usize].is_null() {
        if cluster_redir_matches(c, cluster_slot_master_sock(c, (*c).redir_slot)) {
            return SUCCESS as ::core::ffi::c_int;
        }
        node = cluster_find_node(
            c,
            &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
            (*c).redir_port,
        );
        if php_zend_type_core::ptr_is_present(node.is_null()) {
            (*c).master[(*c).redir_slot as usize] = node;
        } else {
            let mut prev_master: *const redisClusterNode = cluster_slot(
                c,
                (*c).redir_slot,
            );
            if php_zend_type_core::ptr_is_absent((*prev_master).slaves.is_null()) {
                zend_throw_exception(
                    redis_cluster_exception_ce,
                    b"Redis Cluster's master data is incomplete.  Cluster is in invalid state.\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            let mut slave: *const redisClusterNode = ::core::ptr::null::<
                redisClusterNode,
            >();
            let mut __ht: *const HashTable = (*prev_master).slaves;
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
                    slave = (*_z).value.ptr as *const redisClusterNode;
                    if php_zend_type_core::ptr_is_present(slave.is_null()) {
                        if cluster_redir_matches(c, (*slave).sock) {
                            if cluster_map_keyspace(c) == FAILURE as ::core::ffi::c_int {
                                zend_throw_exception(
                                    redis_cluster_exception_ce,
                                    b"Failed to remap cluster keyspace after failover\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    0 as zend_long,
                                );
                                return FAILURE as ::core::ffi::c_int;
                            }
                            return SUCCESS as ::core::ffi::c_int;
                        }
                    }
                }
                _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize)
                    as *mut zval;
                _count = _count.wrapping_sub(1);
            }
            node = cluster_node_create(
                c,
                &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
                (*c).redir_host_len as size_t,
                (*c).redir_port,
                (*c).redir_slot,
                0 as ::core::ffi::c_short,
            );
            klen = ap_php_snprintf(
                &raw mut key as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                b"%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
                (*c).redir_port as ::core::ffi::c_int,
            ) as size_t;
            zend_hash_str_update_ptr(
                (*c).nodes,
                &raw mut key as *mut ::core::ffi::c_char,
                klen,
                node as *mut ::core::ffi::c_void,
            );
            (*c).master[(*c).redir_slot as usize] = node;
        }
    } else {
        node = cluster_find_node(
            c,
            &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
            (*c).redir_port,
        );
        if php_zend_type_core::ptr_is_absent(node.is_null()) {
            node = cluster_node_create(
                c,
                &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
                (*c).redir_host_len as size_t,
                (*c).redir_port,
                (*c).redir_slot,
                0 as ::core::ffi::c_short,
            );
            klen = ap_php_snprintf(
                &raw mut key as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as size_t,
                b"%s:%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*c).redir_host as *mut ::core::ffi::c_char,
                (*c).redir_port as ::core::ffi::c_int,
            ) as size_t;
            zend_hash_str_update_ptr(
                (*c).nodes,
                &raw mut key as *mut ::core::ffi::c_char,
                klen,
                node as *mut ::core::ffi::c_void,
            );
        }
        (*c).master[(*c).redir_slot as usize] = node;
    }
    (*node).slot = (*c).redir_slot as ::core::ffi::c_short;
    (*node).slave = 0 as ::core::ffi::c_ushort;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_abort_exec(
    mut c: *mut redisCluster,
) -> ::core::ffi::c_int {
    let mut fi: *const clusterFoldItem = (*c).multi_head;
    while php_zend_type_core::ptr_is_present(fi.is_null()) {
        if (*cluster_slot_master_sock(c, (*fi).slot)).mode as ::core::ffi::c_int == MULTI
        {
            if cluster_send_discard(c, (*fi).slot as ::core::ffi::c_short)
                < 0 as ::core::ffi::c_int
            {
                cluster_disconnect(c, 0 as ::core::ffi::c_int);
                return -(1 as ::core::ffi::c_int);
            }
            (*cluster_slot_master_sock(c, (*fi).slot)).mode = ATOMIC
                as ::core::ffi::c_short;
            (*cluster_slot_master_sock(c, (*fi).slot)).watching = 0 as ::core::ffi::c_int
                != 0;
        }
        fi = (*fi).next;
    }
    (*(*c).flags).mode = ATOMIC as ::core::ffi::c_short;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_find_slot(
    mut c: *const redisCluster,
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_ushort,
) -> ::core::ffi::c_short {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < REDIS_CLUSTER_SLOTS {
        if !(*c).master[i as usize].is_null()
            && !(*(*c).master[i as usize]).sock.is_null()
            && (*(*(*c).master[i as usize]).sock).port == port as ::core::ffi::c_int
            && strcasecmp(
                &raw mut (*(*(**(&raw const (*c).master as *const *mut redisClusterNode)
                    .offset(i as isize))
                    .sock)
                    .host)
                    .val as *mut ::core::ffi::c_char,
                host,
            ) == 0
        {
            return i as ::core::ffi::c_short;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_send_slot(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: ::core::ffi::c_int,
    mut rtype: REDIS_REPLY_TYPE,
) -> ::core::ffi::c_int {
    if (slot as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
        || slot as ::core::ffi::c_int >= REDIS_CLUSTER_SLOTS
        || cluster_slot(c, slot as ::core::ffi::c_ushort).is_null()
    {
        zend_throw_exception_ex(
            redis_cluster_exception_ce,
            0 as zend_long,
            b"The slot %d is not covered by any node in this cluster\0" as *const u8
                as *const ::core::ffi::c_char,
            slot as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int);
    }
    (*c).cmd_slot = slot as ::core::ffi::c_ushort;
    (*c).cmd_sock = cluster_slot_master_sock(c, slot as ::core::ffi::c_ushort);
    if (*(*c).flags).mode as ::core::ffi::c_int == MULTI
        && (*(*c).cmd_sock).mode as ::core::ffi::c_int != MULTI
    {
        if cluster_send_multi(c, slot) == -(1 as ::core::ffi::c_int) {
            zend_throw_exception(
                redis_cluster_exception_ce,
                b"Unable to enter MULTI mode on requested slot\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return -(1 as ::core::ffi::c_int);
        }
    }
    if cluster_sock_write(c, cmd, cmd_len as size_t, 1 as ::core::ffi::c_int)
        == -(1 as ::core::ffi::c_int)
    {
        return -(1 as ::core::ffi::c_int);
    }
    (*(*c).flags).txBytes = (*(*c).flags).txBytes.wrapping_add(cmd_len as size_t);
    if cluster_check_response(c, &raw mut (*c).reply_type) != 0 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int);
    }
    if rtype as ::core::ffi::c_int != TYPE_EOF as ::core::ffi::c_int
        && rtype as ::core::ffi::c_int != (*c).reply_type as ::core::ffi::c_int
    {
        if (*c).reply_type as ::core::ffi::c_int == TYPE_BULK as ::core::ffi::c_int
            && (*c).reply_len >= 0 as ::core::ffi::c_longlong
            || (*c).reply_type as ::core::ffi::c_int
                == TYPE_MULTIBULK as ::core::ffi::c_int
                && (*c).reply_len > 0 as ::core::ffi::c_longlong
        {
            redis_sock_disconnect(
                (*c).cmd_sock,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
        }
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_send_command(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: ::core::ffi::c_int,
) -> ::core::ffi::c_short {
    let mut resp: ::core::ffi::c_int = 0;
    let mut timedout: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (slot as ::core::ffi::c_int) < 0 as ::core::ffi::c_int
        || slot as ::core::ffi::c_int >= REDIS_CLUSTER_SLOTS
        || cluster_slot(c, slot as ::core::ffi::c_ushort).is_null()
    {
        zend_throw_exception_ex(
            redis_cluster_exception_ce,
            0 as zend_long,
            b"The slot %d is not covered by any node in this cluster\0" as *const u8
                as *const ::core::ffi::c_char,
            slot as ::core::ffi::c_int,
        );
        return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    }
    (*c).cmd_slot = slot as ::core::ffi::c_ushort;
    (*c).cmd_sock = cluster_slot_master_sock(c, slot as ::core::ffi::c_ushort);
    let msstart: ::core::ffi::c_longlong = if php_zend_type_core::value_is_nonzero((*c).waitms) {
        mstime() as ::core::ffi::c_longlong
    } else {
        0 as ::core::ffi::c_longlong
    };
    loop {
        if (*(*c).flags).mode as ::core::ffi::c_int == MULTI
            && (*(*c).cmd_sock).mode as ::core::ffi::c_int != MULTI
        {
            if cluster_send_multi(c, slot) == -(1 as ::core::ffi::c_int) {
                zend_throw_exception(
                    redis_cluster_exception_ce,
                    b"Unable to enter MULTI mode on requested slot\0" as *const u8
                        as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
        }
        if cluster_sock_write(c, cmd, cmd_len as size_t, 0 as ::core::ffi::c_int)
            == -(1 as ::core::ffi::c_int)
        {
            cluster_cache_clear(c);
            zend_throw_exception(
                redis_cluster_exception_ce,
                b"Can't communicate with any node in the cluster\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        }
        resp = cluster_check_response(c, &raw mut (*c).reply_type);
        if resp <= 0 as ::core::ffi::c_int {
            break;
        }
        if resp == 1 as ::core::ffi::c_int {
            if (*(*c).flags).mode as ::core::ffi::c_int == MULTI {
                zend_throw_exception(
                    redis_cluster_exception_ce,
                    b"Can't process MULTI sequence when cluster is resharding\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if (*c).redir_type as ::core::ffi::c_uint
                == REDIR_MOVED as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if FAILURE as ::core::ffi::c_int == cluster_update_slot(c) {
                    return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
                (*c).cmd_sock = if !cluster_slot(c, slot as ::core::ffi::c_ushort)
                    .is_null()
                {
                    cluster_slot_master_sock(c, slot as ::core::ffi::c_ushort)
                } else {
                    ::core::ptr::null_mut::<RedisSock>()
                };
                if php_zend_type_core::ptr_is_absent((*c).cmd_sock.is_null()) {
                    zend_throw_exception(
                        redis_cluster_exception_ce,
                        b"Socket for slot is NULL after MOVED redirection\0" as *const u8
                            as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                    return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if (*c).redir_type as ::core::ffi::c_uint
                == REDIR_ASK as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*c).cmd_sock = cluster_get_asking_sock(c);
                if php_zend_type_core::ptr_is_absent((*c).cmd_sock.is_null()) {
                    zend_throw_exception(
                        redis_cluster_exception_ce,
                        b"Socket is NULL after ASK redirection\0" as *const u8
                            as *const ::core::ffi::c_char,
                        0 as zend_long,
                    );
                    return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            }
        }
        timedout = if php_zend_type_core::value_is_nonzero((*c).waitms) {
            (mstime() - msstart >= (*c).waitms as ::core::ffi::c_longlong)
                as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        if !(php_zend_type_core::value_is_zero((*c).clusterdown) && php_zend_type_core::value_is_zero(timedout)) {
            break;
        }
    }
    if php_zend_type_core::value_is_nonzero((*c).clusterdown) {
        cluster_cache_clear(c);
        zend_throw_exception(
            redis_cluster_exception_ce,
            b"The Redis Cluster is down (CLUSTERDOWN)\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    } else if php_zend_type_core::value_is_nonzero(timedout) || resp == -(1 as ::core::ffi::c_int) {
        redis_sock_disconnect(
            (*c).cmd_sock,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        cluster_cache_clear(c);
        if php_zend_type_core::value_is_nonzero(timedout) {
            zend_throw_exception(
                redis_cluster_exception_ce,
                b"Timed out attempting to find data in the correct node!\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
        } else {
            zend_throw_exception(
                redis_cluster_exception_ce,
                b"Error processing response from Redis node!\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
        }
        return -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    }
    (*c).redir_type = REDIR_NONE;
    return 0 as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_bulk_raw_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        || {
            resp = redis_sock_read_bulk_reply(
                (*c).cmd_sock,
                (*c).reply_len as ::core::ffi::c_int,
            );
            php_zend_type_core::ptr_is_absent(resp.is_null())
        }
    {
        if (*(*c).flags).mode as ::core::ffi::c_int != MULTI {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __s: *mut zend_string = zend_string_init(
            resp,
            (*c).reply_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        add_next_index_stringl(&raw mut (*c).multi_resp, resp, (*c).reply_len as size_t);
    }
    _efree(resp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn cluster_bulk_resp_to_zval(
    mut c: *mut redisCluster,
    mut zdst: *mut zval,
) -> ::core::ffi::c_int {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        || {
            resp = redis_sock_read_bulk_reply(
                (*c).cmd_sock,
                (*c).reply_len as ::core::ffi::c_int,
            );
            php_zend_type_core::ptr_is_absent(resp.is_null())
        }
    {
        if (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int {
            (*c).reply_len = 0 as ::core::ffi::c_longlong;
        }
        (*zdst).u1.type_info = IS_FALSE as uint32_t;
        return FAILURE as ::core::ffi::c_int;
    }
    redis_unpack((*c).flags, resp, (*c).reply_len as ::core::ffi::c_int, zdst);
    _efree(resp as *mut ::core::ffi::c_void);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_bulk_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    cluster_bulk_resp_to_zval(c, &raw mut zret);
    if cluster_is_atomic(c) {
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut zret);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_bulk_withmeta_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut zbulk: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zmeta: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    cluster_bulk_resp_to_zval(c, &raw mut zbulk);
    redis_with_metadata(&raw mut zmeta, &raw mut zbulk, (*c).reply_len as zend_long);
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut zmeta;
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut zmeta);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_dbl_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        || {
            resp = redis_sock_read_bulk_reply(
                (*c).cmd_sock,
                (*c).reply_len as ::core::ffi::c_int,
            );
            php_zend_type_core::ptr_is_absent(resp.is_null())
        }
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    let dbl: ::core::ffi::c_double = atof(resp) as ::core::ffi::c_double;
    _efree(resp as *mut ::core::ffi::c_void);
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        (*__z).value.dval = dbl;
        (*__z).u1.type_info = IS_DOUBLE as uint32_t;
        return;
    } else {
        add_next_index_double(&raw mut (*c).multi_resp, dbl);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_bool_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if (*c).reply_type as ::core::ffi::c_int != TYPE_LINE as ::core::ffi::c_int
        || (*c).reply_len != 2 as ::core::ffi::c_longlong
        || (*c).line_reply[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != 'O' as i32
        || (*c).line_reply[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            != 'K' as i32
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        (*return_value).u1.type_info = (if 1 as ::core::ffi::c_int != 0 {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    } else {
        add_next_index_bool(&raw mut (*c).multi_resp, 1 as ::core::ffi::c_int != 0);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_hrandfield_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        2 => {
            cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        16 => {
            cluster_mbulk_raw_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        18 => {
            cluster_mbulk_zipdbl_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_pop_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_COUNT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_mbulk_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_lpos_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    (*(*c).cmd_sock).null_mbulk_as_null = (*(*c).flags).null_mbulk_as_null;
    if redis_read_lpos_response(
        &raw mut zret,
        (*c).cmd_sock,
        (*c).reply_type as ::core::ffi::c_char,
        (*c).reply_len,
        ctx,
    ) < 0 as ::core::ffi::c_int
    {
        zret.u1.type_info = IS_FALSE as uint32_t;
    }
    if cluster_is_atomic(c) {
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut zret);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_geosearch_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut zret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    (*(*c).cmd_sock).null_mbulk_as_null = (*(*c).flags).null_mbulk_as_null;
    if (*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || redis_read_geosearch_response(
            &raw mut zret,
            (*c).cmd_sock,
            (*c).reply_len,
            ctx.c2rust_unnamed.ptr as uintptr_t,
        ) < 0 as ::core::ffi::c_int
    {
        zret.u1.type_info = IS_FALSE as uint32_t;
    }
    if cluster_is_atomic(c) {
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut zret);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_zdiff_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_mbulk_raw_resp(execute_data, return_value, c, redis_empty_ctx);
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_mbulk_zipdbl_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_zadd_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_long_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        cluster_dbl_resp(execute_data, return_value, c, redis_empty_ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_increx_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_variant_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        cluster_mbulk_dbl_resp(execute_data, return_value, c, redis_empty_ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_zrandmember_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    match ctx.c2rust_unnamed.mode as ::core::ffi::c_uint {
        2 => {
            cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        16 => {
            cluster_mbulk_raw_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        17 => {
            cluster_mbulk_zipdbl_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        _ => {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_randmember_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
    } else if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_COUNT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_mbulk_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        unreachable!();
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_object_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_LONG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_long_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_himport_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_LONG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_long_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        cluster_bool_resp(execute_data, return_value, c, redis_empty_ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_set_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_DEFAULT as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_bool_resp(execute_data, return_value, c, redis_empty_ctx);
    } else {
        cluster_bulk_resp(execute_data, return_value, c, redis_empty_ctx);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_1_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if (*c).reply_type as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int
        || (*c).reply_len == 0 as ::core::ffi::c_longlong
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        (*return_value).u1.type_info = (if 1 as ::core::ffi::c_int != 0 {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
        return;
    } else {
        add_next_index_bool(&raw mut (*c).multi_resp, 1 as ::core::ffi::c_int != 0);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_long_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if (*c).reply_type as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        (*__z).value.lval = (*c).reply_len as zend_long;
        (*__z).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        add_next_index_long(&raw mut (*c).multi_resp, (*c).reply_len as zend_long);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_type_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    if (*c).reply_type as ::core::ffi::c_int != TYPE_LINE as ::core::ffi::c_int {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"string\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z: *mut zval = return_value;
            (*__z).value.lval = 1 as zend_long;
            (*__z).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 1 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"set\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = 2 as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 2 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"list\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_1: *mut zval = return_value;
            (*__z_1).value.lval = 3 as zend_long;
            (*__z_1).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 3 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"hash\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.lval = 5 as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 5 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"zset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_3: *mut zval = return_value;
            (*__z_3).value.lval = 4 as zend_long;
            (*__z_3).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 4 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_4: *mut zval = return_value;
            (*__z_4).value.lval = 6 as zend_long;
            (*__z_4).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 6 as zend_long);
        }
    } else if redis_strncmp(
        &raw mut (*c).line_reply as *mut ::core::ffi::c_char,
        b"vectorset\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            let mut __z_5: *mut zval = return_value;
            (*__z_5).value.lval = 7 as zend_long;
            (*__z_5).u1.type_info = IS_LONG as uint32_t;
            return;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, 7 as zend_long);
        }
    } else if cluster_is_atomic(c) {
        let mut __z_6: *mut zval = return_value;
        (*__z_6).value.lval = 0 as zend_long;
        (*__z_6).u1.type_info = IS_LONG as uint32_t;
        return;
    } else {
        add_next_index_long(&raw mut (*c).multi_resp, 0 as zend_long);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_sub_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut sctx: *mut subscribeContext = ctx.c2rust_unnamed.ptr
        as *mut subscribeContext;
    let mut z_tab: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_tmp: *const zval = ::core::ptr::null::<zval>();
    let mut object: *const zval = if zval_get_type(&raw mut (*execute_data).This)
        as ::core::ffi::c_int == IS_OBJECT
    {
        &raw mut (*execute_data).This
    } else {
        ::core::ptr::null_mut::<zval>()
    };
    let mut pull: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        let fresh20 = (*sctx).argc;
        (*sctx).argc = (*sctx).argc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh20)) {
            break;
        }
        if cluster_zval_mbulk_resp(
                execute_data,
                return_value,
                c,
                pull,
                Some(
                    mbulk_resp_loop_raw
                        as unsafe extern "C" fn(
                            *mut RedisSock,
                            *mut zval,
                            ::core::ffi::c_longlong,
                            RedisCmdCtx,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut z_tab,
            )
            .is_null()
        {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        z_tmp = zend_hash_index_find(z_tab.value.arr, 0 as zend_ulong);
        if php_zend_type_core::ptr_is_absent(z_tmp.is_null()) || zval_get_type(z_tmp) as ::core::ffi::c_int != IS_STRING
            || strcasecmp(
                &raw mut (*(*z_tmp).value.str_0).val as *mut ::core::ffi::c_char,
                (*sctx).kw,
            ) != 0 as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut z_tab);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        zval_ptr_dtor_nogc(&raw mut z_tab);
        pull = 1 as ::core::ffi::c_int;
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
    (*sctx).cb.fci.retval = &raw mut z_ret;
    (*sctx).cb.fci.params = &raw mut z_args as *mut zval;
    (*c).subscribed_slot = (*c).cmd_slot as ::core::ffi::c_short;
    loop {
        let mut z_type: *const zval = ::core::ptr::null::<zval>();
        let mut z_chan: *const zval = ::core::ptr::null::<zval>();
        let mut z_pat: *const zval = ::core::ptr::null::<zval>();
        let mut z_data: *const zval = ::core::ptr::null::<zval>();
        let mut tab_idx: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut is_pmsg: ::core::ffi::c_int = 0;
        if cluster_zval_mbulk_resp(
                execute_data,
                return_value,
                c,
                1 as ::core::ffi::c_int,
                Some(
                    mbulk_resp_loop
                        as unsafe extern "C" fn(
                            *mut RedisSock,
                            *mut zval,
                            ::core::ffi::c_longlong,
                            RedisCmdCtx,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut z_tab,
            )
            .is_null()
            || {
                z_type = zend_hash_index_find(z_tab.value.arr, 0 as zend_ulong);
                php_zend_type_core::ptr_is_absent(z_type.is_null())
            } || zval_get_type(z_type) as ::core::ffi::c_int != IS_STRING
        {
            break;
        }
        if zend_string_equals_cstr(
            (*z_type).value.str_0,
            b"message\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
            || zend_string_equals_cstr(
                (*z_type).value.str_0,
                b"pmessage\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as ::core::ffi::c_int != 0
        {
            is_pmsg = (*(&raw mut (*(*z_type).value.str_0).val
                as *mut ::core::ffi::c_char) as ::core::ffi::c_int == 'p' as i32)
                as ::core::ffi::c_int;
            if php_zend_type_core::value_is_nonzero(is_pmsg)
                && {
                    let fresh21 = tab_idx;
                    tab_idx = tab_idx + 1;
                    z_pat = zend_hash_index_find(z_tab.value.arr, fresh21 as zend_ulong);
                    php_zend_type_core::ptr_is_absent(z_pat.is_null())
                }
            {
                break;
            }
            let fresh22 = tab_idx;
            tab_idx = tab_idx + 1;
            z_chan = zend_hash_index_find(z_tab.value.arr, fresh22 as zend_ulong);
            if php_zend_type_core::ptr_is_absent(z_chan.is_null())
                || {
                    let fresh23 = tab_idx;
                    tab_idx = tab_idx + 1;
                    z_data = zend_hash_index_find(
                        z_tab.value.arr,
                        fresh23 as zend_ulong,
                    );
                    php_zend_type_core::ptr_is_absent(z_data.is_null())
                }
            {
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
            (*sctx).cb.fci.param_count = tab_idx as uint32_t;
            if zend_call_function(&raw mut (*sctx).cb.fci, &raw mut (*sctx).cb.fci_cache)
                as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int
            {
                break;
            }
            zval_ptr_dtor(&raw mut z_ret);
            zval_ptr_dtor_nogc(&raw mut z_tab);
        } else {
            zval_ptr_dtor_nogc(&raw mut z_tab);
        }
    }
    (*c).subscribed_slot = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    zval_ptr_dtor_nogc(&raw mut z_tab);
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_unsub_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut sctx: *const subscribeContext = ctx.c2rust_unnamed.ptr
        as *const subscribeContext;
    let mut z_tab: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_chan: *const zval = ::core::ptr::null::<zval>();
    let mut z_flag: *const zval = ::core::ptr::null::<zval>();
    let mut pull: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut argc: ::core::ffi::c_int = (*sctx).argc;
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
    loop {
        let fresh24 = argc;
        argc = argc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh24)) {
            break;
        }
        if cluster_zval_mbulk_resp(
                execute_data,
                return_value,
                c,
                pull,
                Some(
                    mbulk_resp_loop_raw
                        as unsafe extern "C" fn(
                            *mut RedisSock,
                            *mut zval,
                            ::core::ffi::c_longlong,
                            RedisCmdCtx,
                        ) -> ::core::ffi::c_int,
                ),
                &raw mut z_tab,
            )
            .is_null()
            || {
                z_chan = zend_hash_index_find(z_tab.value.arr, 1 as zend_ulong);
                php_zend_type_core::ptr_is_absent(z_chan.is_null())
            } || zval_get_type(z_chan) as ::core::ffi::c_int != IS_STRING
        {
            zval_ptr_dtor_nogc(&raw mut z_tab);
            zval_ptr_dtor_nogc(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        z_flag = zend_hash_index_find(z_tab.value.arr, 2 as zend_ulong);
        if php_zend_type_core::ptr_is_absent(z_flag.is_null()) || zval_get_type(z_flag) as ::core::ffi::c_int != IS_STRING
            || (*(*z_flag).value.str_0).len != 2 as size_t
        {
            zval_ptr_dtor_nogc(&raw mut z_tab);
            zval_ptr_dtor_nogc(return_value as *mut zval);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
        let mut flag: *const ::core::ffi::c_char = &raw mut (*(*z_flag).value.str_0).val
            as *mut ::core::ffi::c_char;
        add_assoc_bool(
            return_value,
            &raw mut (*(*z_chan).value.str_0).val as *mut ::core::ffi::c_char,
            *flag.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '1' as i32,
        );
        zval_ptr_dtor_nogc(&raw mut z_tab);
        pull = 1 as ::core::ffi::c_int;
    };
}
unsafe extern "C" fn cluster_mbulk_variant_resp(
    mut r: *const clusterReply,
    mut null_mbulk_as_null: ::core::ffi::c_int,
    mut z_ret: *mut zval,
) {
    let mut z_sub_ele: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut i: ::core::ffi::c_longlong = 0;
    match (*r).type_0 as ::core::ffi::c_int {
        58 => {
            redis_zval_long_long(&raw mut z_sub_ele, (*r).integer);
            add_next_index_zval(z_ret, &raw mut z_sub_ele);
        }
        43 => {
            if php_zend_type_core::ptr_is_present((*r).str_0.is_null()) {
                add_next_index_stringl(z_ret, (*r).str_0, (*r).len as size_t);
            } else {
                add_next_index_bool(z_ret, 1 as ::core::ffi::c_int != 0);
            }
        }
        36 => {
            if (*r).len > -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong {
                add_next_index_stringl(z_ret, (*r).str_0, (*r).len as size_t);
            } else {
                add_next_index_null(z_ret);
            }
        }
        42 => {
            if (*r).elements < 0 as ::core::ffi::c_longlong && php_zend_type_core::value_is_nonzero(null_mbulk_as_null) {
                add_next_index_null(z_ret);
            } else {
                let mut __arr: *mut zend_array = if 0 != 0 {
                    if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                        _zend_new_array_0() as *mut zend_array
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    }
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                };
                let mut __z: *mut zval = &raw mut z_sub_ele;
                (*__z).value.arr = __arr as *mut zend_array;
                (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                i = 0 as ::core::ffi::c_longlong;
                while i < (*r).elements {
                    cluster_mbulk_variant_resp(
                        *(*r).element.offset(i as isize),
                        null_mbulk_as_null,
                        &raw mut z_sub_ele,
                    );
                    i += 1;
                }
                add_next_index_zval(z_ret, &raw mut z_sub_ele);
            }
        }
        _ => {
            add_next_index_bool(z_ret, 0 as ::core::ffi::c_int != 0);
        }
    };
}
unsafe extern "C" fn cluster_variant_resp_generic(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut status_strings: ::core::ffi::c_int,
    mut ctx: RedisCmdCtx,
) {
    let mut r: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut zv: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut z_arr: *mut zval = &raw mut zv;
    let mut i: ::core::ffi::c_longlong = 0;
    r = cluster_read_resp(c, status_strings);
    if php_zend_type_core::ptr_is_absent(r.is_null()) {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        match (*r).type_0 as ::core::ffi::c_int {
            58 => {
                redis_zval_long_long(return_value, (*r).integer);
            }
            45 => {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            }
            43 => {
                if php_zend_type_core::value_is_nonzero(status_strings) {
                    let mut __z: *mut zval = return_value;
                    let mut __s: *mut zend_string = zend_string_init(
                        (*r).str_0,
                        (*r).len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z).value.str_0 = __s as *mut zend_string;
                    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
                } else {
                    (*return_value).u1.type_info = IS_TRUE as uint32_t;
                }
            }
            36 => {
                if (*r).len < 0 as ::core::ffi::c_longlong {
                    (*return_value).u1.type_info = IS_NULL as uint32_t;
                } else {
                    let mut __z_0: *mut zval = return_value;
                    let mut __s_0: *mut zend_string = zend_string_init(
                        (*r).str_0,
                        (*r).len as size_t,
                        0 as ::core::ffi::c_int != 0,
                    ) as *mut zend_string;
                    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
                }
            }
            42 => {
                if (*r).elements < 0 as ::core::ffi::c_longlong
                    && php_zend_type_core::value_is_nonzero((*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int)
                {
                    (*return_value).u1.type_info = IS_NULL as uint32_t;
                } else {
                    let mut __arr: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z_1: *mut zval = z_arr;
                    (*__z_1).value.arr = __arr as *mut zend_array;
                    (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
                    i = 0 as ::core::ffi::c_longlong;
                    while i < (*r).elements {
                        cluster_mbulk_variant_resp(
                            *(*r).element.offset(i as isize),
                            (*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int,
                            z_arr,
                        );
                        i += 1;
                    }
                    let mut __z_2: *mut zval = return_value;
                    let mut __zv: *mut zval = z_arr;
                    if !(zval_get_type(__zv) as ::core::ffi::c_int
                        == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        if 0 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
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
                            let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                            let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                            (*_z1_0).value.counted = _gc_0;
                            (*_z1_0).u1.type_info = _t_0;
                        }
                    } else {
                        let mut _z1_1: *mut zval = __z_2;
                        let mut _z2_1: *const zval = &raw mut (*(*__zv).value.ref_0).val;
                        let mut _gc_1: *mut zend_refcounted = (*_z2_1).value.counted;
                        let mut _t_1: uint32_t = (*_z2_1).u1.type_info;
                        (*_z1_1).value.counted = _gc_1;
                        (*_z1_1).u1.type_info = _t_1;
                        if php_zend_type_core::flags_any_set(_t_1, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc_1).gc);
                        }
                        if 0 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
                            zval_ptr_dtor(__zv as *mut zval);
                        }
                    }
                }
            }
            _ => {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
            }
        }
    } else {
        match (*r).type_0 as ::core::ffi::c_int {
            58 => {
                redis_zval_long_long(&raw mut zv, (*r).integer);
                add_next_index_zval(&raw mut (*c).multi_resp, &raw mut zv);
            }
            45 => {
                add_next_index_bool(
                    &raw mut (*c).multi_resp,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            43 => {
                if php_zend_type_core::value_is_nonzero(status_strings) {
                    add_next_index_stringl(
                        &raw mut (*c).multi_resp,
                        (*r).str_0,
                        (*r).len as size_t,
                    );
                } else {
                    add_next_index_bool(
                        &raw mut (*c).multi_resp,
                        1 as ::core::ffi::c_int != 0,
                    );
                }
            }
            36 => {
                if (*r).len < 0 as ::core::ffi::c_longlong {
                    add_next_index_null(&raw mut (*c).multi_resp);
                } else {
                    add_next_index_stringl(
                        &raw mut (*c).multi_resp,
                        (*r).str_0,
                        (*r).len as size_t,
                    );
                }
            }
            42 => {
                if (*r).elements < 0 as ::core::ffi::c_longlong
                    && php_zend_type_core::value_is_nonzero((*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int)
                {
                    add_next_index_null(&raw mut (*c).multi_resp);
                } else {
                    cluster_mbulk_variant_resp(
                        r,
                        (*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int,
                        &raw mut (*c).multi_resp,
                    );
                }
            }
            _ => {
                add_next_index_bool(
                    &raw mut (*c).multi_resp,
                    0 as ::core::ffi::c_int != 0,
                );
            }
        }
    }
    cluster_free_reply(r, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_zrange_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let cb: cluster_cb = if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_WITHSCORES as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        Some(
            cluster_mbulk_zipdbl_resp
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut redisCluster,
                    RedisCmdCtx,
                ) -> (),
        )
    } else {
        Some(
            cluster_mbulk_resp
                as unsafe extern "C" fn(
                    *mut zend_execute_data,
                    *mut zval,
                    *mut redisCluster,
                    RedisCmdCtx,
                ) -> (),
        )
    };
    cb.expect("non-null function pointer")(execute_data, return_value, c, ctx);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_variant_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_variant_resp_generic(
        execute_data,
        return_value,
        c,
        (ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
            == REDIS_CTX_VARIANT_STRINGS as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_variant_raw_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_variant_resp_generic(
        execute_data,
        return_value,
        c,
        (*(*c).flags).reply_literal as ::core::ffi::c_int,
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_variant_resp_strings(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_variant_resp_generic(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int,
        ctx,
    );
}
unsafe extern "C" fn cluster_gen_mbulk_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut init_array: zend_bool,
    mut cb: mbulk_cb,
    mut ctx: RedisCmdCtx,
) {
    let mut z_result: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*c).reply_len < -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if (*c).reply_len == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        && php_zend_type_core::value_is_nonzero((*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int)
    {
        z_result.u1.type_info = IS_NULL as uint32_t;
    } else if (*c).reply_len <= 0 as ::core::ffi::c_longlong {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut z_result;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    } else {
        if init_array {
            let mut __arr_0: *mut zend_array = if 0 != 0 {
                if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                    _zend_new_array_0() as *mut zend_array
                } else {
                    _zend_new_array(0 as uint32_t) as *mut zend_array
                }
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            };
            let mut __z_0: *mut zval = &raw mut z_result;
            (*__z_0).value.arr = __arr_0 as *mut zend_array;
            (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
        }
        (*(*c).cmd_sock).serializer = (*(*c).flags).serializer;
        (*(*c).cmd_sock).compression = (*(*c).flags).compression;
        if cb
            .expect(
                "non-null function pointer",
            )((*c).cmd_sock, &raw mut z_result, (*c).reply_len, ctx)
            == FAILURE as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut z_result);
            if cluster_is_atomic(c) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                add_next_index_bool(
                    &raw mut (*c).multi_resp,
                    0 as ::core::ffi::c_int != 0,
                );
                return;
            }
        }
    }
    if cluster_is_atomic(c) {
        let mut __z_1: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_result;
        if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_result);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_scan_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut type_0: REDIS_SCAN_TYPE,
    mut cursor: *mut uint64_t,
) -> ::core::ffi::c_int {
    let mut pit: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*c).reply_len != 2 as ::core::ffi::c_longlong
    {
        return FAILURE as ::core::ffi::c_int;
    }
    if cluster_check_response(c, &raw mut (*c).reply_type) != 0
        || (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
    {
        return FAILURE as ::core::ffi::c_int;
    }
    pit = redis_sock_read_bulk_reply(
        (*c).cmd_sock,
        (*c).reply_len as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(pit.is_null()) {
        return FAILURE as ::core::ffi::c_int;
    }
    *cursor = strtoull(
        pit,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
        10 as ::core::ffi::c_int,
    ) as uint64_t;
    _efree(pit as *mut ::core::ffi::c_void);
    if cluster_check_response(c, &raw mut (*c).reply_type) < 0 as ::core::ffi::c_int {
        return FAILURE as ::core::ffi::c_int;
    }
    match type_0 as ::core::ffi::c_uint {
        0 => {
            cluster_mbulk_raw_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        1 => {
            cluster_mbulk_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        2 => {
            cluster_mbulk_zipstr_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        3 => {
            cluster_mbulk_zipdbl_resp(execute_data, return_value, c, redis_empty_ctx);
        }
        _ => return FAILURE as ::core::ffi::c_int,
    }
    return if zval_get_type(return_value) as ::core::ffi::c_int == IS_ARRAY {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_info_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    info = redis_sock_read_bulk_reply(
        (*c).cmd_sock,
        (*c).reply_len as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    redis_parse_info_response(info, &raw mut z_result);
    _efree(info as *mut ::core::ffi::c_void);
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_result;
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_result);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_client_list_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut info: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut z_result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    info = redis_sock_read_bulk_reply(
        (*c).cmd_sock,
        (*c).reply_len as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(info.is_null()) {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    redis_parse_client_list_response(info, &raw mut z_result);
    _efree(info as *mut ::core::ffi::c_void);
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_result;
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
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_result);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_xrange_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_messages: zval = _zval_struct {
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
    let mut __z: *mut zval = &raw mut z_messages;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    (*(*c).cmd_sock).serializer = (*(*c).flags).serializer;
    (*(*c).cmd_sock).compression = (*(*c).flags).compression;
    if redis_read_stream_messages(
        (*c).cmd_sock,
        (*c).reply_len as ::core::ffi::c_int,
        &raw mut z_messages,
    ) < 0 as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_messages);
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z_0: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_messages;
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
    } else {
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_messages);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_xread_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_streams: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    (*(*c).cmd_sock).serializer = (*(*c).flags).serializer;
    (*(*c).cmd_sock).compression = (*(*c).flags).compression;
    if (*c).reply_len == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        && php_zend_type_core::value_is_nonzero((*(*c).flags).null_mbulk_as_null as ::core::ffi::c_int)
    {
        z_streams.u1.type_info = IS_NULL as uint32_t;
    } else {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut z_streams;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        if redis_read_stream_messages_multi(
            (*c).cmd_sock,
            (*c).reply_len as ::core::ffi::c_int,
            &raw mut z_streams,
        ) < 0 as ::core::ffi::c_int
        {
            zval_ptr_dtor_nogc(&raw mut z_streams);
            if cluster_is_atomic(c) {
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            } else {
                add_next_index_bool(
                    &raw mut (*c).multi_resp,
                    0 as ::core::ffi::c_int != 0,
                );
                return;
            }
        }
    }
    if cluster_is_atomic(c) {
        let mut __z_0: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_streams;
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
    } else {
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_streams);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_xclaim_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_msg: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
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
    let mut __z: *mut zval = &raw mut z_msg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if redis_read_xclaim_reply(
        (*c).cmd_sock,
        (*c).reply_len as ::core::ffi::c_int,
        (ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
            == REDIS_CTX_XAUTOCLAIM as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int,
        &raw mut z_msg,
    ) < 0 as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_msg);
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z_0: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_msg;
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
    } else {
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_msg);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_vemb_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    z_ret.u1.type_info = IS_FALSE as uint32_t;
    if !((*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*c).reply_len < 0 as ::core::ffi::c_longlong)
    {
        let mut __arr: *mut zend_array = if 0 != 0 {
            if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                _zend_new_array_0() as *mut zend_array
            } else {
                _zend_new_array(0 as uint32_t) as *mut zend_array
            }
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        };
        let mut __z: *mut zval = &raw mut z_ret;
        (*__z).value.arr = __arr as *mut zend_array;
        (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
        if !(redis_read_vemb_response((*c).cmd_sock, &raw mut z_ret, (*c).reply_len)
            != SUCCESS as ::core::ffi::c_int)
        {
            if cluster_is_atomic(c) {
                let mut __z_0: *mut zval = return_value;
                let mut __zv: *mut zval = &raw mut z_ret;
                if !(zval_get_type(__zv) as ::core::ffi::c_int
                    == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long != 0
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
                return;
            } else {
                add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
            }
            return;
        }
    }
    zval_ptr_dtor_nogc(&raw mut z_ret);
    if cluster_is_atomic(c) {
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    } else {
        add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
        return;
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_vinfo_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*c).reply_len < 2 as ::core::ffi::c_longlong
        || (*c).reply_len % 2 as ::core::ffi::c_longlong != 0 as ::core::ffi::c_longlong
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    redis_array_init_reply(
        &raw mut z_ret,
        (*c).reply_len / 2 as ::core::ffi::c_longlong,
    );
    if redis_read_vinfo_response((*c).cmd_sock, &raw mut z_ret, (*c).reply_len)
        != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_ret;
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
        return;
    }
    add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_vgetattr_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*c).reply_type as ::core::ffi::c_int != TYPE_BULK as ::core::ffi::c_int
        || (*c).reply_len <= 0 as ::core::ffi::c_longlong
        || {
            str = redis_sock_read_bulk_reply(
                (*c).cmd_sock,
                (*c).reply_len as ::core::ffi::c_int,
            );
            php_zend_type_core::ptr_is_absent(str.is_null())
        }
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        != REDIS_CTX_DECODE_JSON as ::core::ffi::c_int as ::core::ffi::c_uint
        || redis_deserialize_vgetattr_reply(
            &raw mut z_ret,
            str,
            (*c).reply_len as size_t,
        ) != SUCCESS as ::core::ffi::c_int
    {
        let mut __z: *mut zval = &raw mut z_ret;
        let mut __s: *mut zend_string = zend_string_init(
            str,
            (*c).reply_len as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    _efree(str as *mut ::core::ffi::c_void);
    if cluster_is_atomic(c) {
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
        return;
    } else {
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_vlinks_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if (*c).reply_len < 0 as ::core::ffi::c_longlong {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if redis_read_vlinks_response((*c).cmd_sock, &raw mut z_ret, (*c).reply_len, ctx)
        != SUCCESS as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_ret;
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
        return;
    } else {
        add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_xinfo_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    if ctx.c2rust_unnamed.mode as ::core::ffi::c_uint
        == REDIS_CTX_VARIANT_STRINGS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        cluster_variant_resp_strings(execute_data, return_value, c, ctx);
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
    let mut __z: *mut zval = &raw mut z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if redis_read_xinfo_response(
        (*c).cmd_sock,
        &raw mut z_ret,
        (*c).reply_len as ::core::ffi::c_int,
    ) != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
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
        return;
    }
    add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mpop_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut z_ret: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    (*(*c).cmd_sock).null_mbulk_as_null = (*(*c).flags).null_mbulk_as_null;
    if redis_read_mpop_response(
        (*c).cmd_sock,
        &raw mut z_ret,
        (*c).reply_len as ::core::ffi::c_int,
        ctx,
    ) == FAILURE as ::core::ffi::c_int
    {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
        let mut __z: *mut zval = return_value;
        let mut __zv: *mut zval = &raw mut z_ret;
        if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            if 0 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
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
            if 0 as ::core::ffi::c_int != 0 || 0 as ::core::ffi::c_int == 0 {
                zval_ptr_dtor(__zv as *mut zval);
            }
        }
        return;
    }
    add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
}
unsafe extern "C" fn cluster_acl_custom_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
    mut cb: Option<
        unsafe extern "C" fn(
            *mut RedisSock,
            *mut zval,
            ::core::ffi::c_long,
        ) -> ::core::ffi::c_int,
    >,
) {
    let mut z_ret: zval = _zval_struct {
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
    let mut __z: *mut zval = &raw mut z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if cb
        .expect(
            "non-null function pointer",
        )((*c).cmd_sock, &raw mut z_ret, (*c).reply_len as ::core::ffi::c_long)
        != SUCCESS as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(&raw mut z_ret);
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, 0 as ::core::ffi::c_int != 0);
            return;
        }
    }
    if cluster_is_atomic(c) {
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
        return;
    }
    add_next_index_zval(&raw mut (*c).multi_resp, &raw mut z_ret);
}
#[no_mangle]
pub unsafe extern "C" fn cluster_acl_getuser_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_acl_custom_resp(
        execute_data,
        return_value,
        c,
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
pub unsafe extern "C" fn cluster_acl_log_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_acl_custom_resp(
        execute_data,
        return_value,
        c,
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
pub unsafe extern "C" fn cluster_zval_mbulk_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut pull: ::core::ffi::c_int,
    mut cb: mbulk_cb,
    mut z_ret: *mut zval,
) -> *mut zval {
    (*z_ret).u1.type_info = IS_NULL as uint32_t;
    if php_zend_type_core::value_is_nonzero(pull) {
        if cluster_check_response(c, &raw mut (*c).reply_type) < 0 as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<zval>();
        }
    }
    if (*c).reply_type as ::core::ffi::c_int != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*c).reply_len == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
    {
        return ::core::ptr::null_mut::<zval>();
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
    let mut __z: *mut zval = z_ret;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    if cb
        .expect(
            "non-null function pointer",
        )((*c).cmd_sock, z_ret, (*c).reply_len, redis_empty_ctx)
        == FAILURE as ::core::ffi::c_int
    {
        zval_ptr_dtor_nogc(z_ret as *mut zval);
        (*z_ret).u1.type_info = IS_NULL as uint32_t;
        return ::core::ptr::null_mut::<zval>();
    }
    return z_ret;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_multi_mbulk_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut multi_resp: *mut zval = &raw mut (*c).multi_resp;
    let flags: uint8_t = (*(*c).flags).flags;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = multi_resp;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    let mut fi: *const clusterFoldItem = (*c).multi_head;
    while php_zend_type_core::ptr_is_present(fi.is_null()) {
        if (*c).multi_len[(*(*c).master[(*fi).slot as usize]).slot as usize]
            as ::core::ffi::c_int > -(1 as ::core::ffi::c_int)
        {
            (*c).cmd_slot = (*fi).slot;
            (*c).cmd_sock = cluster_slot_master_sock(c, (*fi).slot);
            if cluster_check_response(c, &raw mut (*c).reply_type)
                < 0 as ::core::ffi::c_int
            {
                zval_ptr_dtor_nogc(multi_resp as *mut zval);
                (*return_value).u1.type_info = IS_FALSE as uint32_t;
                return;
            }
            (*(*c).flags).flags = (*fi).flags;
            (*fi)
                .callback
                .expect(
                    "non-null function pointer",
                )(execute_data, return_value, c, (*fi).ctx);
            (*(*c).flags).flags = flags;
        } else {
            add_next_index_bool(multi_resp, 0 as ::core::ffi::c_int != 0);
        }
        fi = (*fi).next;
    }
    zval_ptr_dtor_nogc(return_value as *mut zval);
    let mut __z_0: *mut zval = return_value;
    let mut __zv: *mut zval = multi_resp;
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
    };
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_mget_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut mctx: *mut clusterMultiCtx = ctx.c2rust_unnamed.ptr as *mut clusterMultiCtx;
    let mut z_multi: *mut zval = &raw mut (*(*mctx).z_multi.value.ref_0).val;
    (*(*c).cmd_sock).serializer = (*(*c).flags).serializer;
    (*(*c).cmd_sock).compression = (*(*c).flags).compression;
    let fail: ::core::ffi::c_short = ((*c).reply_type as ::core::ffi::c_int
        != TYPE_MULTIBULK as ::core::ffi::c_int
        || (*c).reply_len == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        || mbulk_resp_loop((*c).cmd_sock, z_multi, (*c).reply_len, redis_empty_ctx)
            == FAILURE as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_short;
    if php_zend_type_core::value_is_nonzero(fail) {
        loop {
            let fresh27 = (*mctx).count;
            (*mctx).count = (*mctx).count - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh27)) {
                break;
            }
            add_next_index_bool(z_multi, 0 as ::core::ffi::c_int != 0);
        }
    }
    if php_zend_type_core::value_is_nonzero((*mctx).last) {
        if cluster_is_atomic(c) {
            let mut __z: *mut zval = return_value;
            let mut __zv: *mut zval = z_multi;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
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
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
        } else {
            zval_addref_p(z_multi as *mut zval);
            add_next_index_zval(&raw mut (*c).multi_resp, z_multi);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_msetnx_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut mctx: *const clusterMultiCtx = ctx.c2rust_unnamed.ptr
        as *const clusterMultiCtx;
    let mut z_multi: *mut zval = &raw mut (*(*mctx).z_multi.value.ref_0).val;
    let mut real_argc: ::core::ffi::c_int = (*mctx).count / 2 as ::core::ffi::c_int;
    if (*c).reply_type as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid response type for MSETNX\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        loop {
            let fresh28 = real_argc;
            real_argc = real_argc - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh28)) {
                break;
            }
            add_next_index_bool(z_multi, 0 as ::core::ffi::c_int != 0);
        }
        return;
    }
    loop {
        let fresh29 = real_argc;
        real_argc = real_argc - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh29)) {
            break;
        }
        add_next_index_long(z_multi, (*c).reply_len as zend_long);
    }
    if php_zend_type_core::value_is_nonzero((*mctx).last) {
        if cluster_is_atomic(c) {
            let mut __z: *mut zval = return_value;
            let mut __zv: *mut zval = z_multi;
            if !(zval_get_type(__zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                if 1 as ::core::ffi::c_int != 0 && 0 as ::core::ffi::c_int == 0 {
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
                if 0 as ::core::ffi::c_int != 0 || 1 as ::core::ffi::c_int == 0 {
                    zval_ptr_dtor(__zv as *mut zval);
                }
            }
        } else {
            zval_addref_p(z_multi as *mut zval);
            add_next_index_zval(&raw mut (*c).multi_resp, z_multi);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_del_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut mctx: *const clusterMultiCtx = ctx.c2rust_unnamed.ptr
        as *const clusterMultiCtx;
    let mut z_multi: *mut zval = &raw mut (*(*mctx).z_multi.value.ref_0).val;
    if (*c).reply_type as ::core::ffi::c_int != TYPE_INT as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid reply type returned for DEL command\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if (*c).reply_len < 0 as ::core::ffi::c_longlong
        || (*c).reply_len
            > (ZEND_LONG_MAX as zend_long - (*z_multi).value.lval)
                as ::core::ffi::c_longlong
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid integer reply returned for DEL command\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else {
        (*z_multi).value.lval = ((*z_multi).value.lval as ::core::ffi::c_longlong
            + (*c).reply_len) as zend_long;
    }
    if php_zend_type_core::value_is_nonzero((*mctx).last) {
        if cluster_is_atomic(c) {
            let mut __z: *mut zval = return_value;
            (*__z).value.lval = (*z_multi).value.lval;
            (*__z).u1.type_info = IS_LONG as uint32_t;
        } else {
            add_next_index_long(&raw mut (*c).multi_resp, (*z_multi).value.lval);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mset_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    let mut mctx: *const clusterMultiCtx = ctx.c2rust_unnamed.ptr
        as *const clusterMultiCtx;
    let mut z_multi: *mut zval = &raw mut (*(*mctx).z_multi.value.ref_0).val;
    if (*c).reply_type as ::core::ffi::c_int != TYPE_LINE as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"Invalid reply type returned for MSET command\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*return_value).u1.type_info = IS_FALSE as uint32_t;
        return;
    }
    if php_zend_type_core::value_is_nonzero((*mctx).last) {
        if cluster_is_atomic(c) {
            (*return_value).u1.type_info = (if zend_is_true(z_multi)
                as ::core::ffi::c_int != 0
            {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
        } else {
            add_next_index_bool(&raw mut (*c).multi_resp, zend_is_true(z_multi));
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_raw_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop_raw
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        redis_empty_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        redis_empty_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_zipstr_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop_zipstr
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        redis_empty_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_zipdbl_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop_zipdbl
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        redis_empty_ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_dbl_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        1 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop_dbl
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        ctx,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_mbulk_assoc_resp(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut c: *mut redisCluster,
    mut ctx: RedisCmdCtx,
) {
    cluster_gen_mbulk_resp(
        execute_data,
        return_value,
        c,
        0 as ::core::ffi::c_int != 0,
        Some(
            mbulk_resp_loop_assoc
                as unsafe extern "C" fn(
                    *mut RedisSock,
                    *mut zval,
                    ::core::ffi::c_longlong,
                    RedisCmdCtx,
                ) -> ::core::ffi::c_int,
        ),
        ctx,
    );
}
unsafe extern "C" fn mbulk_resp_loop_dbl(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut line_len: ::core::ffi::c_int = 0;
    loop {
        let fresh19 = count;
        count = count - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh19)) {
            break;
        }
        line = redis_sock_read(redis_sock, &raw mut line_len);
        if php_zend_type_core::ptr_is_present(line.is_null()) {
            add_next_index_double(z_result, atof(line));
            _efree(line as *mut ::core::ffi::c_void);
        } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return FAILURE as ::core::ffi::c_int
        } else {
            add_next_index_bool(z_result, 0 as ::core::ffi::c_int != 0);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn mbulk_resp_loop_raw(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut line_len: ::core::ffi::c_int = 0;
    loop {
        let fresh18 = count;
        count = count - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh18)) {
            break;
        }
        line = redis_sock_read(redis_sock, &raw mut line_len);
        if php_zend_type_core::ptr_is_absent(line.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        add_next_index_stringl(z_result, line, line_len as size_t);
        _efree(line as *mut ::core::ffi::c_void);
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn mbulk_resp_loop(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut line_len: ::core::ffi::c_int = 0;
    loop {
        let fresh15 = count;
        count = count - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh15)) {
            break;
        }
        line = redis_sock_read(redis_sock, &raw mut line_len);
        if php_zend_type_core::ptr_is_present(line.is_null()) {
            let mut z_unpacked: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            redis_unpack(redis_sock, line, line_len, &raw mut z_unpacked);
            add_next_index_zval(z_result, &raw mut z_unpacked);
            _efree(line as *mut ::core::ffi::c_void);
        } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            return FAILURE as ::core::ffi::c_int
        } else {
            add_next_index_bool(z_result, 0 as ::core::ffi::c_int != 0);
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn mbulk_resp_loop_zipstr(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut idx: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut line_len: ::core::ffi::c_int = 0;
    if count % 2 as ::core::ffi::c_longlong != 0 as ::core::ffi::c_longlong {
        return -(1 as ::core::ffi::c_int);
    }
    loop {
        let fresh25 = count;
        count = count - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh25)) {
            break;
        }
        line = redis_sock_read(redis_sock, &raw mut line_len);
        if php_zend_type_core::ptr_is_absent(line.is_null()) {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            return FAILURE as ::core::ffi::c_int;
        }
        let fresh26 = idx;
        idx = idx + 1;
        if fresh26 % 2 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
            key = line;
        } else {
            let mut z_unpacked: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            redis_unpack(redis_sock, line, line_len, &raw mut z_unpacked);
            add_assoc_zval(z_result, key, &raw mut z_unpacked);
            _efree(line as *mut ::core::ffi::c_void);
            _efree(key as *mut ::core::ffi::c_void);
            key = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn mbulk_resp_loop_zipdbl(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut line_len: ::core::ffi::c_int = 0;
    let mut key_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut idx: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    if count % 2 as ::core::ffi::c_longlong != 0 as ::core::ffi::c_longlong {
        return -(1 as ::core::ffi::c_int);
    }
    loop {
        let fresh16 = count;
        count = count - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh16)) {
            break;
        }
        line = redis_sock_read(redis_sock, &raw mut line_len);
        if php_zend_type_core::ptr_is_present(line.is_null()) {
            let fresh17 = idx;
            idx = idx + 1;
            if fresh17 % 2 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
                key = line;
                key_len = line_len;
            } else {
                let mut zv: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut z: *mut zval = &raw mut zv;
                redis_unpack(redis_sock, key, key_len, z);
                let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
                let mut zstr: *const zend_string = zval_get_tmp_string(
                    z as *mut zval,
                    &raw mut tmp,
                );
                add_assoc_double_ex(
                    z_result,
                    &raw const (*zstr).val as *const ::core::ffi::c_char,
                    (*zstr).len,
                    atof(line),
                );
                zend_tmp_string_release(tmp);
                zval_ptr_dtor_nogc(z as *mut zval);
                _efree(key as *mut ::core::ffi::c_void);
                key = ::core::ptr::null_mut::<::core::ffi::c_char>();
                _efree(line as *mut ::core::ffi::c_void);
            }
        } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                _efree(key as *mut ::core::ffi::c_void);
            }
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn mbulk_resp_loop_assoc(
    mut redis_sock: *mut RedisSock,
    mut z_result: *mut zval,
    mut count: ::core::ffi::c_longlong,
    mut ctx: RedisCmdCtx,
) -> ::core::ffi::c_int {
    let mut htctx: *mut HashTable = ctx.c2rust_unnamed.ptr as *mut HashTable;
    let mut zfield: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut z_unpacked: zval = _zval_struct {
        value: _zend_value {
            lval: 0 as ::core::ffi::c_int as zend_long,
        },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut line_len: ::core::ffi::c_int = 0;
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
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
            line = redis_sock_read(redis_sock, &raw mut line_len);
            if php_zend_type_core::ptr_is_present(line.is_null()) {
                redis_unpack(redis_sock, line, line_len, &raw mut z_unpacked);
                _efree(line as *mut ::core::ffi::c_void);
            } else if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                return FAILURE as ::core::ffi::c_int
            } else {
                z_unpacked.u1.type_info = IS_FALSE as uint32_t;
            }
            let mut _z1: *mut zval = zfield;
            let mut _z2: *const zval = &raw mut z_unpacked;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    zend_gc_addref(&raw mut (*htctx).gc);
    let mut __arr: *mut zend_array = htctx as *mut zend_array;
    let mut __z: *mut zval = z_result;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn free_seed_array(
    mut seeds: *mut *mut zend_string,
    mut nseeds: uint32_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(seeds.is_null()) {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as uint32_t) < nseeds {
        zend_string_release(*seeds.offset(i as isize) as *mut zend_string);
        i += 1;
    }
    _efree(seeds as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn get_valid_seeds(
    mut input: *mut HashTable,
    mut nseeds: *mut uint32_t,
) -> *mut *mut zend_string {
    let mut valid: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut count: uint32_t = 0;
    let mut idx: uint32_t = 0 as uint32_t;
    let mut z_seed: *const zval = ::core::ptr::null::<zval>();
    let mut zkey: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut seeds: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    count = zend_hash_num_elements(input);
    if php_zend_type_core::value_is_zero(count) {
        return ::core::ptr::null_mut::<*mut zend_string>();
    }
    valid = (if 0 != 0 {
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
    _zend_hash_init(valid, count, None, 0 as ::core::ffi::c_int != 0);
    let mut __ht: *const HashTable = input;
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
            z_seed = _z;
            if (zval_get_type(z_seed) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                z_seed = &raw mut (*(*z_seed).value.ref_0).val;
            }
            if zval_get_type(z_seed) as ::core::ffi::c_int != IS_STRING {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Skipping non-string entry in seeds array\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else if strrchr(
                    &raw mut (*(*z_seed).value.str_0).val as *mut ::core::ffi::c_char,
                    ':' as i32,
                )
                .is_null()
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Seed '%s' not in host:port format, ignoring\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*z_seed).value.str_0).val as *mut ::core::ffi::c_char,
                );
            } else {
                zend_hash_str_add_empty_element(
                    valid,
                    &raw mut (*(*z_seed).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*z_seed).value.str_0).len,
                );
            }
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    count = zend_hash_num_elements(valid);
    if !(php_zend_type_core::value_is_zero(count)) {
        seeds = _ecalloc(
            count as size_t,
            ::core::mem::size_of::<*mut zend_string>() as size_t,
        ) as *mut *mut zend_string;
        let mut __ht_0: *const HashTable = valid;
        let mut __h: zend_ulong = 0;
        let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut _idx: uint32_t = 0 as uint32_t;
        let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t)
            .wrapping_add(
                ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                    .wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
            );
        let mut __z: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked
            as *mut ::core::ffi::c_char)
            .offset((_idx as size_t).wrapping_mul(_size_0) as isize) as *mut zval;
        let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx);
        while php_zend_type_core::value_is_positive(_count_0) {
            let mut _z_0: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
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
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long != 0)
            {
                zkey = __key;
                if php_zend_type_core::ptr_is_absent(zkey.is_null()) {
                    zend_error_noreturn(
                        E_ERROR,
                        b"Invalid seed key in valid seeds hash\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                let fresh4 = idx;
                idx = idx.wrapping_add(1);
                let ref mut fresh5 = *seeds.offset(fresh4 as isize);
                *fresh5 = zend_string_copy(zkey as *mut zend_string) as *mut zend_string;
            }
            _count_0 = _count_0.wrapping_sub(1);
        }
        *nseeds = idx;
    }
    zend_hash_destroy(valid);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(valid as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _efree_large(
                valid as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                valid as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(valid as *mut ::core::ffi::c_void);
    }
    return seeds;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_validate_args(
    mut timeout: ::core::ffi::c_double,
    mut read_timeout: ::core::ffi::c_double,
    mut seeds: *mut HashTable,
    mut nseeds: *mut uint32_t,
    mut errstr: *mut *const ::core::ffi::c_char,
) -> *mut *mut zend_string {
    let mut retval: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    if timeout > INT_MAX as ::core::ffi::c_double {
        if php_zend_type_core::ptr_is_present(errstr.is_null()) {
            *errstr = b"Invalid timeout\0" as *const u8 as *const ::core::ffi::c_char;
        }
        return ::core::ptr::null_mut::<*mut zend_string>();
    }
    if read_timeout > INT_MAX as ::core::ffi::c_double {
        if php_zend_type_core::ptr_is_present(errstr.is_null()) {
            *errstr = b"Invalid read timeout\0" as *const u8
                as *const ::core::ffi::c_char;
        }
        return ::core::ptr::null_mut::<*mut zend_string>();
    }
    retval = get_valid_seeds(seeds, nseeds);
    if php_zend_type_core::ptr_is_absent(retval.is_null()) && php_zend_type_core::ptr_is_present(errstr.is_null()) {
        *errstr = b"No valid seeds detected\0" as *const u8
            as *const ::core::ffi::c_char;
    }
    return retval;
}
unsafe extern "C" fn cluster_cmp_seeds(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut za: *const zend_string = *(a as *const *mut zend_string);
    let mut zb: *const zend_string = *(b as *const *mut zend_string);
    return strcmp(
        &raw const (*za).val as *const ::core::ffi::c_char,
        &raw const (*zb).val as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn cluster_swap_seeds(
    mut a: *mut ::core::ffi::c_void,
    mut b: *mut ::core::ffi::c_void,
) {
    let mut za: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut zb: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut tmp: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    za = a as *mut *mut zend_string;
    zb = b as *mut *mut zend_string;
    tmp = *za;
    *za = *zb;
    *zb = tmp;
}
pub const SLOT_CACHE_PREFIX: [::core::ffi::c_char; 16] = unsafe {
    ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"phpredis_slots:\0")
};
#[no_mangle]
pub unsafe extern "C" fn cluster_hash_seeds(
    mut seeds: *mut *mut zend_string,
    mut count: uint32_t,
) -> *mut zend_string {
    let mut hash: smart_str = smart_str {
        s: ::core::ptr::null_mut::<zend_string>(),
        a: 0,
    };
    let mut i: size_t = 0;
    zend_sort(
        seeds as *mut ::core::ffi::c_void,
        count as size_t,
        ::core::mem::size_of::<*mut zend_string>() as size_t,
        Some(
            cluster_cmp_seeds
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        Some(
            cluster_swap_seeds
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
    );
    smart_str_appendl(
        &raw mut hash,
        SLOT_CACHE_PREFIX.as_ptr(),
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    i = 0 as size_t;
    while i < count as size_t {
        smart_str_appendc(&raw mut hash, '[' as i32 as ::core::ffi::c_char);
        smart_str_append_ex(
            &raw mut hash,
            *seeds.offset(i as isize),
            0 as ::core::ffi::c_int != 0,
        );
        smart_str_appendc(&raw mut hash, ']' as i32 as ::core::ffi::c_char);
        i = i.wrapping_add(1);
    }
    smart_str_0(&raw mut hash);
    return hash.s;
}
#[no_mangle]
pub unsafe extern "C" fn cluster_cache_load(
    mut hash: *mut zend_string,
) -> *mut redisCachedCluster {
    let mut le: *const zend_resource = ::core::ptr::null::<zend_resource>();
    le = zend_hash_find_ptr(
        &raw mut executor_globals.persistent_list,
        hash as *mut zend_string,
    ) as *const zend_resource;
    if php_zend_type_core::ptr_is_present(le.is_null()) {
        if (*le).type_0 == le_cluster_slot_cache {
            return (*le).ptr as *mut redisCachedCluster;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid slot cache resource\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return ::core::ptr::null_mut::<redisCachedCluster>();
}
#[no_mangle]
pub unsafe extern "C" fn cluster_cache_store(
    mut hash: *mut zend_string,
    mut nodes: *mut HashTable,
) {
    let mut cc: *mut redisCachedCluster = cluster_cache_create(hash, nodes);
    zend_register_persistent_resource_ex(
        (*cc).hash,
        cc as *mut ::core::ffi::c_void,
        le_cluster_slot_cache,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cluster_cache_clear(mut c: *const redisCluster) {
    if php_zend_type_core::ptr_is_present((*c).cache_key.is_null()) {
        zend_hash_del(
            &raw mut executor_globals.persistent_list,
            (*c).cache_key as *mut zend_string,
        );
    }
}
static mut crc16tab: [uint16_t; 256] = [
    0 as ::core::ffi::c_int as uint16_t,
    0x1021 as ::core::ffi::c_int as uint16_t,
    0x2042 as ::core::ffi::c_int as uint16_t,
    0x3063 as ::core::ffi::c_int as uint16_t,
    0x4084 as ::core::ffi::c_int as uint16_t,
    0x50a5 as ::core::ffi::c_int as uint16_t,
    0x60c6 as ::core::ffi::c_int as uint16_t,
    0x70e7 as ::core::ffi::c_int as uint16_t,
    0x8108 as ::core::ffi::c_int as uint16_t,
    0x9129 as ::core::ffi::c_int as uint16_t,
    0xa14a as ::core::ffi::c_int as uint16_t,
    0xb16b as ::core::ffi::c_int as uint16_t,
    0xc18c as ::core::ffi::c_int as uint16_t,
    0xd1ad as ::core::ffi::c_int as uint16_t,
    0xe1ce as ::core::ffi::c_int as uint16_t,
    0xf1ef as ::core::ffi::c_int as uint16_t,
    0x1231 as ::core::ffi::c_int as uint16_t,
    0x210 as ::core::ffi::c_int as uint16_t,
    0x3273 as ::core::ffi::c_int as uint16_t,
    0x2252 as ::core::ffi::c_int as uint16_t,
    0x52b5 as ::core::ffi::c_int as uint16_t,
    0x4294 as ::core::ffi::c_int as uint16_t,
    0x72f7 as ::core::ffi::c_int as uint16_t,
    0x62d6 as ::core::ffi::c_int as uint16_t,
    0x9339 as ::core::ffi::c_int as uint16_t,
    0x8318 as ::core::ffi::c_int as uint16_t,
    0xb37b as ::core::ffi::c_int as uint16_t,
    0xa35a as ::core::ffi::c_int as uint16_t,
    0xd3bd as ::core::ffi::c_int as uint16_t,
    0xc39c as ::core::ffi::c_int as uint16_t,
    0xf3ff as ::core::ffi::c_int as uint16_t,
    0xe3de as ::core::ffi::c_int as uint16_t,
    0x2462 as ::core::ffi::c_int as uint16_t,
    0x3443 as ::core::ffi::c_int as uint16_t,
    0x420 as ::core::ffi::c_int as uint16_t,
    0x1401 as ::core::ffi::c_int as uint16_t,
    0x64e6 as ::core::ffi::c_int as uint16_t,
    0x74c7 as ::core::ffi::c_int as uint16_t,
    0x44a4 as ::core::ffi::c_int as uint16_t,
    0x5485 as ::core::ffi::c_int as uint16_t,
    0xa56a as ::core::ffi::c_int as uint16_t,
    0xb54b as ::core::ffi::c_int as uint16_t,
    0x8528 as ::core::ffi::c_int as uint16_t,
    0x9509 as ::core::ffi::c_int as uint16_t,
    0xe5ee as ::core::ffi::c_int as uint16_t,
    0xf5cf as ::core::ffi::c_int as uint16_t,
    0xc5ac as ::core::ffi::c_int as uint16_t,
    0xd58d as ::core::ffi::c_int as uint16_t,
    0x3653 as ::core::ffi::c_int as uint16_t,
    0x2672 as ::core::ffi::c_int as uint16_t,
    0x1611 as ::core::ffi::c_int as uint16_t,
    0x630 as ::core::ffi::c_int as uint16_t,
    0x76d7 as ::core::ffi::c_int as uint16_t,
    0x66f6 as ::core::ffi::c_int as uint16_t,
    0x5695 as ::core::ffi::c_int as uint16_t,
    0x46b4 as ::core::ffi::c_int as uint16_t,
    0xb75b as ::core::ffi::c_int as uint16_t,
    0xa77a as ::core::ffi::c_int as uint16_t,
    0x9719 as ::core::ffi::c_int as uint16_t,
    0x8738 as ::core::ffi::c_int as uint16_t,
    0xf7df as ::core::ffi::c_int as uint16_t,
    0xe7fe as ::core::ffi::c_int as uint16_t,
    0xd79d as ::core::ffi::c_int as uint16_t,
    0xc7bc as ::core::ffi::c_int as uint16_t,
    0x48c4 as ::core::ffi::c_int as uint16_t,
    0x58e5 as ::core::ffi::c_int as uint16_t,
    0x6886 as ::core::ffi::c_int as uint16_t,
    0x78a7 as ::core::ffi::c_int as uint16_t,
    0x840 as ::core::ffi::c_int as uint16_t,
    0x1861 as ::core::ffi::c_int as uint16_t,
    0x2802 as ::core::ffi::c_int as uint16_t,
    0x3823 as ::core::ffi::c_int as uint16_t,
    0xc9cc as ::core::ffi::c_int as uint16_t,
    0xd9ed as ::core::ffi::c_int as uint16_t,
    0xe98e as ::core::ffi::c_int as uint16_t,
    0xf9af as ::core::ffi::c_int as uint16_t,
    0x8948 as ::core::ffi::c_int as uint16_t,
    0x9969 as ::core::ffi::c_int as uint16_t,
    0xa90a as ::core::ffi::c_int as uint16_t,
    0xb92b as ::core::ffi::c_int as uint16_t,
    0x5af5 as ::core::ffi::c_int as uint16_t,
    0x4ad4 as ::core::ffi::c_int as uint16_t,
    0x7ab7 as ::core::ffi::c_int as uint16_t,
    0x6a96 as ::core::ffi::c_int as uint16_t,
    0x1a71 as ::core::ffi::c_int as uint16_t,
    0xa50 as ::core::ffi::c_int as uint16_t,
    0x3a33 as ::core::ffi::c_int as uint16_t,
    0x2a12 as ::core::ffi::c_int as uint16_t,
    0xdbfd as ::core::ffi::c_int as uint16_t,
    0xcbdc as ::core::ffi::c_int as uint16_t,
    0xfbbf as ::core::ffi::c_int as uint16_t,
    0xeb9e as ::core::ffi::c_int as uint16_t,
    0x9b79 as ::core::ffi::c_int as uint16_t,
    0x8b58 as ::core::ffi::c_int as uint16_t,
    0xbb3b as ::core::ffi::c_int as uint16_t,
    0xab1a as ::core::ffi::c_int as uint16_t,
    0x6ca6 as ::core::ffi::c_int as uint16_t,
    0x7c87 as ::core::ffi::c_int as uint16_t,
    0x4ce4 as ::core::ffi::c_int as uint16_t,
    0x5cc5 as ::core::ffi::c_int as uint16_t,
    0x2c22 as ::core::ffi::c_int as uint16_t,
    0x3c03 as ::core::ffi::c_int as uint16_t,
    0xc60 as ::core::ffi::c_int as uint16_t,
    0x1c41 as ::core::ffi::c_int as uint16_t,
    0xedae as ::core::ffi::c_int as uint16_t,
    0xfd8f as ::core::ffi::c_int as uint16_t,
    0xcdec as ::core::ffi::c_int as uint16_t,
    0xddcd as ::core::ffi::c_int as uint16_t,
    0xad2a as ::core::ffi::c_int as uint16_t,
    0xbd0b as ::core::ffi::c_int as uint16_t,
    0x8d68 as ::core::ffi::c_int as uint16_t,
    0x9d49 as ::core::ffi::c_int as uint16_t,
    0x7e97 as ::core::ffi::c_int as uint16_t,
    0x6eb6 as ::core::ffi::c_int as uint16_t,
    0x5ed5 as ::core::ffi::c_int as uint16_t,
    0x4ef4 as ::core::ffi::c_int as uint16_t,
    0x3e13 as ::core::ffi::c_int as uint16_t,
    0x2e32 as ::core::ffi::c_int as uint16_t,
    0x1e51 as ::core::ffi::c_int as uint16_t,
    0xe70 as ::core::ffi::c_int as uint16_t,
    0xff9f as ::core::ffi::c_int as uint16_t,
    0xefbe as ::core::ffi::c_int as uint16_t,
    0xdfdd as ::core::ffi::c_int as uint16_t,
    0xcffc as ::core::ffi::c_int as uint16_t,
    0xbf1b as ::core::ffi::c_int as uint16_t,
    0xaf3a as ::core::ffi::c_int as uint16_t,
    0x9f59 as ::core::ffi::c_int as uint16_t,
    0x8f78 as ::core::ffi::c_int as uint16_t,
    0x9188 as ::core::ffi::c_int as uint16_t,
    0x81a9 as ::core::ffi::c_int as uint16_t,
    0xb1ca as ::core::ffi::c_int as uint16_t,
    0xa1eb as ::core::ffi::c_int as uint16_t,
    0xd10c as ::core::ffi::c_int as uint16_t,
    0xc12d as ::core::ffi::c_int as uint16_t,
    0xf14e as ::core::ffi::c_int as uint16_t,
    0xe16f as ::core::ffi::c_int as uint16_t,
    0x1080 as ::core::ffi::c_int as uint16_t,
    0xa1 as ::core::ffi::c_int as uint16_t,
    0x30c2 as ::core::ffi::c_int as uint16_t,
    0x20e3 as ::core::ffi::c_int as uint16_t,
    0x5004 as ::core::ffi::c_int as uint16_t,
    0x4025 as ::core::ffi::c_int as uint16_t,
    0x7046 as ::core::ffi::c_int as uint16_t,
    0x6067 as ::core::ffi::c_int as uint16_t,
    0x83b9 as ::core::ffi::c_int as uint16_t,
    0x9398 as ::core::ffi::c_int as uint16_t,
    0xa3fb as ::core::ffi::c_int as uint16_t,
    0xb3da as ::core::ffi::c_int as uint16_t,
    0xc33d as ::core::ffi::c_int as uint16_t,
    0xd31c as ::core::ffi::c_int as uint16_t,
    0xe37f as ::core::ffi::c_int as uint16_t,
    0xf35e as ::core::ffi::c_int as uint16_t,
    0x2b1 as ::core::ffi::c_int as uint16_t,
    0x1290 as ::core::ffi::c_int as uint16_t,
    0x22f3 as ::core::ffi::c_int as uint16_t,
    0x32d2 as ::core::ffi::c_int as uint16_t,
    0x4235 as ::core::ffi::c_int as uint16_t,
    0x5214 as ::core::ffi::c_int as uint16_t,
    0x6277 as ::core::ffi::c_int as uint16_t,
    0x7256 as ::core::ffi::c_int as uint16_t,
    0xb5ea as ::core::ffi::c_int as uint16_t,
    0xa5cb as ::core::ffi::c_int as uint16_t,
    0x95a8 as ::core::ffi::c_int as uint16_t,
    0x8589 as ::core::ffi::c_int as uint16_t,
    0xf56e as ::core::ffi::c_int as uint16_t,
    0xe54f as ::core::ffi::c_int as uint16_t,
    0xd52c as ::core::ffi::c_int as uint16_t,
    0xc50d as ::core::ffi::c_int as uint16_t,
    0x34e2 as ::core::ffi::c_int as uint16_t,
    0x24c3 as ::core::ffi::c_int as uint16_t,
    0x14a0 as ::core::ffi::c_int as uint16_t,
    0x481 as ::core::ffi::c_int as uint16_t,
    0x7466 as ::core::ffi::c_int as uint16_t,
    0x6447 as ::core::ffi::c_int as uint16_t,
    0x5424 as ::core::ffi::c_int as uint16_t,
    0x4405 as ::core::ffi::c_int as uint16_t,
    0xa7db as ::core::ffi::c_int as uint16_t,
    0xb7fa as ::core::ffi::c_int as uint16_t,
    0x8799 as ::core::ffi::c_int as uint16_t,
    0x97b8 as ::core::ffi::c_int as uint16_t,
    0xe75f as ::core::ffi::c_int as uint16_t,
    0xf77e as ::core::ffi::c_int as uint16_t,
    0xc71d as ::core::ffi::c_int as uint16_t,
    0xd73c as ::core::ffi::c_int as uint16_t,
    0x26d3 as ::core::ffi::c_int as uint16_t,
    0x36f2 as ::core::ffi::c_int as uint16_t,
    0x691 as ::core::ffi::c_int as uint16_t,
    0x16b0 as ::core::ffi::c_int as uint16_t,
    0x6657 as ::core::ffi::c_int as uint16_t,
    0x7676 as ::core::ffi::c_int as uint16_t,
    0x4615 as ::core::ffi::c_int as uint16_t,
    0x5634 as ::core::ffi::c_int as uint16_t,
    0xd94c as ::core::ffi::c_int as uint16_t,
    0xc96d as ::core::ffi::c_int as uint16_t,
    0xf90e as ::core::ffi::c_int as uint16_t,
    0xe92f as ::core::ffi::c_int as uint16_t,
    0x99c8 as ::core::ffi::c_int as uint16_t,
    0x89e9 as ::core::ffi::c_int as uint16_t,
    0xb98a as ::core::ffi::c_int as uint16_t,
    0xa9ab as ::core::ffi::c_int as uint16_t,
    0x5844 as ::core::ffi::c_int as uint16_t,
    0x4865 as ::core::ffi::c_int as uint16_t,
    0x7806 as ::core::ffi::c_int as uint16_t,
    0x6827 as ::core::ffi::c_int as uint16_t,
    0x18c0 as ::core::ffi::c_int as uint16_t,
    0x8e1 as ::core::ffi::c_int as uint16_t,
    0x3882 as ::core::ffi::c_int as uint16_t,
    0x28a3 as ::core::ffi::c_int as uint16_t,
    0xcb7d as ::core::ffi::c_int as uint16_t,
    0xdb5c as ::core::ffi::c_int as uint16_t,
    0xeb3f as ::core::ffi::c_int as uint16_t,
    0xfb1e as ::core::ffi::c_int as uint16_t,
    0x8bf9 as ::core::ffi::c_int as uint16_t,
    0x9bd8 as ::core::ffi::c_int as uint16_t,
    0xabbb as ::core::ffi::c_int as uint16_t,
    0xbb9a as ::core::ffi::c_int as uint16_t,
    0x4a75 as ::core::ffi::c_int as uint16_t,
    0x5a54 as ::core::ffi::c_int as uint16_t,
    0x6a37 as ::core::ffi::c_int as uint16_t,
    0x7a16 as ::core::ffi::c_int as uint16_t,
    0xaf1 as ::core::ffi::c_int as uint16_t,
    0x1ad0 as ::core::ffi::c_int as uint16_t,
    0x2ab3 as ::core::ffi::c_int as uint16_t,
    0x3a92 as ::core::ffi::c_int as uint16_t,
    0xfd2e as ::core::ffi::c_int as uint16_t,
    0xed0f as ::core::ffi::c_int as uint16_t,
    0xdd6c as ::core::ffi::c_int as uint16_t,
    0xcd4d as ::core::ffi::c_int as uint16_t,
    0xbdaa as ::core::ffi::c_int as uint16_t,
    0xad8b as ::core::ffi::c_int as uint16_t,
    0x9de8 as ::core::ffi::c_int as uint16_t,
    0x8dc9 as ::core::ffi::c_int as uint16_t,
    0x7c26 as ::core::ffi::c_int as uint16_t,
    0x6c07 as ::core::ffi::c_int as uint16_t,
    0x5c64 as ::core::ffi::c_int as uint16_t,
    0x4c45 as ::core::ffi::c_int as uint16_t,
    0x3ca2 as ::core::ffi::c_int as uint16_t,
    0x2c83 as ::core::ffi::c_int as uint16_t,
    0x1ce0 as ::core::ffi::c_int as uint16_t,
    0xcc1 as ::core::ffi::c_int as uint16_t,
    0xef1f as ::core::ffi::c_int as uint16_t,
    0xff3e as ::core::ffi::c_int as uint16_t,
    0xcf5d as ::core::ffi::c_int as uint16_t,
    0xdf7c as ::core::ffi::c_int as uint16_t,
    0xaf9b as ::core::ffi::c_int as uint16_t,
    0xbfba as ::core::ffi::c_int as uint16_t,
    0x8fd9 as ::core::ffi::c_int as uint16_t,
    0x9ff8 as ::core::ffi::c_int as uint16_t,
    0x6e17 as ::core::ffi::c_int as uint16_t,
    0x7e36 as ::core::ffi::c_int as uint16_t,
    0x4e55 as ::core::ffi::c_int as uint16_t,
    0x5e74 as ::core::ffi::c_int as uint16_t,
    0x2e93 as ::core::ffi::c_int as uint16_t,
    0x3eb2 as ::core::ffi::c_int as uint16_t,
    0xed1 as ::core::ffi::c_int as uint16_t,
    0x1ef0 as ::core::ffi::c_int as uint16_t,
];
#[inline]
unsafe extern "C" fn crc16(
    mut buf: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> uint16_t {
    let mut counter: ::core::ffi::c_int = 0;
    let mut crc: uint16_t = 0 as uint16_t;
    counter = 0 as ::core::ffi::c_int;
    while counter < len {
        let fresh3 = buf;
        buf = buf.offset(1);
        crc = ((crc as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            ^ crc16tab[((crc as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                ^ *fresh3 as ::core::ffi::c_int) & 0xff as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int) as uint16_t;
        counter += 1;
    }
    return crc;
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
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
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
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
