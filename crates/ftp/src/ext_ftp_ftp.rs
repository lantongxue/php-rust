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
pub struct sockaddr_x25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_un {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ns {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_iso {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ipx {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_inarp {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_eon {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_dl {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_ax25 {
    _private: [u8; 0],
}
#[repr(C)]
pub struct sockaddr_at {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_ctx_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_method_st {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ssl_session_st {
    _private: [u8; 0],
}
extern "C" {
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn add_next_index_string(
        arg: *mut zval,
        str: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut zend_known_strings: *mut *mut zend_string;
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
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn ap_php_slprintf(
        buf: *mut ::core::ffi::c_char,
        len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn _php_stream_putc(
        stream: *mut php_stream,
        c: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_get_line(
        stream: *mut php_stream,
        buf: *mut ::core::ffi::c_char,
        maxlen: size_t,
        returned_len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bind(
        __fd: ::core::ffi::c_int,
        __addr: __CONST_SOCKADDR_ARG,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn getsockname(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn getpeername(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn send(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn accept(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn _php_stream_fopen_tmpfile(dummy: ::core::ffi::c_int) -> *mut php_stream;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn time(__timer: *mut time_t) -> time_t;
    fn mktime(__tp: *mut tm) -> time_t;
    fn gmtime_r(__timer: *const time_t, __tp: *mut tm) -> *mut tm;
    fn clock_gettime(__clock_id: clockid_t, __tp: *mut timespec) -> ::core::ffi::c_int;
    fn ERR_get_error() -> ::core::ffi::c_ulong;
    fn ERR_clear_error();
    fn ERR_error_string_n(
        e: ::core::ffi::c_ulong,
        buf: *mut ::core::ffi::c_char,
        len: size_t,
    );
    fn SSL_CTX_set_options(ctx: *mut SSL_CTX, op: uint64_t) -> uint64_t;
    fn SSL_CTX_sess_set_new_cb(
        ctx: *mut SSL_CTX,
        new_session_cb: Option<
            unsafe extern "C" fn(*mut ssl_st, *mut SSL_SESSION) -> ::core::ffi::c_int,
        >,
    );
    fn SSL_CTX_new(meth: *const SSL_METHOD) -> *mut SSL_CTX;
    fn SSL_CTX_free(_: *mut SSL_CTX);
    fn SSL_set_fd(s: *mut SSL, fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn SSL_copy_session_id(to: *mut SSL, from: *const SSL) -> ::core::ffi::c_int;
    fn SSL_SESSION_free(ses: *mut SSL_SESSION);
    fn SSL_set_session(to: *mut SSL, session: *mut SSL_SESSION) -> ::core::ffi::c_int;
    fn SSL_new(ctx: *mut SSL_CTX) -> *mut SSL;
    fn SSL_free(ssl: *mut SSL);
    fn SSL_connect(ssl: *mut SSL) -> ::core::ffi::c_int;
    fn SSL_read(
        ssl: *mut SSL,
        buf: *mut ::core::ffi::c_void,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_write(
        ssl: *mut SSL,
        buf: *const ::core::ffi::c_void,
        num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn SSL_CTX_ctrl(
        ctx: *mut SSL_CTX,
        cmd: ::core::ffi::c_int,
        larg: ::core::ffi::c_long,
        parg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_long;
    fn SSL_get_error(s: *const SSL, ret_code: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn TLS_client_method() -> *const SSL_METHOD;
    fn SSL_shutdown(s: *mut SSL) -> ::core::ffi::c_int;
    fn SSL_get1_session(ssl: *mut SSL) -> *mut SSL_SESSION;
    fn SSL_get_SSL_CTX(ssl: *const SSL) -> *mut SSL_CTX;
    fn SSL_set_ex_data(
        ssl: *mut SSL,
        idx: ::core::ffi::c_int,
        data: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn SSL_get_ex_data(
        ssl: *const SSL,
        idx: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_network_connect_socket_to_host(
        host: *const ::core::ffi::c_char,
        port: ::core::ffi::c_ushort,
        socktype: ::core::ffi::c_int,
        asynchronous: ::core::ffi::c_int,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
        bindto: *const ::core::ffi::c_char,
        bindport: ::core::ffi::c_ushort,
        sockopts: ::core::ffi::c_long,
    ) -> php_socket_t;
    fn php_network_connect_socket(
        sockfd: php_socket_t,
        addr: *const sockaddr,
        addrlen: socklen_t,
        asynchronous: ::core::ffi::c_int,
        timeout: *mut timeval,
        error_string: *mut *mut zend_string,
        error_code: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn php_any_addr(
        family: ::core::ffi::c_int,
        addr: *mut php_sockaddr_storage,
        port: ::core::ffi::c_ushort,
    );
    fn php_sockaddr_size(addr: *mut php_sockaddr_storage) -> socklen_t;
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
pub type __clockid_t = ::core::ffi::c_int;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type clockid_t = __clockid_t;
pub type time_t = __time_t;
pub type int64_t = __int64_t;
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
pub type socklen_t = __socklen_t;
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
pub type zend_hrtime_t = uint64_t;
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
// Hand-written bitfield accessors (round 533, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [::core::ffi::c_char; 118],
    pub __ss_align: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union __SOCKADDR_ARG {
    pub __sockaddr__: *mut sockaddr,
    pub __sockaddr_at__: *mut sockaddr_at,
    pub __sockaddr_ax25__: *mut sockaddr_ax25,
    pub __sockaddr_dl__: *mut sockaddr_dl,
    pub __sockaddr_eon__: *mut sockaddr_eon,
    pub __sockaddr_in__: *mut sockaddr_in,
    pub __sockaddr_in6__: *mut sockaddr_in6,
    pub __sockaddr_inarp__: *mut sockaddr_inarp,
    pub __sockaddr_ipx__: *mut sockaddr_ipx,
    pub __sockaddr_iso__: *mut sockaddr_iso,
    pub __sockaddr_ns__: *mut sockaddr_ns,
    pub __sockaddr_un__: *mut sockaddr_un,
    pub __sockaddr_x25__: *mut sockaddr_x25,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __in6_u: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub __u6_addr8: [uint8_t; 16],
    pub __u6_addr16: [uint16_t; 8],
    pub __u6_addr32: [uint32_t; 4],
}
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union __CONST_SOCKADDR_ARG {
    pub __sockaddr__: *const sockaddr,
    pub __sockaddr_at__: *const sockaddr_at,
    pub __sockaddr_ax25__: *const sockaddr_ax25,
    pub __sockaddr_dl__: *const sockaddr_dl,
    pub __sockaddr_eon__: *const sockaddr_eon,
    pub __sockaddr_in__: *const sockaddr_in,
    pub __sockaddr_in6__: *const sockaddr_in6,
    pub __sockaddr_inarp__: *const sockaddr_inarp,
    pub __sockaddr_ipx__: *const sockaddr_ipx,
    pub __sockaddr_iso__: *const sockaddr_iso,
    pub __sockaddr_ns__: *const sockaddr_ns,
    pub __sockaddr_un__: *const sockaddr_un,
    pub __sockaddr_x25__: *const sockaddr_x25,
}
pub type SSL = ssl_st;
pub type SSL_CTX = ssl_ctx_st;
pub type SSL_METHOD = ssl_method_st;
pub type SSL_SESSION = ssl_session_st;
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
pub type php_sockaddr_storage = sockaddr_storage;
pub type ftptype = ::core::ffi::c_uint;
pub const FTPTYPE_IMAGE: ftptype = 2;
pub const FTPTYPE_ASCII: ftptype = 1;
pub type ftptype_t = ftptype;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct databuf {
    pub listener: ::core::ffi::c_int,
    pub fd: php_socket_t,
    pub type_0: ftptype_t,
    pub buf: [::core::ffi::c_char; 4096],
    pub ssl_handle: *mut SSL,
    pub ssl_active: ::core::ffi::c_int,
}
pub type databuf_t = databuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ftpbuf {
    pub fd: php_socket_t,
    pub localaddr: php_sockaddr_storage,
    pub resp: ::core::ffi::c_int,
    pub inbuf: [::core::ffi::c_char; 4096],
    pub extra: *mut ::core::ffi::c_char,
    pub extralen: ::core::ffi::c_int,
    pub pwd: *mut ::core::ffi::c_char,
    pub syst: *mut ::core::ffi::c_char,
    pub type_0: ftptype_t,
    pub pasv: ::core::ffi::c_int,
    pub pasvaddr: php_sockaddr_storage,
    pub timeout_sec: zend_long,
    pub autoseek: ::core::ffi::c_int,
    pub usepasvaddress: ::core::ffi::c_int,
    pub data: *mut databuf_t,
    pub stream: *mut php_stream,
    pub nb: bool,
    pub in_use: bool,
    pub lastch: ::core::ffi::c_char,
    pub direction: bool,
    pub closestream: bool,
    pub use_ssl: bool,
    pub use_ssl_for_data: bool,
    pub old_ssl: bool,
    pub ssl_active: bool,
    pub ssl_handle: *mut SSL,
    pub last_ssl_session: *mut SSL_SESSION,
}
pub type ftpbuf_t = ftpbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub union ipbox {
    pub ia: [in_addr; 2],
    pub s: [::core::ffi::c_ushort; 4],
    pub c: [::core::ffi::c_uchar; 8],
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
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const POLLPRI: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const POLLOUT: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const POLLERR: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const POLLHUP: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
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
pub const PHP_STREAM_FLAG_EOL_UNIX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_DETECT_EOL: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_EOL_MAC: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int = PHP_STREAM_FREE_CALL_DTOR
    | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
#[inline(always)]
unsafe extern "C" fn zend_hrtime() -> zend_hrtime_t {
    let mut ts: timespec = timespec {
        tv_sec: 0 as __time_t,
        tv_nsec: 0 as __syscall_slong_t,
    };
    if (0 as ::core::ffi::c_int == clock_gettime(1 as clockid_t, &raw mut ts))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return (ts.tv_sec as zend_hrtime_t)
            .wrapping_mul(1000000000 as ::core::ffi::c_ulong as zend_hrtime_t)
            .wrapping_add(ts.tv_nsec as zend_hrtime_t);
    }
    return 0 as zend_hrtime_t;
}
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SSL_OP_TLSEXT_PADDING: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 4 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_SAFARI_ECDHE_ECDSA_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 6 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS: uint64_t = (1 as ::core::ffi::c_int
    as uint64_t) << 11 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_CRYPTOPRO_TLSEXT_BUG: uint64_t = (1 as ::core::ffi::c_int as uint64_t)
    << 31 as ::core::ffi::c_int as uint64_t;
pub const SSL_OP_ALL: uint64_t = SSL_OP_CRYPTOPRO_TLSEXT_BUG
    | SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS | SSL_OP_TLSEXT_PADDING
    | SSL_OP_SAFARI_ECDHE_ECDSA_BUG;
pub const SSL_ERROR_NONE: ::core::ffi::c_int = 0;
pub const SSL_ERROR_WANT_READ: ::core::ffi::c_int = 2;
pub const SSL_ERROR_WANT_WRITE: ::core::ffi::c_int = 3;
pub const SSL_ERROR_SYSCALL: ::core::ffi::c_int = 5;
pub const SSL_ERROR_ZERO_RETURN: ::core::ffi::c_int = 6;
pub const SSL_ERROR_WANT_CONNECT: ::core::ffi::c_int = 7;
pub const SSL_CTRL_SET_SESS_CACHE_MODE: ::core::ffi::c_int = 44 as ::core::ffi::c_int;
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STREAM_SOCKOP_NONE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const PHP_POLLREADABLE: ::core::ffi::c_int = POLLIN | POLLERR | POLLHUP;
#[inline]
unsafe extern "C" fn php_pollfd_for_ms(
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
    mut timeout: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut p: php_pollfd = pollfd {
        fd: 0,
        events: 0,
        revents: 0,
    };
    let mut n: ::core::ffi::c_int = 0;
    p.fd = fd as ::core::ffi::c_int;
    p.events = events as ::core::ffi::c_short;
    p.revents = 0 as ::core::ffi::c_short;
    n = poll(&raw mut p, 1 as nfds_t, timeout);
    if n > 0 as ::core::ffi::c_int {
        return p.revents as ::core::ffi::c_int;
    }
    return n;
}
pub const PHP_FTP_FAILED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_FTP_FINISHED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_FTP_MOREDATA: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FTP_BUFSIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn ftp_open(
    mut host: *const ::core::ffi::c_char,
    mut port: ::core::ffi::c_short,
    mut timeout_sec: zend_long,
) -> *mut ftpbuf_t {
    let mut ftp: *mut ftpbuf_t = ::core::ptr::null_mut::<ftpbuf_t>();
    let mut size: socklen_t = 0;
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    ftp = _ecalloc(1 as size_t, ::core::mem::size_of::<ftpbuf_t>() as size_t)
        as *mut ftpbuf_t;
    tv.tv_sec = timeout_sec as __time_t;
    tv.tv_usec = 0 as __suseconds_t;
    (*ftp).fd = php_network_connect_socket_to_host(
        host,
        (if php_zend_type_core::value_is_nonzero(port as ::core::ffi::c_int) {
            port as ::core::ffi::c_int
        } else {
            21 as ::core::ffi::c_int
        }) as ::core::ffi::c_ushort,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut tv,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_ushort,
        STREAM_SOCKOP_NONE as ::core::ffi::c_long,
    );
    if !((*ftp).fd == -(1 as ::core::ffi::c_int)) {
        (*ftp).timeout_sec = timeout_sec;
        (*ftp).nb = 0 as ::core::ffi::c_int != 0;
        size = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
        memset(
            &raw mut (*ftp).localaddr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            size as size_t,
        );
        if getsockname(
            (*ftp).fd as ::core::ffi::c_int,
            __SOCKADDR_ARG {
                __sockaddr__: &raw mut (*ftp).localaddr as *mut sockaddr,
            },
            &raw mut size,
        ) != 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"getsockname failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else if !(!ftp_getresp(ftp) || (*ftp).resp != 220 as ::core::ffi::c_int) {
            return ftp
        }
    }
    if (*ftp).fd != -(1 as ::core::ffi::c_int) {
        close((*ftp).fd as ::core::ffi::c_int);
    }
    _efree(ftp as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<ftpbuf_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ftp_close(mut ftp: *mut ftpbuf_t) {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*ftp).last_ssl_session.is_null()) {
        SSL_SESSION_free((*ftp).last_ssl_session);
    }
    data_close(ftp);
    if php_zend_type_core::ptr_is_present((*ftp).stream.is_null()) && php_zend_type_core::value_is_nonzero((*ftp).closestream as ::core::ffi::c_int) {
        _php_stream_free((*ftp).stream, PHP_STREAM_FREE_CLOSE);
    }
    if (*ftp).fd != -(1 as ::core::ffi::c_int) {
        if (*ftp).ssl_active {
            ftp_ssl_shutdown(ftp, (*ftp).fd, (*ftp).ssl_handle);
        }
        close((*ftp).fd as ::core::ffi::c_int);
    }
    ftp_gc(ftp);
    _efree(ftp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ftp_gc(mut ftp: *mut ftpbuf_t) {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*ftp).pwd.is_null()) {
        _efree((*ftp).pwd as *mut ::core::ffi::c_void);
        (*ftp).pwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*ftp).syst.is_null()) {
        _efree((*ftp).syst as *mut ::core::ffi::c_void);
        (*ftp).syst = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn ftp_quit(mut ftp: *mut ftpbuf_t) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"QUIT\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 221 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present((*ftp).pwd.is_null()) {
        _efree((*ftp).pwd as *mut ::core::ffi::c_void);
        (*ftp).pwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return true_0 != 0;
}
unsafe extern "C" fn ftp_ssl_new_session_cb(
    mut ssl: *mut SSL,
    mut sess: *mut SSL_SESSION,
) -> ::core::ffi::c_int {
    let mut ftp: *mut ftpbuf_t = SSL_get_ex_data(ssl, 0 as ::core::ffi::c_int)
        as *mut ftpbuf_t;
    if php_zend_type_core::ptr_is_present((*ftp).last_ssl_session.is_null()) {
        SSL_SESSION_free((*ftp).last_ssl_session);
    }
    (*ftp).last_ssl_session = SSL_get1_session(ssl);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_login(
    mut ftp: *mut ftpbuf_t,
    mut user: *const ::core::ffi::c_char,
    user_len: size_t,
    mut pass: *const ::core::ffi::c_char,
    pass_len: size_t,
) -> bool {
    let mut ctx: *mut SSL_CTX = ::core::ptr::null_mut::<SSL_CTX>();
    let mut ssl_ctx_options: ::core::ffi::c_long = SSL_OP_ALL as ::core::ffi::c_long;
    let mut err: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut retry: bool = false;
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int) && !(*ftp).ssl_active {
        if !ftp_putcmd(
            ftp,
            b"AUTH\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"TLS\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            return false_0 != 0;
        }
        if !ftp_getresp(ftp) {
            return false_0 != 0;
        }
        if (*ftp).resp != 234 as ::core::ffi::c_int {
            if !ftp_putcmd(
                ftp,
                b"AUTH\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                b"SSL\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                return false_0 != 0;
            }
            if !ftp_getresp(ftp) {
                return false_0 != 0;
            }
            if (*ftp).resp != 334 as ::core::ffi::c_int {
                return false_0 != 0
            } else {
                (*ftp).old_ssl = 1 as ::core::ffi::c_int != 0;
                (*ftp).use_ssl_for_data = 1 as ::core::ffi::c_int != 0;
            }
        }
        ctx = SSL_CTX_new(TLS_client_method());
        if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to create the SSL context\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        ssl_ctx_options = (ssl_ctx_options as uint64_t
            & !SSL_OP_DONT_INSERT_EMPTY_FRAGMENTS) as ::core::ffi::c_long;
        SSL_CTX_set_options(ctx, ssl_ctx_options as uint64_t);
        SSL_CTX_ctrl(
            ctx,
            SSL_CTRL_SET_SESS_CACHE_MODE,
            (0x1 as ::core::ffi::c_int | 0x2 as ::core::ffi::c_int
                | (0x100 as ::core::ffi::c_int | 0x200 as ::core::ffi::c_int))
                as ::core::ffi::c_long,
            NULL_0,
        );
        SSL_CTX_sess_set_new_cb(
            ctx,
            Some(
                ftp_ssl_new_session_cb
                    as unsafe extern "C" fn(
                        *mut SSL,
                        *mut SSL_SESSION,
                    ) -> ::core::ffi::c_int,
            ),
        );
        (*ftp).ssl_handle = SSL_new(ctx);
        SSL_set_ex_data(
            (*ftp).ssl_handle,
            0 as ::core::ffi::c_int,
            ftp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        SSL_CTX_free(ctx);
        if php_zend_type_core::ptr_is_absent((*ftp).ssl_handle.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to create the SSL handle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return false_0 != 0;
        }
        SSL_set_fd((*ftp).ssl_handle, (*ftp).fd as ::core::ffi::c_int);
        loop {
            res = SSL_connect((*ftp).ssl_handle);
            err = SSL_get_error((*ftp).ssl_handle, res);
            match err {
                SSL_ERROR_NONE => {
                    retry = false_0 != 0;
                }
                SSL_ERROR_ZERO_RETURN => {
                    retry = false_0 != 0;
                    SSL_shutdown((*ftp).ssl_handle);
                }
                SSL_ERROR_WANT_READ | SSL_ERROR_WANT_WRITE => {
                    let mut p: php_pollfd = pollfd {
                        fd: 0,
                        events: 0,
                        revents: 0,
                    };
                    let mut i: ::core::ffi::c_int = 0;
                    p.fd = (*ftp).fd as ::core::ffi::c_int;
                    p.events = (if err == SSL_ERROR_WANT_READ {
                        POLLIN | POLLPRI
                    } else {
                        POLLOUT
                    }) as ::core::ffi::c_short;
                    p.revents = 0 as ::core::ffi::c_short;
                    i = poll(&raw mut p, 1 as nfds_t, 300 as ::core::ffi::c_int);
                    retry = i > 0 as ::core::ffi::c_int;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL/TLS handshake failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    SSL_shutdown((*ftp).ssl_handle);
                    SSL_free((*ftp).ssl_handle);
                    return false_0 != 0;
                }
            }
            if !retry {
                break;
            }
        }
        (*ftp).ssl_active = true_0 != 0;
        if !(*ftp).old_ssl {
            if !ftp_putcmd(
                ftp,
                b"PBSZ\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                b"0\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                return false_0 != 0;
            }
            if !ftp_getresp(ftp) {
                return false_0 != 0;
            }
            if !ftp_putcmd(
                ftp,
                b"PROT\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                b"P\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) {
                return false_0 != 0;
            }
            if !ftp_getresp(ftp) {
                return false_0 != 0;
            }
            (*ftp).use_ssl_for_data = (*ftp).resp >= 200 as ::core::ffi::c_int
                && (*ftp).resp <= 299 as ::core::ffi::c_int;
        }
    }
    if !ftp_putcmd(
        ftp,
        b"USER\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        user,
        user_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) {
        return false_0 != 0;
    }
    if (*ftp).resp == 230 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    if (*ftp).resp != 331 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"PASS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        pass,
        pass_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) {
        return false_0 != 0;
    }
    return (*ftp).resp == 230 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_reinit(mut ftp: *mut ftpbuf_t) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    ftp_gc(ftp);
    (*ftp).nb = 0 as ::core::ffi::c_int != 0;
    if !ftp_putcmd(
        ftp,
        b"REIN\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 220 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_syst(mut ftp: *mut ftpbuf_t) -> *const ::core::ffi::c_char {
    let mut syst: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*ftp).syst.is_null()) {
        return (*ftp).syst;
    }
    if !ftp_putcmd(
        ftp,
        b"SYST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 215 as ::core::ffi::c_int {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    syst = &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char;
    while *syst as ::core::ffi::c_int == ' ' as i32 {
        syst = syst.offset(1);
    }
    end = strchr(syst, ' ' as i32);
    if php_zend_type_core::ptr_is_present(end.is_null()) {
        *end = 0 as ::core::ffi::c_char;
    }
    (*ftp).syst = _estrdup(syst);
    if php_zend_type_core::ptr_is_present(end.is_null()) {
        *end = ' ' as i32 as ::core::ffi::c_char;
    }
    return (*ftp).syst;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_pwd(mut ftp: *mut ftpbuf_t) -> *const ::core::ffi::c_char {
    let mut pwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*ftp).pwd.is_null()) {
        return (*ftp).pwd;
    }
    if !ftp_putcmd(
        ftp,
        b"PWD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 257 as ::core::ffi::c_int {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    pwd = strchr(&raw mut (*ftp).inbuf as *mut ::core::ffi::c_char, '"' as i32);
    if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    pwd = pwd.offset(1);
    end = strrchr(pwd, '"' as i32);
    if php_zend_type_core::ptr_is_absent(end.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*ftp).pwd = _estrndup(pwd, end.offset_from(pwd) as ::core::ffi::c_long as size_t);
    return (*ftp).pwd;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_exec(
    mut ftp: *mut ftpbuf_t,
    mut cmd: *const ::core::ffi::c_char,
    cmd_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"SITE EXEC\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
            .wrapping_sub(1 as size_t),
        cmd,
        cmd_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 200 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_raw(
    mut ftp: *mut ftpbuf_t,
    mut cmd: *const ::core::ffi::c_char,
    cmd_len: size_t,
    mut return_value: *mut zval,
) {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) || php_zend_type_core::ptr_is_absent(cmd.is_null()) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
        return;
    }
    if !ftp_putcmd(
        ftp,
        cmd,
        cmd_len,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        (*return_value).u1.type_info = IS_NULL as uint32_t;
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
    while ftp_readline(ftp) {
        add_next_index_string(
            return_value,
            &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char,
        );
        if *(*__ctype_b_loc())
            .offset(
                (*ftp).inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    (*ftp).inbuf[1 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    (*ftp).inbuf[2 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && (*ftp).inbuf[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == ' ' as i32
        {
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ftp_chdir(
    mut ftp: *mut ftpbuf_t,
    mut dir: *const ::core::ffi::c_char,
    dir_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present((*ftp).pwd.is_null()) {
        _efree((*ftp).pwd as *mut ::core::ffi::c_void);
        (*ftp).pwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !ftp_putcmd(
        ftp,
        b"CWD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        dir,
        dir_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 250 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_cdup(mut ftp: *mut ftpbuf_t) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present((*ftp).pwd.is_null()) {
        _efree((*ftp).pwd as *mut ::core::ffi::c_void);
        (*ftp).pwd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !ftp_putcmd(
        ftp,
        b"CDUP\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 250 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_mkdir(
    mut ftp: *mut ftpbuf_t,
    mut dir: *const ::core::ffi::c_char,
    dir_len: size_t,
) -> *mut zend_string {
    let mut mkd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if !ftp_putcmd(
        ftp,
        b"MKD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        dir,
        dir_len,
    ) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 257 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<zend_string>();
    }
    mkd = strchr(&raw mut (*ftp).inbuf as *mut ::core::ffi::c_char, '"' as i32);
    if php_zend_type_core::ptr_is_absent(mkd.is_null()) {
        return zend_string_init(dir, dir_len, 0 as ::core::ffi::c_int != 0)
            as *mut zend_string;
    }
    mkd = mkd.offset(1);
    end = strrchr(mkd, '"' as i32);
    if php_zend_type_core::ptr_is_absent(end.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    *end = 0 as ::core::ffi::c_char;
    ret = zend_string_init(
        mkd,
        end.offset_from(mkd) as ::core::ffi::c_long as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    *end = '"' as i32 as ::core::ffi::c_char;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_rmdir(
    mut ftp: *mut ftpbuf_t,
    mut dir: *const ::core::ffi::c_char,
    dir_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"RMD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
        dir,
        dir_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 250 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_chmod(
    mut ftp: *mut ftpbuf_t,
    mode: ::core::ffi::c_int,
    mut filename: *const ::core::ffi::c_char,
    filename_len: size_t,
) -> bool {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut buffer_len: size_t = 0;
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) || php_zend_type_core::value_is_zero(filename_len) {
        return false_0 != 0;
    }
    buffer_len = zend_spprintf(
        &raw mut buffer,
        0 as size_t,
        b"CHMOD %o %s\0" as *const u8 as *const ::core::ffi::c_char,
        mode,
        filename,
    );
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"SITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        buffer,
        buffer_len,
    ) {
        _efree(buffer as *mut ::core::ffi::c_void);
        return false_0 != 0;
    }
    _efree(buffer as *mut ::core::ffi::c_void);
    if !ftp_getresp(ftp) || (*ftp).resp != 200 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_alloc(
    mut ftp: *mut ftpbuf_t,
    size: zend_long,
    mut response: *mut *mut zend_string,
) -> bool {
    let mut buffer: [::core::ffi::c_char; 64] = [0; 64];
    let mut buffer_len: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) || php_zend_type_core::value_is_nonpositive(size) {
        return false_0 != 0;
    }
    buffer_len = ap_php_snprintf(
        &raw mut buffer as *mut ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t)
            .wrapping_sub(1 as size_t),
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
        size,
    );
    if buffer_len < 0 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"ALLO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut buffer as *mut ::core::ffi::c_char,
        buffer_len as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(response.is_null()) {
        *response = zend_string_init(
            &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char,
            strlen(&raw mut (*ftp).inbuf as *mut ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    if (*ftp).resp < 200 as ::core::ffi::c_int
        || (*ftp).resp >= 300 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_nlist(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> *mut *mut ::core::ffi::c_char {
    return ftp_genlist(
        ftp,
        b"NLST\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        path,
        path_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ftp_list(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut recursive: ::core::ffi::c_int,
) -> *mut *mut ::core::ffi::c_char {
    return ftp_genlist(
        ftp,
        if recursive != 0 {
            b"LIST -R\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"LIST\0" as *const u8 as *const ::core::ffi::c_char
        },
        if recursive != 0 {
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t)
        } else {
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t)
        },
        path,
        path_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ftp_mlsd(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> *mut *mut ::core::ffi::c_char {
    return ftp_genlist(
        ftp,
        b"MLSD\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        path,
        path_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ftp_mlsd_parse_line(
    mut ht: *mut HashTable,
    mut input: *const ::core::ffi::c_char,
) -> zend_result {
    let mut zstr: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut end: *const ::core::ffi::c_char = input.offset(strlen(input) as isize);
    let mut sp: *const ::core::ffi::c_char = memchr(
        input as *const ::core::ffi::c_void,
        ' ' as i32,
        end.offset_from(input) as ::core::ffi::c_long as size_t,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(sp.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Missing pathname in MLSD response\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut __z: *mut zval = &raw mut zstr;
    let mut __s: *mut zend_string = zend_string_init(
        sp.offset(1 as ::core::ffi::c_int as isize),
        (end.offset_from(sp) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
            as size_t,
        0 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_hash_update(
        ht,
        *zend_known_strings.offset(ZEND_STR_NAME as ::core::ffi::c_int as isize),
        &raw mut zstr,
    );
    end = sp;
    while input < end {
        let mut semi: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut eq: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        semi = memchr(
            input as *const ::core::ffi::c_void,
            ';' as i32,
            end.offset_from(input) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(semi.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Malformed fact in MLSD response\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        eq = memchr(
            input as *const ::core::ffi::c_void,
            '=' as i32,
            semi.offset_from(input) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(eq.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Malformed fact in MLSD response\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE;
        }
        let mut __z_0: *mut zval = &raw mut zstr;
        let mut __s_0: *mut zend_string = zend_string_init(
            eq.offset(1 as ::core::ffi::c_int as isize),
            (semi.offset_from(eq) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
                as size_t,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        (*__z_0).value.str_0 = __s_0 as *mut zend_string;
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
        zend_hash_str_update(
            ht,
            input,
            eq.offset_from(input) as ::core::ffi::c_long as size_t,
            &raw mut zstr,
        );
        input = semi.offset(1 as ::core::ffi::c_int as isize);
    }
    return SUCCESS;
}
unsafe extern "C" fn ftp_type(mut ftp: *mut ftpbuf_t, mut type_0: ftptype_t) -> bool {
    let mut typechar: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if type_0 as ::core::ffi::c_uint == (*ftp).type_0 as ::core::ffi::c_uint {
        return true_0 != 0;
    }
    if type_0 as ::core::ffi::c_uint
        == FTPTYPE_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        typechar = b"A\0" as *const u8 as *const ::core::ffi::c_char;
    } else if type_0 as ::core::ffi::c_uint
        == FTPTYPE_IMAGE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        typechar = b"I\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        return false_0 != 0
    }
    if !ftp_putcmd(
        ftp,
        b"TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        typechar,
        1 as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 200 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    (*ftp).type_0 = type_0;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_pasv(
    mut ftp: *mut ftpbuf_t,
    mut pasv: ::core::ffi::c_int,
) -> bool {
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ipbox: ipbox = ipbox {
        ia: [in_addr { s_addr: 0 }; 2],
    };
    let mut b: [::core::ffi::c_ulong; 6] = [0; 6];
    let mut n: socklen_t = 0;
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut sin: *mut sockaddr_in = ::core::ptr::null_mut::<sockaddr_in>();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if pasv != 0 && (*ftp).pasv == 2 as ::core::ffi::c_int {
        return true_0 != 0;
    }
    (*ftp).pasv = 0 as ::core::ffi::c_int;
    if pasv == 0 {
        return true_0 != 0;
    }
    n = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
    memset(
        &raw mut (*ftp).pasvaddr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        n as size_t,
    );
    sa = &raw mut (*ftp).pasvaddr as *mut sockaddr;
    if getpeername(
        (*ftp).fd as ::core::ffi::c_int,
        __SOCKADDR_ARG { __sockaddr__: sa },
        &raw mut n,
    ) < 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if (*sa).sa_family as ::core::ffi::c_int == AF_INET6 {
        let mut sin6: *mut sockaddr_in6 = sa as *mut sockaddr_in6;
        let mut endptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut delimiter: ::core::ffi::c_char = 0;
        if !ftp_putcmd(
            ftp,
            b"EPSV\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int as size_t,
        ) {
            return false_0 != 0;
        }
        if !ftp_getresp(ftp) {
            return false_0 != 0;
        }
        if (*ftp).resp == 229 as ::core::ffi::c_int {
            ptr = &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char;
            while php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int)
                && *ptr as ::core::ffi::c_int != '(' as i32
            {
                ptr = ptr.offset(1);
            }
            if *ptr == 0 {
                return false_0 != 0;
            }
            ptr = ptr.offset(1);
            delimiter = *ptr;
            n = 0 as socklen_t;
            while php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) && n < 3 as socklen_t {
                if *ptr as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                    n = n.wrapping_add(1);
                }
                ptr = ptr.offset(1);
            }
            (*sin6).sin6_port = __bswap_16(
                strtoul(ptr, &raw mut endptr, 10 as ::core::ffi::c_int) as __uint16_t,
            ) as in_port_t;
            if ptr == endptr
                || *endptr as ::core::ffi::c_int != delimiter as ::core::ffi::c_int
            {
                return false_0 != 0;
            }
            (*ftp).pasv = 2 as ::core::ffi::c_int;
            return true_0 != 0;
        }
    }
    if !ftp_putcmd(
        ftp,
        b"PASV\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int as size_t,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 227 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    ptr = &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char;
    while php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int)
        && *(*__ctype_b_loc())
            .offset(*ptr as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
    {
        ptr = ptr.offset(1);
    }
    n = sscanf(
        ptr,
        b"%lu,%lu,%lu,%lu,%lu,%lu\0" as *const u8 as *const ::core::ffi::c_char,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
        (&raw mut b as *mut ::core::ffi::c_ulong)
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_ulong,
    ) as socklen_t;
    if n != 6 as socklen_t {
        return false_0 != 0;
    }
    n = 0 as socklen_t;
    while n < 6 as socklen_t {
        ipbox.c[n as usize] = b[n as usize] as ::core::ffi::c_uchar;
        n = n.wrapping_add(1);
    }
    sin = sa as *mut sockaddr_in;
    if (*ftp).usepasvaddress != 0 {
        (*sin).sin_addr = ipbox.ia[0 as ::core::ffi::c_int as usize];
    }
    (*sin).sin_port = ipbox.s[2 as ::core::ffi::c_int as usize] as in_port_t;
    (*ftp).pasv = 2 as ::core::ffi::c_int;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_get(
    mut ftp: *mut ftpbuf_t,
    mut outstream: *mut php_stream,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut type_0: ftptype_t,
    mut resumepos: zend_long,
) -> bool {
    let mut current_block: u64;
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut rcvd: size_t = 0;
    let mut arg: [::core::ffi::c_char; 20] = [0; 20];
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    (*ftp).in_use = true_0 != 0;
    if ftp_type(ftp, type_0) {
        data = ftp_getdata(ftp);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            if php_zend_type_core::value_is_positive(resumepos) {
                let mut arg_len: ::core::ffi::c_int = ap_php_snprintf(
                    &raw mut arg as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    resumepos,
                );
                if arg_len < 0 as ::core::ffi::c_int {
                    current_block = 16617480458895163985;
                } else if !ftp_putcmd(
                    ftp,
                    b"REST\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut arg as *mut ::core::ffi::c_char,
                    arg_len as size_t,
                ) {
                    current_block = 16617480458895163985;
                } else if !ftp_getresp(ftp) || (*ftp).resp != 350 as ::core::ffi::c_int {
                    current_block = 16617480458895163985;
                } else {
                    current_block = 17860125682698302841;
                }
            } else {
                current_block = 17860125682698302841;
            }
            match current_block {
                16617480458895163985 => {}
                _ => {
                    if ftp_putcmd(
                        ftp,
                        b"RETR\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        path,
                        path_len,
                    ) {
                        if !(!ftp_getresp(ftp)
                            || (*ftp).resp != 150 as ::core::ffi::c_int
                                && (*ftp).resp != 125 as ::core::ffi::c_int)
                        {
                            data = data_accept(data, ftp);
                            if php_zend_type_core::ptr_is_present(data.is_null()) {
                                loop {
                                    rcvd = my_recv(
                                        ftp,
                                        (*data).fd,
                                        &raw mut (*data).buf as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                        FTP_BUFSIZE as size_t,
                                    ) as size_t;
                                    if !(rcvd != 0) {
                                        current_block = 2873832966593178012;
                                        break;
                                    }
                                    if rcvd == -(1 as ::core::ffi::c_int) as size_t {
                                        current_block = 16617480458895163985;
                                        break;
                                    }
                                    if type_0 as ::core::ffi::c_uint
                                        == FTPTYPE_ASCII as ::core::ffi::c_int
                                            as ::core::ffi::c_uint
                                    {
                                        let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                        let mut ptr: *mut ::core::ffi::c_char = &raw mut (*data).buf
                                            as *mut ::core::ffi::c_char;
                                        let mut e: *mut ::core::ffi::c_char = ptr
                                            .offset(rcvd as isize);
                                        while e > ptr
                                            && {
                                                s = memchr(
                                                    ptr as *const ::core::ffi::c_void,
                                                    '\r' as i32,
                                                    e.offset_from(ptr) as ::core::ffi::c_long as size_t,
                                                ) as *mut ::core::ffi::c_char;
                                                php_zend_type_core::ptr_is_present(s.is_null())
                                            }
                                        {
                                            _php_stream_write(
                                                outstream,
                                                ptr,
                                                s.offset_from(ptr) as ::core::ffi::c_long as size_t,
                                            );
                                            if s.offset(1 as ::core::ffi::c_int as isize) < e
                                                && *s.offset(1 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_int == '\n' as i32
                                            {
                                                s = s.offset(1);
                                                _php_stream_putc(outstream, '\n' as i32);
                                            }
                                            ptr = s.offset(1 as ::core::ffi::c_int as isize);
                                        }
                                        if ptr < e {
                                            _php_stream_write(
                                                outstream,
                                                ptr,
                                                e.offset_from(ptr) as ::core::ffi::c_long as size_t,
                                            );
                                        }
                                    } else if rcvd
                                        != _php_stream_write(
                                            outstream,
                                            &raw mut (*data).buf as *mut ::core::ffi::c_char,
                                            rcvd,
                                        ) as size_t
                                    {
                                        current_block = 16617480458895163985;
                                        break;
                                    }
                                }
                                match current_block {
                                    16617480458895163985 => {}
                                    _ => {
                                        data_close(ftp);
                                        if !(!ftp_getresp(ftp)
                                            || (*ftp).resp != 226 as ::core::ffi::c_int
                                                && (*ftp).resp != 250 as ::core::ffi::c_int)
                                        {
                                            (*ftp).in_use = false_0 != 0;
                                            return true_0 != 0;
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
    data_close(ftp);
    (*ftp).in_use = false_0 != 0;
    return false_0 != 0;
}
unsafe extern "C" fn ftp_send_stream_to_data_socket(
    mut ftp: *mut ftpbuf_t,
    mut data: *mut databuf_t,
    mut instream: *mut php_stream,
    mut type_0: ftptype_t,
    mut send_once_and_return: bool,
) -> zend_result {
    if type_0 as ::core::ffi::c_uint
        == FTPTYPE_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let flags_mask: uint32_t = (PHP_STREAM_FLAG_EOL_UNIX | PHP_STREAM_FLAG_DETECT_EOL
            | PHP_STREAM_FLAG_EOL_MAC) as uint32_t;
        let mut old_flags: uint32_t = (*instream).flags & flags_mask;
        (*instream).flags = (*instream).flags & !flags_mask
            | PHP_STREAM_FLAG_EOL_UNIX as uint32_t;
        let mut ptr: *mut ::core::ffi::c_char = &raw mut (*data).buf
            as *mut ::core::ffi::c_char;
        let mut end: *const ::core::ffi::c_char = (&raw mut (*data).buf
            as *mut ::core::ffi::c_char)
            .offset(FTP_BUFSIZE as isize);
        while !_php_stream_eof(instream) {
            let mut line_length: size_t = 0;
            if _php_stream_get_line(
                    instream,
                    ptr,
                    end.offset_from(ptr) as ::core::ffi::c_long as size_t,
                    &raw mut line_length,
                )
                .is_null()
            {
                break;
            }
            ptr = ptr.offset(line_length.wrapping_sub(1 as size_t) as isize);
            if *ptr as ::core::ffi::c_int == '\n' as i32 {
                *ptr = '\r' as i32 as ::core::ffi::c_char;
                ptr = ptr.offset(1);
                *ptr = '\n' as i32 as ::core::ffi::c_char;
            }
            ptr = ptr.offset(1);
            if !((end.offset_from(ptr) as ::core::ffi::c_long)
                < 2 as ::core::ffi::c_long)
            {
                continue;
            }
            let mut send_size: size_t = (FTP_BUFSIZE as ::core::ffi::c_long
                - end.offset_from(ptr) as ::core::ffi::c_long) as size_t;
            if (my_send(
                ftp,
                (*data).fd,
                &raw mut (*data).buf as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                send_size,
            ) as size_t != send_size) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                (*instream).flags = (*instream).flags & !flags_mask | old_flags;
                return FAILURE;
            }
            ptr = &raw mut (*data).buf as *mut ::core::ffi::c_char;
            if send_once_and_return {
                break;
            }
        }
        (*instream).flags = (*instream).flags & !flags_mask | old_flags;
        if (end.offset_from(ptr) as ::core::ffi::c_long)
            < FTP_BUFSIZE as ::core::ffi::c_long
        {
            let mut send_size_0: size_t = (FTP_BUFSIZE as ::core::ffi::c_long
                - end.offset_from(ptr) as ::core::ffi::c_long) as size_t;
            if (my_send(
                ftp,
                (*data).fd,
                &raw mut (*data).buf as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                send_size_0,
            ) as size_t != send_size_0) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
        }
    } else {
        while !_php_stream_eof(instream) {
            let mut size: ssize_t = _php_stream_read(
                instream,
                &raw mut (*data).buf as *mut ::core::ffi::c_char,
                4096 as size_t,
            );
            if php_zend_type_core::value_is_zero(size) {
                break;
            }
            if (php_zend_type_core::value_is_negative(size)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                return FAILURE;
            }
            if (my_send(
                ftp,
                (*data).fd,
                &raw mut (*data).buf as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
                size as size_t,
            ) as ssize_t != size) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return FAILURE;
            }
            if send_once_and_return {
                break;
            }
        }
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_put(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut instream: *mut php_stream,
    mut type_0: ftptype_t,
    mut startpos: zend_long,
) -> bool {
    let mut current_block: u64;
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut arg: [::core::ffi::c_char; 20] = [0; 20];
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    (*ftp).in_use = true_0 != 0;
    if ftp_type(ftp, type_0) {
        data = ftp_getdata(ftp);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            if php_zend_type_core::value_is_positive(startpos) {
                let mut arg_len: ::core::ffi::c_int = ap_php_snprintf(
                    &raw mut arg as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    startpos,
                );
                if arg_len < 0 as ::core::ffi::c_int {
                    current_block = 6852047282564843007;
                } else if !ftp_putcmd(
                    ftp,
                    b"REST\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut arg as *mut ::core::ffi::c_char,
                    arg_len as size_t,
                ) {
                    current_block = 6852047282564843007;
                } else if !ftp_getresp(ftp) || (*ftp).resp != 350 as ::core::ffi::c_int {
                    current_block = 6852047282564843007;
                } else {
                    current_block = 10048703153582371463;
                }
            } else {
                current_block = 10048703153582371463;
            }
            match current_block {
                6852047282564843007 => {}
                _ => {
                    if ftp_putcmd(
                        ftp,
                        b"STOR\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        path,
                        path_len,
                    ) {
                        if !(!ftp_getresp(ftp)
                            || (*ftp).resp != 150 as ::core::ffi::c_int
                                && (*ftp).resp != 125 as ::core::ffi::c_int)
                        {
                            data = data_accept(data, ftp);
                            if php_zend_type_core::ptr_is_present(data.is_null()) {
                                if !(ftp_send_stream_to_data_socket(
                                    ftp,
                                    data,
                                    instream,
                                    type_0,
                                    false_0 != 0,
                                ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                                {
                                    data_close(ftp);
                                    if !(!ftp_getresp(ftp)
                                        || (*ftp).resp != 226 as ::core::ffi::c_int
                                            && (*ftp).resp != 250 as ::core::ffi::c_int
                                            && (*ftp).resp != 200 as ::core::ffi::c_int)
                                    {
                                        (*ftp).in_use = false_0 != 0;
                                        return true_0 != 0;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    data_close(ftp);
    (*ftp).in_use = false_0 != 0;
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_append(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut instream: *mut php_stream,
    mut type_0: ftptype_t,
) -> bool {
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return false_0 != 0;
    }
    (*ftp).in_use = true_0 != 0;
    if ftp_type(ftp, type_0) {
        data = ftp_getdata(ftp);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            (*ftp).data = data;
            if ftp_putcmd(
                ftp,
                b"APPE\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                    .wrapping_sub(1 as size_t),
                path,
                path_len,
            ) {
                if !(!ftp_getresp(ftp)
                    || (*ftp).resp != 150 as ::core::ffi::c_int
                        && (*ftp).resp != 125 as ::core::ffi::c_int)
                {
                    data = data_accept(data, ftp);
                    if php_zend_type_core::ptr_is_present(data.is_null()) {
                        if !(ftp_send_stream_to_data_socket(
                            ftp,
                            data,
                            instream,
                            type_0,
                            false_0 != 0,
                        ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                        {
                            data_close(ftp);
                            if !(!ftp_getresp(ftp)
                                || (*ftp).resp != 226 as ::core::ffi::c_int
                                    && (*ftp).resp != 250 as ::core::ffi::c_int
                                    && (*ftp).resp != 200 as ::core::ffi::c_int)
                            {
                                (*ftp).in_use = false_0 != 0;
                                return true_0 != 0;
                            }
                        }
                    }
                }
            }
        }
    }
    data_close(ftp);
    (*ftp).in_use = false_0 != 0;
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_size(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> zend_long {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if !ftp_type(ftp, FTPTYPE_IMAGE) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if !ftp_putcmd(
        ftp,
        b"SIZE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        path,
        path_len,
    ) {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 213 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int) as zend_long;
    }
    return atoll(&raw mut (*ftp).inbuf as *mut ::core::ffi::c_char) as zend_long;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_mdtm(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> time_t {
    let mut stamp: time_t = 0;
    let mut gmt: *mut tm = ::core::ptr::null_mut::<tm>();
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
    let mut tm: tm = tm {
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
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    if !ftp_putcmd(
        ftp,
        b"MDTM\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        path,
        path_len,
    ) {
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 213 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    ptr = &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char;
    while php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int)
        && *(*__ctype_b_loc())
            .offset(*ptr as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
    {
        ptr = ptr.offset(1);
    }
    n = sscanf(
        ptr,
        b"%4d%2d%2d%2d%2d%2d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tm.tm_year,
        &raw mut tm.tm_mon,
        &raw mut tm.tm_mday,
        &raw mut tm.tm_hour,
        &raw mut tm.tm_min,
        &raw mut tm.tm_sec,
    );
    if n != 6 as ::core::ffi::c_int {
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    tm.tm_year -= 1900 as ::core::ffi::c_int;
    tm.tm_mon -= 1;
    tm.tm_isdst = -(1 as ::core::ffi::c_int);
    stamp = time(::core::ptr::null_mut::<time_t>());
    gmt = gmtime_r(&raw mut stamp, &raw mut tmbuf);
    if php_zend_type_core::ptr_is_absent(gmt.is_null()) {
        return -(1 as ::core::ffi::c_int) as time_t;
    }
    (*gmt).tm_isdst = -(1 as ::core::ffi::c_int);
    tm.tm_sec = (tm.tm_sec as time_t + (stamp - mktime(gmt))) as ::core::ffi::c_int;
    tm.tm_isdst = (*gmt).tm_isdst;
    stamp = mktime(&raw mut tm);
    return stamp;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_delete(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"DELE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        path,
        path_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 250 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_rename(
    mut ftp: *mut ftpbuf_t,
    mut src: *const ::core::ffi::c_char,
    src_len: size_t,
    mut dest: *const ::core::ffi::c_char,
    dest_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"RNFR\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        src,
        src_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 350 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"RNTO\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        dest,
        dest_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp != 250 as ::core::ffi::c_int {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_site(
    mut ftp: *mut ftpbuf_t,
    mut cmd: *const ::core::ffi::c_char,
    cmd_len: size_t,
) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    if !ftp_putcmd(
        ftp,
        b"SITE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        cmd,
        cmd_len,
    ) {
        return false_0 != 0;
    }
    if !ftp_getresp(ftp) || (*ftp).resp < 200 as ::core::ffi::c_int
        || (*ftp).resp >= 300 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn ftp_putcmd(
    mut ftp: *mut ftpbuf_t,
    mut cmd: *const ::core::ffi::c_char,
    cmd_len: size_t,
    mut args: *const ::core::ffi::c_char,
    args_len: size_t,
) -> bool {
    let mut size: ::core::ffi::c_int = 0;
    let mut data: [::core::ffi::c_char; 4096] = [0; 4096];
    if !strpbrk(cmd, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        return false_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(args.is_null())
        && php_zend_type_core::value_is_nonzero(*args.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
    {
        if cmd_len.wrapping_add(args_len).wrapping_add(4 as size_t)
            > FTP_BUFSIZE as size_t
        {
            return false_0 != 0;
        }
        if !strpbrk(args, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char).is_null()
        {
            return 0 as ::core::ffi::c_int != 0;
        }
        size = ap_php_slprintf(
            &raw mut data as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            b"%s %s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            cmd,
            args,
        );
    } else {
        if cmd_len.wrapping_add(3 as size_t) > FTP_BUFSIZE as size_t {
            return false_0 != 0;
        }
        size = ap_php_slprintf(
            &raw mut data as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            b"%s\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            cmd,
        );
    }
    (*ftp).inbuf[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    (*ftp).extra = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if my_send(
        ftp,
        (*ftp).fd,
        &raw mut data as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        size as size_t,
    ) != size
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn ftp_readline(mut ftp: *mut ftpbuf_t) -> bool {
    let mut size: ::core::ffi::c_long = 0;
    let mut rcvd: ::core::ffi::c_long = 0;
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut eol: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    size = FTP_BUFSIZE as ::core::ffi::c_long;
    rcvd = 0 as ::core::ffi::c_long;
    if php_zend_type_core::ptr_is_present((*ftp).extra.is_null()) {
        memmove(
            &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            (*ftp).extra as *const ::core::ffi::c_void,
            (*ftp).extralen as size_t,
        );
        rcvd = (*ftp).extralen as ::core::ffi::c_long;
    }
    data = &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char;
    loop {
        size -= rcvd;
        eol = data;
        while rcvd != 0 {
            if *eol as ::core::ffi::c_int == '\r' as i32 {
                *eol = 0 as ::core::ffi::c_char;
                (*ftp).extra = eol.offset(1 as ::core::ffi::c_int as isize);
                if rcvd > 1 as ::core::ffi::c_long
                    && *eol.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '\n' as i32
                {
                    (*ftp).extra = (*ftp).extra.offset(1);
                    rcvd -= 1;
                }
                rcvd -= 1;
                (*ftp).extralen = rcvd as ::core::ffi::c_int;
                if (*ftp).extralen == 0 as ::core::ffi::c_int {
                    (*ftp).extra = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                return true_0 != 0;
            } else if *eol as ::core::ffi::c_int == '\n' as i32 {
                *eol = 0 as ::core::ffi::c_char;
                (*ftp).extra = eol.offset(1 as ::core::ffi::c_int as isize);
                rcvd -= 1;
                (*ftp).extralen = rcvd as ::core::ffi::c_int;
                if (*ftp).extralen == 0 as ::core::ffi::c_int {
                    (*ftp).extra = ::core::ptr::null_mut::<::core::ffi::c_char>();
                }
                return true_0 != 0;
            }
            rcvd -= 1;
            eol = eol.offset(1);
        }
        data = eol;
        if size < 2 as ::core::ffi::c_long
            || {
                rcvd = my_recv(
                    ftp,
                    (*ftp).fd,
                    data as *mut ::core::ffi::c_void,
                    (size - 1 as ::core::ffi::c_long) as size_t,
                ) as ::core::ffi::c_long;
                rcvd < 1 as ::core::ffi::c_long
            }
        {
            *data = 0 as ::core::ffi::c_char;
            return false_0 != 0;
        }
        if !(size != 0) {
            break;
        }
    }
    *data = 0 as ::core::ffi::c_char;
    return false_0 != 0;
}
unsafe extern "C" fn ftp_getresp(mut ftp: *mut ftpbuf_t) -> bool {
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return false_0 != 0;
    }
    (*ftp).resp = 0 as ::core::ffi::c_int;
    loop {
        if !ftp_readline(ftp) {
            return false_0 != 0;
        }
        if *(*__ctype_b_loc())
            .offset(
                (*ftp).inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    (*ftp).inbuf[1 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(
                    (*ftp).inbuf[2 as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
            && (*ftp).inbuf[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == ' ' as i32
        {
            break;
        }
    }
    if *(*__ctype_b_loc())
        .offset(
            (*ftp).inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_uchar
                as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        == 0
        || *(*__ctype_b_loc())
            .offset(
                (*ftp).inbuf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
        || *(*__ctype_b_loc())
            .offset(
                (*ftp).inbuf[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uchar
                    as ::core::ffi::c_int as isize,
            ) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int == 0
    {
        return false_0 != 0;
    }
    (*ftp).resp = 100 as ::core::ffi::c_int
        * ((*ftp).inbuf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            - '0' as i32)
        + 10 as ::core::ffi::c_int
            * ((*ftp).inbuf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                - '0' as i32)
        + ((*ftp).inbuf[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            - '0' as i32);
    memmove(
        &raw mut (*ftp).inbuf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (&raw mut (*ftp).inbuf as *mut ::core::ffi::c_char)
            .offset(4 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        (FTP_BUFSIZE - 4 as ::core::ffi::c_int) as size_t,
    );
    if php_zend_type_core::ptr_is_present((*ftp).extra.is_null()) {
        (*ftp).extra = (*ftp).extra.offset(-(4 as ::core::ffi::c_int as isize));
    }
    return true_0 != 0;
}
unsafe extern "C" fn my_send_wrapper_with_restart(
    mut fd: php_socket_t,
    mut buf: *const ::core::ffi::c_void,
    mut size: size_t,
    mut flags: ::core::ffi::c_int,
) -> ssize_t {
    let mut n: ssize_t = 0;
    loop {
        n = send(fd as ::core::ffi::c_int, buf, size, flags);
        if !(n == -(1 as ::core::ffi::c_int) as ssize_t && *__errno_location() == EINTR)
        {
            break;
        }
    }
    return n;
}
unsafe extern "C" fn my_recv_wrapper_with_restart(
    mut fd: php_socket_t,
    mut buf: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut flags: ::core::ffi::c_int,
) -> ssize_t {
    let mut n: ssize_t = 0;
    loop {
        n = recv(fd as ::core::ffi::c_int, buf, size, flags);
        if !(n == -(1 as ::core::ffi::c_int) as ssize_t && *__errno_location() == EINTR)
        {
            break;
        }
    }
    return n;
}
unsafe extern "C" fn single_send(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
    mut buf: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> ::core::ffi::c_int {
    let mut err: ::core::ffi::c_int = 0;
    let mut retry: bool = 0 as ::core::ffi::c_int != 0;
    let mut handle: *mut SSL = ::core::ptr::null_mut::<SSL>();
    let mut fd: php_socket_t = 0;
    let mut sent: size_t = 0;
    if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int) && (*ftp).fd == s
        && php_zend_type_core::value_is_nonzero((*ftp).ssl_active as ::core::ffi::c_int)
    {
        handle = (*ftp).ssl_handle;
        fd = (*ftp).fd;
    } else if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int) && (*ftp).fd != s
        && php_zend_type_core::value_is_nonzero((*ftp).use_ssl_for_data as ::core::ffi::c_int)
        && (*(*ftp).data).ssl_active != 0
    {
        handle = (*(*ftp).data).ssl_handle;
        fd = (*(*ftp).data).fd;
    } else {
        return my_send_wrapper_with_restart(s, buf, size, 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    }
    loop {
        sent = SSL_write(handle, buf, size as ::core::ffi::c_int) as size_t;
        err = SSL_get_error(handle, sent as ::core::ffi::c_int);
        match err {
            SSL_ERROR_NONE => {
                retry = 0 as ::core::ffi::c_int != 0;
            }
            SSL_ERROR_ZERO_RETURN => {
                retry = 0 as ::core::ffi::c_int != 0;
                SSL_shutdown(handle);
            }
            SSL_ERROR_WANT_READ | SSL_ERROR_WANT_CONNECT => {
                let mut p: php_pollfd = pollfd {
                    fd: 0,
                    events: 0,
                    revents: 0,
                };
                let mut i: ::core::ffi::c_int = 0;
                p.fd = fd as ::core::ffi::c_int;
                p.events = POLLOUT as ::core::ffi::c_short;
                p.revents = 0 as ::core::ffi::c_short;
                i = poll(&raw mut p, 1 as nfds_t, 300 as ::core::ffi::c_int);
                retry = i > 0 as ::core::ffi::c_int;
            }
            _ => {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"SSL write failed\0" as *const u8 as *const ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
        }
        if !retry {
            break;
        }
    }
    return sent as ::core::ffi::c_int;
}
unsafe extern "C" fn my_poll(
    mut fd: php_socket_t,
    mut events: ::core::ffi::c_int,
    mut timeout: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut timeout_hr: zend_hrtime_t = (timeout as zend_hrtime_t)
        .wrapping_mul(1000000 as zend_hrtime_t);
    loop {
        let mut start_ns: zend_hrtime_t = zend_hrtime();
        n = php_pollfd_for_ms(
            fd,
            events,
            timeout_hr.wrapping_div(1000000 as zend_hrtime_t) as ::core::ffi::c_int,
        );
        if !(n == -(1 as ::core::ffi::c_int) && *__errno_location() == EINTR) {
            break;
        }
        let mut delta_ns: zend_hrtime_t = zend_hrtime().wrapping_sub(start_ns);
        if delta_ns > timeout_hr
            || (php_zend_type_core::value_is_zero(delta_ns)) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            *__errno_location() = ETIMEDOUT;
            break;
        } else {
            timeout_hr = timeout_hr.wrapping_sub(delta_ns);
        }
    }
    return n;
}
unsafe extern "C" fn my_send(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut size: zend_long = 0;
    let mut sent: zend_long = 0;
    let mut n: ::core::ffi::c_int = 0;
    size = len as zend_long;
    while size != 0 {
        n = my_poll(
            s,
            POLLOUT,
            ((*ftp).timeout_sec * 1000 as zend_long) as ::core::ffi::c_int,
        );
        if n < 1 as ::core::ffi::c_int {
            let mut buf_0: [::core::ffi::c_char; 256] = [0; 256];
            if n == 0 as ::core::ffi::c_int {
                *__errno_location() = ETIMEDOUT;
            }
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                php_socket_strerror(
                    *__errno_location() as ::core::ffi::c_long,
                    &raw mut buf_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                ),
            );
            return -(1 as ::core::ffi::c_int);
        }
        sent = single_send(ftp, s, buf, size as size_t) as zend_long;
        if sent == -(1 as ::core::ffi::c_int) as zend_long {
            return -(1 as ::core::ffi::c_int);
        }
        buf = (buf as *mut ::core::ffi::c_char).offset(sent as isize)
            as *mut ::core::ffi::c_void;
        size -= sent;
    }
    return len as ::core::ffi::c_int;
}
unsafe extern "C" fn my_recv(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
    mut buf: *mut ::core::ffi::c_void,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut nr_bytes: ::core::ffi::c_int = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut retry: bool = 0 as ::core::ffi::c_int != 0;
    let mut handle: *mut SSL = ::core::ptr::null_mut::<SSL>();
    let mut fd: php_socket_t = 0;
    n = my_poll(
        s,
        PHP_POLLREADABLE,
        ((*ftp).timeout_sec * 1000 as zend_long) as ::core::ffi::c_int,
    );
    if n < 1 as ::core::ffi::c_int {
        let mut buf_0: [::core::ffi::c_char; 256] = [0; 256];
        if n == 0 as ::core::ffi::c_int {
            *__errno_location() = ETIMEDOUT;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut buf_0 as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int) && (*ftp).fd == s
        && php_zend_type_core::value_is_nonzero((*ftp).ssl_active as ::core::ffi::c_int)
    {
        handle = (*ftp).ssl_handle;
        fd = (*ftp).fd;
    } else if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int) && (*ftp).fd != s
        && php_zend_type_core::value_is_nonzero((*ftp).use_ssl_for_data as ::core::ffi::c_int)
        && (*(*ftp).data).ssl_active != 0
    {
        handle = (*(*ftp).data).ssl_handle;
        fd = (*(*ftp).data).fd;
    }
    if php_zend_type_core::ptr_is_present(handle.is_null()) {
        loop {
            nr_bytes = SSL_read(handle, buf, len as ::core::ffi::c_int);
            err = SSL_get_error(handle, nr_bytes);
            match err {
                SSL_ERROR_NONE => {
                    retry = 0 as ::core::ffi::c_int != 0;
                }
                SSL_ERROR_ZERO_RETURN => {
                    retry = 0 as ::core::ffi::c_int != 0;
                    SSL_shutdown(handle);
                }
                SSL_ERROR_WANT_READ | SSL_ERROR_WANT_CONNECT => {
                    let mut p: php_pollfd = pollfd {
                        fd: 0,
                        events: 0,
                        revents: 0,
                    };
                    let mut i: ::core::ffi::c_int = 0;
                    p.fd = fd as ::core::ffi::c_int;
                    p.events = (POLLIN | POLLPRI) as ::core::ffi::c_short;
                    p.revents = 0 as ::core::ffi::c_short;
                    i = poll(&raw mut p, 1 as nfds_t, 300 as ::core::ffi::c_int);
                    retry = i > 0 as ::core::ffi::c_int;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"SSL read failed\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            if !retry {
                break;
            }
        }
    } else {
        nr_bytes = my_recv_wrapper_with_restart(s, buf, len, 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int;
    }
    return nr_bytes;
}
unsafe extern "C" fn data_available(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
    mut silent: bool,
) -> bool {
    let mut n: ::core::ffi::c_int = 0;
    n = my_poll(s, PHP_POLLREADABLE, 1000 as ::core::ffi::c_int);
    if n < 1 as ::core::ffi::c_int {
        let mut buf: [::core::ffi::c_char; 256] = [0; 256];
        if n == 0 as ::core::ffi::c_int {
            if silent {
                return false_0 != 0;
            }
            *__errno_location() = ETIMEDOUT;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn data_writeable(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
) -> bool {
    let mut n: ::core::ffi::c_int = 0;
    n = my_poll(s, POLLOUT, 1000 as ::core::ffi::c_int);
    if n < 1 as ::core::ffi::c_int {
        let mut buf: [::core::ffi::c_char; 256] = [0; 256];
        if n == 0 as ::core::ffi::c_int {
            *__errno_location() = ETIMEDOUT;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return false_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn my_accept(
    mut ftp: *mut ftpbuf_t,
    mut s: php_socket_t,
    mut addr: *mut sockaddr,
    mut addrlen: *mut socklen_t,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    n = my_poll(
        s,
        PHP_POLLREADABLE,
        ((*ftp).timeout_sec * 1000 as zend_long) as ::core::ffi::c_int,
    );
    if n < 1 as ::core::ffi::c_int {
        let mut buf: [::core::ffi::c_char; 256] = [0; 256];
        if n == 0 as ::core::ffi::c_int {
            *__errno_location() = ETIMEDOUT;
        }
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return -(1 as ::core::ffi::c_int);
    }
    return accept(
        s as ::core::ffi::c_int,
        __SOCKADDR_ARG {
            __sockaddr__: addr,
        },
        addrlen,
    );
}
unsafe extern "C" fn ftp_getdata(mut ftp: *mut ftpbuf_t) -> *mut databuf_t {
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut addr: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut sa: *mut sockaddr = ::core::ptr::null_mut::<sockaddr>();
    let mut size: socklen_t = 0;
    let mut ipbox: ipbox = ipbox {
        ia: [in_addr { s_addr: 0 }; 2],
    };
    let mut arg: [::core::ffi::c_char; 29] = [0; 29];
    let mut tv: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut arg_len: ::core::ffi::c_int = 0;
    if (*ftp).pasv != 0 && !ftp_pasv(ftp, 1 as ::core::ffi::c_int) {
        return ::core::ptr::null_mut::<databuf_t>();
    }
    data = _ecalloc(1 as size_t, ::core::mem::size_of::<databuf_t>() as size_t)
        as *mut databuf_t;
    (*data).listener = -(1 as ::core::ffi::c_int);
    (*data).fd = -(1 as ::core::ffi::c_int) as php_socket_t;
    (*data).type_0 = (*ftp).type_0;
    sa = &raw mut (*ftp).localaddr as *mut sockaddr;
    fd = socket(
        (*sa).sa_family as ::core::ffi::c_int,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if fd == SOCK_ERR {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"socket() failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
            *__errno_location(),
        );
    } else if (*ftp).pasv != 0 {
        (*ftp).pasv = 1 as ::core::ffi::c_int;
        size = php_sockaddr_size(&raw mut (*ftp).pasvaddr);
        tv.tv_sec = (*ftp).timeout_sec as __time_t;
        tv.tv_usec = 0 as __suseconds_t;
        if php_network_connect_socket(
            fd as php_socket_t,
            &raw mut (*ftp).pasvaddr as *mut sockaddr,
            size,
            0 as ::core::ffi::c_int,
            &raw mut tv,
            ::core::ptr::null_mut::<*mut zend_string>(),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ) == -(1 as ::core::ffi::c_int)
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"php_connect_nonb() failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else {
            (*data).fd = fd as php_socket_t;
            (*ftp).data = data;
            return data;
        }
    } else {
        php_any_addr(
            (*sa).sa_family as ::core::ffi::c_int,
            &raw mut addr,
            0 as ::core::ffi::c_ushort,
        );
        size = php_sockaddr_size(&raw mut addr);
        if bind(
            fd,
            __CONST_SOCKADDR_ARG {
                __sockaddr__: &raw mut addr as *mut sockaddr,
            },
            size,
        ) != 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"bind() failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else if getsockname(
            fd,
            __SOCKADDR_ARG {
                __sockaddr__: &raw mut addr as *mut sockaddr,
            },
            &raw mut size,
        ) != 0 as ::core::ffi::c_int
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"getsockname() failed: %s (%d)\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else if listen(fd, 5 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"listen() failed: %s (%d)\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
                *__errno_location(),
            );
        } else {
            (*data).listener = fd;
            if (*sa).sa_family as ::core::ffi::c_int == AF_INET6 {
                let mut eprtarg: [::core::ffi::c_char; 57] = [0; 57];
                let mut out: [::core::ffi::c_char; 46] = [0; 46];
                let mut eprtarg_len: ::core::ffi::c_int = 0;
                let mut r: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                r = inet_ntop(
                    AF_INET6,
                    &raw mut (*(sa as *mut sockaddr_in6)).sin6_addr
                        as *const ::core::ffi::c_void,
                    &raw mut out as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 46]>() as socklen_t,
                );
                eprtarg_len = ap_php_snprintf(
                    &raw mut eprtarg as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 57]>() as size_t,
                    b"|2|%s|%hu|\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut out as *mut ::core::ffi::c_char,
                    __bswap_16(
                        (*(&raw mut addr as *mut sockaddr_in6)).sin6_port as __uint16_t,
                    ) as ::core::ffi::c_int,
                );
                if !(eprtarg_len < 0 as ::core::ffi::c_int) {
                    if ftp_putcmd(
                        ftp,
                        b"EPRT\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut eprtarg as *mut ::core::ffi::c_char,
                        eprtarg_len as size_t,
                    ) {
                        if !(!ftp_getresp(ftp)
                            || (*ftp).resp != 200 as ::core::ffi::c_int)
                        {
                            (*ftp).data = data;
                            return data;
                        }
                    }
                }
            } else {
                ipbox.ia[0 as ::core::ffi::c_int as usize] = (*(sa as *mut sockaddr_in))
                    .sin_addr;
                ipbox.s[2 as ::core::ffi::c_int as usize] = (*(&raw mut addr
                    as *mut sockaddr_in))
                    .sin_port as ::core::ffi::c_ushort;
                arg_len = ap_php_snprintf(
                    &raw mut arg as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t,
                    b"%u,%u,%u,%u,%u,%u\0" as *const u8 as *const ::core::ffi::c_char,
                    ipbox.c[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                    ipbox.c[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                    ipbox.c[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                    ipbox.c[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                    ipbox.c[4 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                    ipbox.c[5 as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
                );
                if !(arg_len < 0 as ::core::ffi::c_int) {
                    if ftp_putcmd(
                        ftp,
                        b"PORT\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut arg as *mut ::core::ffi::c_char,
                        arg_len as size_t,
                    ) {
                        if !(!ftp_getresp(ftp)
                            || (*ftp).resp != 200 as ::core::ffi::c_int)
                        {
                            (*ftp).data = data;
                            return data;
                        }
                    }
                }
            }
        }
    }
    if fd != -(1 as ::core::ffi::c_int) {
        close(fd);
    }
    _efree(data as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<databuf_t>();
}
unsafe extern "C" fn data_accept(
    mut data: *mut databuf_t,
    mut ftp: *mut ftpbuf_t,
) -> *mut databuf_t {
    let mut addr: php_sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut size: socklen_t = 0;
    let mut ctx: *mut SSL_CTX = ::core::ptr::null_mut::<SSL_CTX>();
    let mut session: *mut SSL_SESSION = ::core::ptr::null_mut::<SSL_SESSION>();
    let mut err: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut retry: bool = false;
    if !((*data).fd != -(1 as ::core::ffi::c_int)) {
        size = ::core::mem::size_of::<php_sockaddr_storage>() as socklen_t;
        (*data).fd = my_accept(
            ftp,
            (*data).listener as php_socket_t,
            &raw mut addr as *mut sockaddr,
            &raw mut size,
        ) as php_socket_t;
        close((*data).listener);
        (*data).listener = -(1 as ::core::ffi::c_int);
        if (*data).fd == -(1 as ::core::ffi::c_int) {
            return ::core::ptr::null_mut::<databuf_t>();
        }
    }
    if php_zend_type_core::value_is_nonzero((*ftp).use_ssl as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*ftp).use_ssl_for_data as ::core::ffi::c_int)
    {
        ctx = SSL_get_SSL_CTX((*ftp).ssl_handle);
        if php_zend_type_core::ptr_is_absent(ctx.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"data_accept: failed to retrieve the existing SSL context\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<databuf_t>();
        }
        (*data).ssl_handle = SSL_new(ctx);
        if php_zend_type_core::ptr_is_absent((*data).ssl_handle.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"data_accept: failed to create the SSL handle\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut::<databuf_t>();
        }
        SSL_set_fd((*data).ssl_handle, (*data).fd as ::core::ffi::c_int);
        if (*ftp).old_ssl {
            SSL_copy_session_id((*data).ssl_handle, (*ftp).ssl_handle);
        }
        session = (*ftp).last_ssl_session;
        if php_zend_type_core::ptr_is_absent(session.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"data_accept: failed to retrieve the existing SSL session from the control connection. The server does not support TLS session resumption on the data connection, which is necessary to protect against session data stealing. PHP does not support such configuration.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            SSL_free((*data).ssl_handle);
            return ::core::ptr::null_mut::<databuf_t>();
        }
        SSL_set_ex_data(
            (*data).ssl_handle,
            0 as ::core::ffi::c_int,
            ftp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        res = SSL_set_session((*data).ssl_handle, session);
        if res == 0 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"data_accept: failed to set the existing SSL session\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            SSL_free((*data).ssl_handle);
            return ::core::ptr::null_mut::<databuf_t>();
        }
        loop {
            res = SSL_connect((*data).ssl_handle);
            err = SSL_get_error((*data).ssl_handle, res);
            match err {
                SSL_ERROR_NONE => {
                    retry = 0 as ::core::ffi::c_int != 0;
                }
                SSL_ERROR_ZERO_RETURN => {
                    retry = 0 as ::core::ffi::c_int != 0;
                    SSL_shutdown((*data).ssl_handle);
                }
                SSL_ERROR_WANT_READ | SSL_ERROR_WANT_WRITE => {
                    let mut p: php_pollfd = pollfd {
                        fd: 0,
                        events: 0,
                        revents: 0,
                    };
                    let mut i: ::core::ffi::c_int = 0;
                    p.fd = (*data).fd as ::core::ffi::c_int;
                    p.events = (if err == SSL_ERROR_WANT_READ {
                        POLLIN | POLLPRI
                    } else {
                        POLLOUT
                    }) as ::core::ffi::c_short;
                    p.revents = 0 as ::core::ffi::c_short;
                    i = poll(&raw mut p, 1 as nfds_t, 300 as ::core::ffi::c_int);
                    retry = i > 0 as ::core::ffi::c_int;
                }
                _ => {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"data_accept: SSL/TLS handshake failed\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    SSL_shutdown((*data).ssl_handle);
                    SSL_free((*data).ssl_handle);
                    return ::core::ptr::null_mut::<databuf_t>();
                }
            }
            if !retry {
                break;
            }
        }
        (*data).ssl_active = 1 as ::core::ffi::c_int;
    }
    return data;
}
unsafe extern "C" fn ftp_ssl_shutdown(
    mut ftp: *mut ftpbuf_t,
    mut fd: php_socket_t,
    mut ssl_handle: *mut SSL,
) {
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut done: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut err: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut sslerror: ::core::ffi::c_ulong = 0;
    err = SSL_shutdown(ssl_handle);
    if err < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"SSL_shutdown failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if err == 0 as ::core::ffi::c_int {
        done = 0 as ::core::ffi::c_int;
    }
    while done == 0 && php_zend_type_core::value_is_nonzero(data_available(ftp, fd, true_0 != 0) as ::core::ffi::c_int) {
        ERR_clear_error();
        nread = SSL_read(
            ssl_handle,
            &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
        );
        if nread <= 0 as ::core::ffi::c_int {
            err = SSL_get_error(ssl_handle, nread);
            match err {
                SSL_ERROR_NONE | SSL_ERROR_ZERO_RETURN => {
                    done = 1 as ::core::ffi::c_int;
                }
                SSL_ERROR_WANT_READ => {}
                SSL_ERROR_WANT_WRITE => {
                    done = 1 as ::core::ffi::c_int;
                }
                SSL_ERROR_SYSCALL => {
                    done = 1 as ::core::ffi::c_int;
                }
                _ => {
                    sslerror = ERR_get_error();
                    if sslerror != 0 {
                        ERR_error_string_n(
                            sslerror,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 256]>()
                                as size_t,
                        );
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"SSL_read on shutdown: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut buf as *mut ::core::ffi::c_char,
                        );
                    } else if *__errno_location() != 0 {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"SSL_read on shutdown: %s (%d)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            strerror(*__errno_location()),
                            *__errno_location(),
                        );
                    }
                    done = 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    SSL_free(ssl_handle);
}
unsafe extern "C" fn data_close(mut ftp: *mut ftpbuf_t) {
    let mut data: *mut databuf_t = (*ftp).data;
    if php_zend_type_core::ptr_is_absent(data.is_null()) {
        return;
    }
    if (*data).listener != -(1 as ::core::ffi::c_int) {
        if (*data).ssl_active != 0 {
            ftp_ssl_shutdown(ftp, (*data).listener as php_socket_t, (*data).ssl_handle);
            (*data).ssl_active = 0 as ::core::ffi::c_int;
        }
        close((*data).listener);
    }
    if (*data).fd != -(1 as ::core::ffi::c_int) {
        if (*data).ssl_active != 0 {
            ftp_ssl_shutdown(ftp, (*data).fd, (*data).ssl_handle);
            (*data).ssl_active = 0 as ::core::ffi::c_int;
        }
        close((*data).fd as ::core::ffi::c_int);
    }
    (*ftp).data = ::core::ptr::null_mut::<databuf_t>();
    _efree(data as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn ftp_genlist(
    mut ftp: *mut ftpbuf_t,
    mut cmd: *const ::core::ffi::c_char,
    cmd_len: size_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
) -> *mut *mut ::core::ffi::c_char {
    let mut current_block: u64;
    let mut tmpstream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ch: ::core::ffi::c_int = 0;
    let mut lastch: ::core::ffi::c_int = 0;
    let mut size: size_t = 0;
    let mut rcvd: size_t = 0;
    let mut lines: size_t = 0;
    let mut ret: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut entry: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    tmpstream = _php_stream_fopen_tmpfile(0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(tmpstream.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create temporary file.  Check permissions in temporary files directory.\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    if ftp_type(ftp, FTPTYPE_ASCII) {
        data = ftp_getdata(ftp);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            (*ftp).data = data;
            if ftp_putcmd(ftp, cmd, cmd_len, path, path_len) {
                if !(!ftp_getresp(ftp)
                    || (*ftp).resp != 150 as ::core::ffi::c_int
                        && (*ftp).resp != 125 as ::core::ffi::c_int
                        && (*ftp).resp != 226 as ::core::ffi::c_int)
                {
                    if (*ftp).resp == 226 as ::core::ffi::c_int {
                        data_close(ftp);
                        _php_stream_free(tmpstream, PHP_STREAM_FREE_CLOSE);
                        return _ecalloc(
                            1 as size_t,
                            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                        ) as *mut *mut ::core::ffi::c_char;
                    }
                    data = data_accept(data, ftp);
                    if php_zend_type_core::ptr_is_present(data.is_null()) {
                        size = 0 as size_t;
                        lines = 0 as size_t;
                        lastch = 0 as ::core::ffi::c_int;
                        loop {
                            rcvd = my_recv(
                                ftp,
                                (*data).fd,
                                &raw mut (*data).buf as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                FTP_BUFSIZE as size_t,
                            ) as size_t;
                            if !(rcvd != 0) {
                                current_block = 17281240262373992796;
                                break;
                            }
                            if rcvd == -(1 as ::core::ffi::c_int) as size_t
                                || rcvd
                                    > (-(1 as ::core::ffi::c_int) as size_t).wrapping_sub(size)
                            {
                                current_block = 2447404527623372917;
                                break;
                            }
                            _php_stream_write(
                                tmpstream,
                                &raw mut (*data).buf as *mut ::core::ffi::c_char,
                                rcvd,
                            );
                            size = size.wrapping_add(rcvd);
                            ptr = &raw mut (*data).buf as *mut ::core::ffi::c_char;
                            while rcvd != 0 {
                                if *ptr as ::core::ffi::c_int == '\n' as i32
                                    && lastch == '\r' as i32
                                {
                                    lines = lines.wrapping_add(1);
                                }
                                lastch = *ptr as ::core::ffi::c_int;
                                rcvd = rcvd.wrapping_sub(1);
                                ptr = ptr.offset(1);
                            }
                        }
                        match current_block {
                            2447404527623372917 => {}
                            _ => {
                                data_close(ftp);
                                _php_stream_seek(tmpstream, 0 as zend_off_t, SEEK_SET);
                                ret = _safe_emalloc(
                                    lines.wrapping_add(1 as size_t),
                                    ::core::mem::size_of::<*mut ::core::ffi::c_char>()
                                        as size_t,
                                    size,
                                ) as *mut *mut ::core::ffi::c_char;
                                entry = ret;
                                text = ret
                                    .offset(lines as isize)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char;
                                *entry = text;
                                lastch = 0 as ::core::ffi::c_int;
                                loop {
                                    ch = _php_stream_getc(tmpstream);
                                    if !(ch != EOF) {
                                        break;
                                    }
                                    if ch == '\n' as i32 && lastch == '\r' as i32 {
                                        *text.offset(-(1 as ::core::ffi::c_int as isize)) = 0
                                            as ::core::ffi::c_char;
                                        entry = entry.offset(1);
                                        *entry = text;
                                    } else {
                                        let fresh0 = text;
                                        text = text.offset(1);
                                        *fresh0 = ch as ::core::ffi::c_char;
                                    }
                                    lastch = ch;
                                }
                                *entry = ::core::ptr::null_mut::<::core::ffi::c_char>();
                                _php_stream_free(tmpstream, PHP_STREAM_FREE_CLOSE);
                                if !ftp_getresp(ftp)
                                    || (*ftp).resp != 226 as ::core::ffi::c_int
                                        && (*ftp).resp != 250 as ::core::ffi::c_int
                                {
                                    _efree(ret as *mut ::core::ffi::c_void);
                                    return ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
                                }
                                return ret;
                            }
                        }
                    }
                }
            }
        }
    }
    data_close(ftp);
    _php_stream_free(tmpstream, PHP_STREAM_FREE_CLOSE);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        _efree(ret as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ftp_nb_get(
    mut ftp: *mut ftpbuf_t,
    mut outstream: *mut php_stream,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut type_0: ftptype_t,
    mut resumepos: zend_long,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut arg: [::core::ffi::c_char; 20] = [0; 20];
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return PHP_FTP_FAILED;
    }
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return PHP_FTP_FAILED;
    }
    if php_zend_type_core::ptr_is_present((*ftp).data.is_null()) {
        data_close(ftp);
        if !ftp_getresp(ftp)
            || (*ftp).resp != 226 as ::core::ffi::c_int
                && (*ftp).resp != 250 as ::core::ffi::c_int
        {
            current_block = 7910638773188591540;
        } else {
            current_block = 8515828400728868193;
        }
    } else {
        current_block = 8515828400728868193;
    }
    match current_block {
        8515828400728868193 => {
            if ftp_type(ftp, type_0) {
                data = ftp_getdata(ftp);
                if php_zend_type_core::ptr_is_present(data.is_null()) {
                    if php_zend_type_core::value_is_positive(resumepos) {
                        let mut arg_len: ::core::ffi::c_int = ap_php_snprintf(
                            &raw mut arg as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 20]>()
                                as size_t,
                            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                            resumepos,
                        );
                        if arg_len < 0 as ::core::ffi::c_int {
                            current_block = 7910638773188591540;
                        } else if !ftp_putcmd(
                            ftp,
                            b"REST\0" as *const u8 as *const ::core::ffi::c_char,
                            (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                as size_t)
                                .wrapping_sub(1 as size_t),
                            &raw mut arg as *mut ::core::ffi::c_char,
                            arg_len as size_t,
                        ) {
                            current_block = 7910638773188591540;
                        } else if !ftp_getresp(ftp)
                            || (*ftp).resp != 350 as ::core::ffi::c_int
                        {
                            current_block = 7910638773188591540;
                        } else {
                            current_block = 15652330335145281839;
                        }
                    } else {
                        current_block = 15652330335145281839;
                    }
                    match current_block {
                        7910638773188591540 => {}
                        _ => {
                            if ftp_putcmd(
                                ftp,
                                b"RETR\0" as *const u8 as *const ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 5]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                                path,
                                path_len,
                            ) {
                                if !(!ftp_getresp(ftp)
                                    || (*ftp).resp != 150 as ::core::ffi::c_int
                                        && (*ftp).resp != 125 as ::core::ffi::c_int)
                                {
                                    data = data_accept(data, ftp);
                                    if php_zend_type_core::ptr_is_present(data.is_null()) {
                                        (*ftp).data = data;
                                        (*ftp).stream = outstream;
                                        (*ftp).lastch = 0 as ::core::ffi::c_char;
                                        (*ftp).nb = 1 as ::core::ffi::c_int != 0;
                                        return ftp_nb_continue_read(ftp);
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
    data_close(ftp);
    return PHP_FTP_FAILED;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_nb_continue_read(
    mut ftp: *mut ftpbuf_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut lastch: ::core::ffi::c_char = 0;
    let mut rcvd: size_t = 0;
    let mut type_0: ftptype_t = 0 as ftptype_t;
    data = (*ftp).data;
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return PHP_FTP_FAILED;
    }
    if !data_available(ftp, (*data).fd, false_0 != 0) {
        return PHP_FTP_MOREDATA;
    }
    (*ftp).in_use = true_0 != 0;
    type_0 = (*ftp).type_0;
    lastch = (*ftp).lastch;
    rcvd = my_recv(
        ftp,
        (*data).fd,
        &raw mut (*data).buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        FTP_BUFSIZE as size_t,
    ) as size_t;
    if rcvd != 0 {
        if !(rcvd == -(1 as ::core::ffi::c_int) as size_t) {
            if type_0 as ::core::ffi::c_uint
                == FTPTYPE_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                ptr = &raw mut (*data).buf as *mut ::core::ffi::c_char;
                while rcvd != 0 {
                    if lastch as ::core::ffi::c_int == '\r' as i32
                        && *ptr as ::core::ffi::c_int != '\n' as i32
                    {
                        _php_stream_putc((*ftp).stream, '\r' as i32);
                    }
                    if *ptr as ::core::ffi::c_int != '\r' as i32 {
                        _php_stream_putc((*ftp).stream, *ptr as ::core::ffi::c_int);
                    }
                    lastch = *ptr;
                    rcvd = rcvd.wrapping_sub(1);
                    ptr = ptr.offset(1);
                }
                current_block = 18317007320854588510;
            } else if rcvd
                != _php_stream_write(
                    (*ftp).stream,
                    &raw mut (*data).buf as *mut ::core::ffi::c_char,
                    rcvd,
                ) as size_t
            {
                current_block = 8268599059471627125;
            } else {
                current_block = 18317007320854588510;
            }
            match current_block {
                8268599059471627125 => {}
                _ => {
                    (*ftp).lastch = lastch;
                    (*ftp).in_use = false_0 != 0;
                    return PHP_FTP_MOREDATA;
                }
            }
        }
    } else {
        if type_0 as ::core::ffi::c_uint
            == FTPTYPE_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
            && lastch as ::core::ffi::c_int == '\r' as i32
        {
            _php_stream_putc((*ftp).stream, '\r' as i32);
        }
        data_close(ftp);
        if !(!ftp_getresp(ftp)
            || (*ftp).resp != 226 as ::core::ffi::c_int
                && (*ftp).resp != 250 as ::core::ffi::c_int)
        {
            (*ftp).nb = 0 as ::core::ffi::c_int != 0;
            (*ftp).in_use = false_0 != 0;
            return PHP_FTP_FINISHED;
        }
    }
    (*ftp).nb = 0 as ::core::ffi::c_int != 0;
    (*ftp).in_use = false_0 != 0;
    data_close(ftp);
    return PHP_FTP_FAILED;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_nb_put(
    mut ftp: *mut ftpbuf_t,
    mut path: *const ::core::ffi::c_char,
    path_len: size_t,
    mut instream: *mut php_stream,
    mut type_0: ftptype_t,
    mut startpos: zend_long,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut data: *mut databuf_t = ::core::ptr::null_mut::<databuf_t>();
    let mut arg: [::core::ffi::c_char; 20] = [0; 20];
    if php_zend_type_core::ptr_is_absent(ftp.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return PHP_FTP_FAILED;
    }
    if ftp_type(ftp, type_0) {
        data = ftp_getdata(ftp);
        if php_zend_type_core::ptr_is_present(data.is_null()) {
            if php_zend_type_core::value_is_positive(startpos) {
                let mut arg_len: ::core::ffi::c_int = ap_php_snprintf(
                    &raw mut arg as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    startpos,
                );
                if arg_len < 0 as ::core::ffi::c_int {
                    current_block = 1139168918866868400;
                } else if !ftp_putcmd(
                    ftp,
                    b"REST\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                        .wrapping_sub(1 as size_t),
                    &raw mut arg as *mut ::core::ffi::c_char,
                    arg_len as size_t,
                ) {
                    current_block = 1139168918866868400;
                } else if !ftp_getresp(ftp) || (*ftp).resp != 350 as ::core::ffi::c_int {
                    current_block = 1139168918866868400;
                } else {
                    current_block = 3512920355445576850;
                }
            } else {
                current_block = 3512920355445576850;
            }
            match current_block {
                1139168918866868400 => {}
                _ => {
                    if ftp_putcmd(
                        ftp,
                        b"STOR\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        path,
                        path_len,
                    ) {
                        if !(!ftp_getresp(ftp)
                            || (*ftp).resp != 150 as ::core::ffi::c_int
                                && (*ftp).resp != 125 as ::core::ffi::c_int)
                        {
                            data = data_accept(data, ftp);
                            if php_zend_type_core::ptr_is_present(data.is_null()) {
                                (*ftp).data = data;
                                (*ftp).stream = instream;
                                (*ftp).lastch = 0 as ::core::ffi::c_char;
                                (*ftp).nb = 1 as ::core::ffi::c_int != 0;
                                return ftp_nb_continue_write(ftp);
                            }
                        }
                    }
                }
            }
        }
    }
    data_close(ftp);
    return PHP_FTP_FAILED;
}
#[no_mangle]
pub unsafe extern "C" fn ftp_nb_continue_write(
    mut ftp: *mut ftpbuf_t,
) -> ::core::ffi::c_int {
    if (*ftp).in_use {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"FTP\\Connection is already in use\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return PHP_FTP_FAILED;
    }
    if !data_writeable(ftp, (*(*ftp).data).fd) {
        return PHP_FTP_MOREDATA;
    }
    (*ftp).in_use = true_0 != 0;
    if !(ftp_send_stream_to_data_socket(
        ftp,
        (*ftp).data,
        (*ftp).stream,
        (*ftp).type_0,
        true_0 != 0,
    ) as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
    {
        if !_php_stream_eof((*ftp).stream) {
            (*ftp).in_use = false_0 != 0;
            return PHP_FTP_MOREDATA;
        }
        data_close(ftp);
        if !(!ftp_getresp(ftp)
            || (*ftp).resp != 226 as ::core::ffi::c_int
                && (*ftp).resp != 250 as ::core::ffi::c_int)
        {
            (*ftp).nb = 0 as ::core::ffi::c_int != 0;
            (*ftp).in_use = false_0 != 0;
            return PHP_FTP_FINISHED;
        }
    }
    data_close(ftp);
    (*ftp).nb = 0 as ::core::ffi::c_int != 0;
    (*ftp).in_use = false_0 != 0;
    return PHP_FTP_FAILED;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ETIMEDOUT: ::core::ffi::c_int = 110 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
