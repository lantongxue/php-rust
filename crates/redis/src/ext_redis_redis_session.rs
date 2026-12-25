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
extern "C" {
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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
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
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn usleep(__useconds: __useconds_t) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    fn gethostname(
        __name: *mut ::core::ffi::c_char,
        __len: size_t,
    ) -> ::core::ffi::c_int;
    fn zend_string_concat2(
        str1: *const ::core::ffi::c_char,
        str1_len: size_t,
        str2: *const ::core::ffi::c_char,
        str2_len: size_t,
    ) -> *mut zend_string;
    static mut zend_empty_string: *mut zend_string;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
    fn redis_cmd_create(
        redis_sock: *mut RedisSock,
        kw: *const ::core::ffi::c_char,
        kwlen: size_t,
    ) -> *mut RedisCmd;
    fn redis_cmd_free_ex(cmd: *mut RedisCmd, free_ctx: ::core::ffi::c_int);
    fn redis_cmd_cat_zstr(cmd: *mut RedisCmd, str: *mut zend_string);
    fn redis_cmd_cat_str(
        cmd: *mut RedisCmd,
        str: *const ::core::ffi::c_char,
        len: size_t,
    );
    fn redis_cmd_cat_long(cmd: *mut RedisCmd, lval: zend_long);
    fn redis_cmd_str(cmd: *mut RedisCmd) -> *const ::core::ffi::c_char;
    fn redis_cmd_len(cmd: *mut RedisCmd) -> size_t;
    fn php_session_create_id(
        mod_data: *mut *mut ::core::ffi::c_void,
    ) -> *mut zend_string;
    fn php_session_valid_key(key: *const ::core::ffi::c_char) -> zend_result;
    fn redis_sock_read(
        redis_sock: *mut RedisSock,
        buf_len: *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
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
    fn redis_sock_server_open(redis_sock: *mut RedisSock) -> ::core::ffi::c_int;
    fn redis_sock_set_auth(
        redis_sock: *mut RedisSock,
        user: *mut zend_string,
        pass: *mut zend_string,
    );
    fn redis_sock_disconnect(
        redis_sock: *mut RedisSock,
        force: ::core::ffi::c_int,
        is_reset_mode: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn redis_sock_write(
        redis_sock: *mut RedisSock,
        cmd: *const ::core::ffi::c_char,
        sz: size_t,
    ) -> ::core::ffi::c_int;
    fn redis_free_socket(redis_sock: *mut RedisSock);
    fn redis_sock_clear_err(redis_sock: *mut RedisSock);
    fn redis_sock_set_context_zval(
        redis_sock: *mut RedisSock,
        zv: *const zval,
    ) -> ::core::ffi::c_int;
    fn redis_compress(
        redis_sock: *const RedisSock,
        dst: *mut *mut ::core::ffi::c_char,
        dstlen: *mut size_t,
        buf: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn redis_uncompress(
        redis_sock: *const RedisSock,
        dst: *mut *mut ::core::ffi::c_char,
        dstlen: *mut size_t,
        src: *const ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
    fn redis_hash_str_find_type(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        type_0: ::core::ffi::c_int,
    ) -> *mut zval;
    fn redis_conf_double(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        dval: *mut ::core::ffi::c_double,
    );
    fn redis_conf_bool(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        bval: *mut ::core::ffi::c_int,
    );
    fn redis_conf_long(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        lval: *mut zend_long,
    );
    fn redis_conf_int(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: ::core::ffi::c_int,
        ival: *mut ::core::ffi::c_int,
    );
    fn redis_conf_string(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        sval: *mut *mut zend_string,
    );
    fn redis_conf_auth(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        keylen: size_t,
        user: *mut *mut zend_string,
        pass: *mut *mut zend_string,
    );
    fn cluster_read_resp(
        c: *const redisCluster,
        status_strings: ::core::ffi::c_int,
    ) -> *mut clusterReply;
    fn cluster_free_reply(reply: *mut clusterReply, free_data: ::core::ffi::c_int);
    fn cluster_hash_key_zstr(key: *const zend_string) -> ::core::ffi::c_ushort;
    fn cluster_validate_args(
        timeout: ::core::ffi::c_double,
        read_timeout: ::core::ffi::c_double,
        seeds: *mut HashTable,
        nseeds: *mut uint32_t,
        errstr: *mut *const ::core::ffi::c_char,
    ) -> *mut *mut zend_string;
    fn free_seed_array(seeds: *mut *mut zend_string, nseeds: uint32_t);
    fn cluster_hash_seeds(
        seeds: *mut *mut zend_string,
        nseeds: uint32_t,
    ) -> *mut zend_string;
    fn cluster_send_command(
        c: *mut redisCluster,
        slot: ::core::ffi::c_short,
        cmd: *const ::core::ffi::c_char,
        cmd_len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_short;
    fn cluster_create(
        timeout: ::core::ffi::c_double,
        read_timeout: ::core::ffi::c_double,
        failover: ::core::ffi::c_int,
        persistent: ::core::ffi::c_int,
    ) -> *mut redisCluster;
    fn cluster_free(c: *mut redisCluster, free_ctx: ::core::ffi::c_int);
    fn cluster_init_seeds(
        c: *mut redisCluster,
        seeds: *const *mut zend_string,
        nseeds: uint32_t,
    );
    fn cluster_map_keyspace(c: *mut redisCluster) -> ::core::ffi::c_int;
    fn cluster_init_cache(c: *mut redisCluster, rcc: *const redisCachedCluster);
    fn cluster_cache_store(hash: *mut zend_string, nodes: *mut HashTable);
    fn cluster_cache_load(hash: *mut zend_string) -> *mut redisCachedCluster;
    static mut sapi_module: sapi_module_struct;
    fn php_url_free(theurl: *mut php_url);
    fn php_url_parse_ex(str: *const ::core::ffi::c_char, length: size_t) -> *mut php_url;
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
pub type __useconds_t = ::core::ffi::c_uint;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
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
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub a: size_t,
}
pub type zend_function_entry = _zend_function_entry;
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
    pub c2rust_unnamed: C2RustUnnamed_16,
    pub dtor: Option<RedisCmdCtxDtor>,
}
pub type RedisCmdCtxDtor = unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ps_module_struct {
    pub s_name: *const ::core::ffi::c_char,
    pub s_open: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            *const ::core::ffi::c_char,
        ) -> zend_result,
    >,
    pub s_close: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
    >,
    pub s_read: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_write: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
    pub s_destroy: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_gc: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            zend_long,
            *mut zend_long,
        ) -> zend_long,
    >,
    pub s_create_sid: Option<
        unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> *mut zend_string,
    >,
    pub s_validate_sid: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
        ) -> zend_result,
    >,
    pub s_update_timestamp: Option<
        unsafe extern "C" fn(
            *mut *mut ::core::ffi::c_void,
            *mut zend_string,
            *mut zend_string,
            zend_long,
        ) -> zend_result,
    >,
}
pub type ps_module = ps_module_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redis_pool {
    pub totalWeight: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
    pub head: *mut redis_pool_member,
    pub lock_status: redis_session_lock_status,
    pub lock_sock: *mut RedisSock,
    pub session_key_missing: zend_bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redis_session_lock_status {
    pub is_locked: zend_bool,
    pub session_key: *mut zend_string,
    pub lock_key: *mut zend_string,
    pub lock_secret: *mut zend_string,
}
pub type redis_pool_member = redis_pool_member_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redis_pool_member_ {
    pub redis_sock: *mut RedisSock,
    pub weight: ::core::ffi::c_int,
    pub next: *mut redis_pool_member_,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_url {
    pub scheme: *mut zend_string,
    pub user: *mut zend_string,
    pub pass: *mut zend_string,
    pub host: *mut zend_string,
    pub port: ::core::ffi::c_ushort,
    pub path: *mut zend_string,
    pub query: *mut zend_string,
    pub fragment: *mut zend_string,
}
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
pub const DEL_SUCCESS: releaseResult = 0;
pub type delResult = releaseResult;
pub type releaseResult = ::core::ffi::c_uint;
pub const DEL_NO_CMD: releaseResult = 2;
pub const DEL_FAILURE: releaseResult = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct evalCmd {
    pub kw: *const ::core::ffi::c_char,
    pub kw_len: size_t,
    pub str_0: *const ::core::ffi::c_char,
    pub len: size_t,
}
pub const LOCK_DEL_EVAL: lockDelCmd = 0;
pub const LOCK_DEL_DELIFEQ: lockDelCmd = 2;
pub const LOCK_DEL_DELEX: lockDelCmd = 1;
pub type lockDelCmd = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub pos: ::core::ffi::c_uint,
}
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
pub type CLUSTER_REDIR_TYPE = ::core::ffi::c_uint;
pub const REDIR_ASK: CLUSTER_REDIR_TYPE = 2;
pub const REDIR_MOVED: CLUSTER_REDIR_TYPE = 1;
pub const REDIR_NONE: CLUSTER_REDIR_TYPE = 0;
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
pub struct redisClusterNode {
    pub sock: *mut RedisSock,
    pub slot: ::core::ffi::c_short,
    pub slots: zend_llist,
    pub slave: ::core::ffi::c_ushort,
    pub slaves: *mut HashTable,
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
pub struct redisCachedMaster {
    pub host: redisCachedHost,
    pub slot: *mut redisSlotRange,
    pub slots: size_t,
    pub slave: *mut redisCachedHost,
    pub slaves: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisCachedHost {
    pub addr: *mut zend_string,
    pub port: ::core::ffi::c_ushort,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct redisSlotRange {
    pub low: ::core::ffi::c_ushort,
    pub high: ::core::ffi::c_ushort,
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
pub const SIZE_MAX: usize = usize::MAX;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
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
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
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
#[inline]
unsafe extern "C" fn php_random_bytes_silent(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    return php_random_bytes(bytes, size, php_zend_type_core::value_is_nonzero(false_0));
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
pub const REDIS_FAILOVER_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_FAILOVER_ERROR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REDIS_FAILOVER_DISTRIBUTE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_LZF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_ZSTD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const REDIS_COMPRESSION_LZ4: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn redis_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    return strncmp(s1, s2, n);
}
#[inline(always)]
unsafe extern "C" fn redis_strncasecmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    return strncasecmp(s1, s2, n);
}
#[inline]
unsafe extern "C" fn redis_cmd_free(mut cmd: *mut RedisCmd) {
    redis_cmd_free_ex(cmd, 0 as ::core::ffi::c_int);
}
pub const CLUSTER_SESSION_PREFIX: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<
        [u8; 26],
        [::core::ffi::c_char; 26],
    >(*b"PHPREDIS_CLUSTER_SESSION:\0")
};
static mut lua_cmd: [evalCmd; 2] = [evalCmd {
    kw: ::core::ptr::null::<::core::ffi::c_char>(),
    kw_len: 0,
    str_0: ::core::ptr::null::<::core::ffi::c_char>(),
    len: 0,
}; 2];
#[inline]
unsafe extern "C" fn is_redis_ok(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_bool {
    return len == 3 as size_t
        && memcmp(
            str as *const ::core::ffi::c_void,
            b"+OK\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            3 as size_t,
        ) == 0;
}
pub const NEGATIVE_LOCK_RESPONSE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut ps_mod_redis: ps_module = unsafe {
    ps_module_struct {
        s_name: b"redis\0" as *const u8 as *const ::core::ffi::c_char,
        s_open: Some(
            ps_open_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        ),
        s_close: Some(
            ps_close_redis
                as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
        ),
        s_read: Some(
            ps_read_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_write: Some(
            ps_write_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_destroy: Some(
            ps_delete_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_gc: Some(
            ps_gc_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    zend_long,
                    *mut zend_long,
                ) -> zend_long,
        ),
        s_create_sid: Some(
            ps_create_sid_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                ) -> *mut zend_string,
        ),
        s_validate_sid: Some(
            ps_validate_sid_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_update_timestamp: Some(
            ps_update_timestamp_redis
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
    }
};
#[no_mangle]
pub static mut ps_mod_redis_cluster: ps_module = unsafe {
    ps_module_struct {
        s_name: b"rediscluster\0" as *const u8 as *const ::core::ffi::c_char,
        s_open: Some(
            ps_open_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                ) -> zend_result,
        ),
        s_close: Some(
            ps_close_rediscluster
                as unsafe extern "C" fn(*mut *mut ::core::ffi::c_void) -> zend_result,
        ),
        s_read: Some(
            ps_read_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_write: Some(
            ps_write_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
        s_destroy: Some(
            ps_delete_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_gc: Some(
            ps_gc_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    zend_long,
                    *mut zend_long,
                ) -> zend_long,
        ),
        s_create_sid: Some(
            ps_create_sid_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                ) -> *mut zend_string,
        ),
        s_validate_sid: Some(
            ps_validate_sid_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                ) -> zend_result,
        ),
        s_update_timestamp: Some(
            ps_update_timestamp_rediscluster
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_void,
                    *mut zend_string,
                    *mut zend_string,
                    zend_long,
                ) -> zend_result,
        ),
    }
};
unsafe extern "C" fn redis_pool_add(
    mut pool: *mut redis_pool,
    mut redis_sock: *mut RedisSock,
    mut weight: ::core::ffi::c_int,
) {
    let mut rpm: *mut redis_pool_member = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<redis_pool_member>() as size_t,
    ) as *mut redis_pool_member;
    (*rpm).redis_sock = redis_sock;
    (*rpm).weight = weight;
    (*rpm).next = (*pool).head as *mut redis_pool_member_;
    (*pool).head = rpm;
    (*pool).totalWeight += weight;
}
#[no_mangle]
pub unsafe extern "C" fn redis_pool_free(mut pool: *mut redis_pool) {
    let mut rpm: *mut redis_pool_member = ::core::ptr::null_mut::<redis_pool_member>();
    let mut next: *mut redis_pool_member = ::core::ptr::null_mut::<redis_pool_member>();
    if php_zend_type_core::ptr_is_absent(pool.is_null()) {
        return;
    }
    rpm = (*pool).head;
    while php_zend_type_core::ptr_is_present(rpm.is_null()) {
        next = (*rpm).next as *mut redis_pool_member;
        redis_sock_disconnect(
            (*rpm).redis_sock,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        redis_free_socket((*rpm).redis_sock);
        _efree(rpm as *mut ::core::ffi::c_void);
        rpm = next;
    }
    if php_zend_type_core::ptr_is_present((*pool).lock_status.session_key.is_null()) {
        zend_string_release((*pool).lock_status.session_key as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*pool).lock_status.lock_secret.is_null()) {
        zend_string_release((*pool).lock_status.lock_secret as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present((*pool).lock_status.lock_key.is_null()) {
        zend_string_release((*pool).lock_status.lock_key as *mut zend_string);
    }
    _efree(pool as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn session_gc_maxlifetime() -> ::core::ffi::c_int {
    let mut value: zend_long = zend_ini_long(
        b"session.gc_maxlifetime\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if value > INT_MAX as zend_long {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"session.gc_maxlifetime overflows INT_MAX, truncating.\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return INT_MAX;
    } else if php_zend_type_core::value_is_nonpositive(value) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"session.gc_maxlifetime php_zend_type_core::value_is_nonpositive(is), defaulting to 1440 seconds\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 1440 as ::core::ffi::c_int;
    }
    return value as ::core::ffi::c_int;
}
unsafe extern "C" fn session_compression_type() -> ::core::ffi::c_int {
    let mut compression: *const ::core::ffi::c_char = zend_ini_string(
        b"redis.session.compression\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(compression.is_null()) || *compression as ::core::ffi::c_int == '\0' as i32
        || redis_strncasecmp(
            compression,
            b"none\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
    {
        return REDIS_COMPRESSION_NONE;
    }
    if redis_strncasecmp(
        compression,
        b"lzf\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        return REDIS_COMPRESSION_LZF;
    }
    if redis_strncasecmp(
        compression,
        b"zstd\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        return REDIS_COMPRESSION_ZSTD;
    }
    if redis_strncasecmp(
        compression,
        b"lz4\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        return REDIS_COMPRESSION_LZ4;
    }
    if strcasecmp(compression, b"lzf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(compression, b"zstd\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        || strcasecmp(compression, b"lz4\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"redis.session.compression: '%s' compression is not available. Rebuild phpredis with %s support.\0"
                as *const u8 as *const ::core::ffi::c_char,
            compression,
            compression,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"redis.session.compression: '%s' is invalid\0" as *const u8
                as *const ::core::ffi::c_char,
            compression,
        );
    }
    return REDIS_COMPRESSION_NONE;
}
unsafe extern "C" fn session_compress_data(
    mut redis_sock: *mut RedisSock,
    mut data: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut compressed_data: *mut *mut ::core::ffi::c_char,
    mut compressed_len: *mut size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*redis_sock).compression) {
        if redis_compress(redis_sock, compressed_data, compressed_len, data, len) != 0 {
            return 1 as ::core::ffi::c_int;
        }
    }
    *compressed_data = data;
    *compressed_len = len;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn session_uncompress_data(
    mut redis_sock: *mut RedisSock,
    mut data: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut decompressed_data: *mut *mut ::core::ffi::c_char,
    mut decompressed_len: *mut size_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero((*redis_sock).compression) {
        if redis_uncompress(redis_sock, decompressed_data, decompressed_len, data, len)
            != 0
        {
            return 1 as ::core::ffi::c_int;
        }
    }
    *decompressed_data = data;
    *decompressed_len = len;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn redis_simple_cmd(
    mut redis_sock: *mut RedisSock,
    mut cmd: *const ::core::ffi::c_char,
    mut cmdlen: ::core::ffi::c_int,
    mut reply: *mut *mut ::core::ffi::c_char,
    mut replylen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    *reply = ::core::ptr::null_mut::<::core::ffi::c_char>();
    *replylen = 0 as ::core::ffi::c_int;
    let mut len_written: ::core::ffi::c_int = redis_sock_write(
        redis_sock,
        cmd,
        cmdlen as size_t,
    );
    if len_written >= 0 as ::core::ffi::c_int {
        *reply = redis_sock_read(redis_sock, replylen);
    }
    return len_written;
}
#[inline]
unsafe extern "C" fn weighted_seed(mut key: *mut zend_string) -> ::core::ffi::c_uint {
    let mut u: C2RustUnnamed_17 = C2RustUnnamed_17 { pos: 0 };
    if ((*key).len >= ::core::mem::size_of::<::core::ffi::c_uint>() as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        memcpy(
            &raw mut u.pos as *mut ::core::ffi::c_void,
            &raw mut (*key).val as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        );
        return u.pos;
    }
    u.pos = 0 as ::core::ffi::c_uint;
    memcpy(
        &raw mut u.pos as *mut ::core::ffi::c_void,
        &raw mut (*key).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*key).len,
    );
    return u.pos;
}
#[no_mangle]
pub unsafe extern "C" fn redis_pool_get_sock(
    mut pool: *mut redis_pool,
    mut key: *mut zend_string,
) -> *mut redis_pool_member {
    let mut rpm: *mut redis_pool_member = ::core::ptr::null_mut::<redis_pool_member>();
    let mut pos: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    pos = weighted_seed(key)
        .wrapping_rem(
            (if php_zend_type_core::value_is_nonzero((*pool).totalWeight) {
                (*pool).totalWeight
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        );
    rpm = (*pool).head;
    i = 0 as ::core::ffi::c_uint;
    while i < (*pool).totalWeight as ::core::ffi::c_uint {
        if pos >= i && pos < i.wrapping_add((*rpm).weight as ::core::ffi::c_uint) {
            if redis_sock_server_open((*rpm).redis_sock) == 0 as ::core::ffi::c_int {
                return rpm;
            }
        }
        i = i.wrapping_add((*rpm).weight as ::core::ffi::c_uint);
        rpm = (*rpm).next as *mut redis_pool_member;
    }
    return ::core::ptr::null_mut::<redis_pool_member>();
}
unsafe extern "C" fn set_session_lock_key(
    mut redis_sock: *mut RedisSock,
    mut cmd: *const ::core::ffi::c_char,
    mut cmd_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut sent_len: ::core::ffi::c_int = 0;
    let mut reply_len: ::core::ffi::c_int = 0;
    sent_len = redis_simple_cmd(
        redis_sock,
        cmd,
        cmd_len,
        &raw mut reply,
        &raw mut reply_len,
    );
    if php_zend_type_core::ptr_is_present(reply.is_null()) {
        if is_redis_ok(reply, reply_len as size_t) {
            _efree(reply as *mut ::core::ffi::c_void);
            return SUCCESS as ::core::ffi::c_int;
        }
        _efree(reply as *mut ::core::ffi::c_void);
    }
    return if sent_len >= 0 as ::core::ffi::c_int {
        NEGATIVE_LOCK_RESPONSE
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
unsafe extern "C" fn generate_lock_key(mut status: *mut redis_session_lock_status) {
    static mut suffix: [::core::ffi::c_char; 6] = unsafe {
        ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"_LOCK\0")
    };
    if php_zend_type_core::ptr_is_present((*status).lock_key.is_null()) {
        zend_string_release((*status).lock_key as *mut zend_string);
    }
    (*status).lock_key = redis_string_concat2(
        &raw mut (*(*status).session_key).val as *mut ::core::ffi::c_char,
        (*(*status).session_key).len,
        &raw const suffix as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
}
unsafe extern "C" fn generate_lock_secret(mut status: *mut redis_session_lock_status) {
    let mut buf: [::core::ffi::c_uchar; 16] = [0; 16];
    let mut hostname: [::core::ffi::c_char; 64] = [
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
    ];
    if php_zend_type_core::ptr_is_present((*status).lock_secret.is_null()) {
        zend_string_release((*status).lock_secret as *mut zend_string);
    }
    if php_random_bytes_silent(
        &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
    ) as ::core::ffi::c_int == SUCCESS as ::core::ffi::c_int
    {
        let mut s: *mut zend_string = zend_string_alloc(
            (::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t)
                .wrapping_mul(2 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        php_hash_bin2hex(
            &raw mut (*s).val as *mut ::core::ffi::c_char,
            &raw mut buf as *mut ::core::ffi::c_uchar,
            ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as size_t,
        );
        *(&raw mut (*s).val as *mut ::core::ffi::c_char)
            .offset(
                (::core::mem::size_of::<[::core::ffi::c_uchar; 16]>() as usize)
                    .wrapping_mul(2 as usize) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
        (*status).lock_secret = s;
        return;
    }
    gethostname(&raw mut hostname as *mut ::core::ffi::c_char, HOST_NAME_MAX as size_t);
    (*status).lock_secret = zend_strpprintf(
        0 as size_t,
        b"%s|%ld\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut hostname as *mut ::core::ffi::c_char,
        getpid() as ::core::ffi::c_long,
    );
}
unsafe extern "C" fn lock_acquire(
    mut pool: *mut redis_pool,
    mut redis_sock: *mut RedisSock,
) -> ::core::ffi::c_int {
    let mut lock_status: *mut redis_session_lock_status = &raw mut (*pool).lock_status;
    let mut wait_time: zend_long = 0;
    let mut expiry: zend_long = 0;
    let mut retries: zend_long = 0;
    let mut attempt: zend_long = 0 as zend_long;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut result: ::core::ffi::c_int = 0;
    if php_zend_type_core::value_is_nonzero((*lock_status).is_locked as ::core::ffi::c_int)
        || zend_ini_long(
            b"redis.session.locking_enabled\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) == 0
    {
        return SUCCESS as ::core::ffi::c_int;
    }
    wait_time = zend_ini_long(
        b"redis.session.lock_wait_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_zero(wait_time) {
        wait_time = 20000 as zend_long;
    }
    retries = zend_ini_long(
        b"redis.session.lock_retries\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_zero(retries) {
        retries = 100 as zend_long;
    } else if retries < -(1 as ::core::ffi::c_int) as zend_long {
        return FAILURE as ::core::ffi::c_int
    }
    expiry = zend_ini_long(
        b"redis.session.lock_expire\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::value_is_zero(expiry) {
        expiry = zend_ini_long(
            b"max_execution_time\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        );
    }
    generate_lock_key(lock_status);
    generate_lock_secret(lock_status);
    cmd = redis_cmd_create(
        redis_sock,
        b"SET\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, (*lock_status).lock_key);
    redis_cmd_cat_zstr(cmd, (*lock_status).lock_secret);
    redis_cmd_cat_str(
        cmd,
        b"NX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    if php_zend_type_core::value_is_positive(expiry) {
        redis_cmd_cat_str(
            cmd,
            b"PX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_long(cmd, expiry * 1000 as zend_long);
    }
    loop {
        result = set_session_lock_key(
            redis_sock,
            redis_cmd_str(cmd),
            redis_cmd_len(cmd) as ::core::ffi::c_int,
        );
        if result == SUCCESS as ::core::ffi::c_int {
            (*lock_status).is_locked = 1 as ::core::ffi::c_int != 0;
            (*pool).lock_sock = redis_sock;
            break;
        } else {
            if result == FAILURE as ::core::ffi::c_int {
                break;
            }
            if php_zend_type_core::value_is_nonnegative(retries)
                && {
                    let fresh0 = attempt;
                    attempt = attempt + 1;
                    fresh0 >= retries
                }
            {
                break;
            }
            usleep(wait_time as __useconds_t);
        }
    }
    redis_cmd_free(cmd);
    return if php_zend_type_core::value_is_nonzero((*lock_status).is_locked as ::core::ffi::c_int) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    };
}
#[inline(always)]
unsafe extern "C" fn is_lock_secret(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut secret: *mut zend_string,
) -> zend_bool {
    return len == (*secret).len
        && redis_strncmp(str, &raw mut (*secret).val as *mut ::core::ffi::c_char, len)
            == 0;
}
unsafe extern "C" fn write_allowed(
    mut redis_sock: *mut RedisSock,
    mut lock_status: *mut redis_session_lock_status,
) -> ::core::ffi::c_int {
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    if zend_ini_long(
        b"redis.session.locking_enabled\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) == 0
    {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_nonzero((*lock_status).is_locked as ::core::ffi::c_int)
        && zend_ini_long(
            b"redis.session.lock_expire\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) != 0 as zend_long
    {
        let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut replylen: ::core::ffi::c_int = 0;
        cmd = redis_cmd_create(
            redis_sock,
            b"GET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, (*lock_status).lock_key);
        redis_simple_cmd(
            redis_sock,
            redis_cmd_str(cmd),
            redis_cmd_len(cmd) as ::core::ffi::c_int,
            &raw mut reply,
            &raw mut replylen,
        );
        redis_cmd_free(cmd);
        if php_zend_type_core::ptr_is_absent(reply.is_null()) {
            (*lock_status).is_locked = 0 as ::core::ffi::c_int != 0;
        } else {
            (*lock_status).is_locked = is_lock_secret(
                reply,
                replylen as size_t,
                (*lock_status).lock_secret,
            );
            _efree(reply as *mut ::core::ffi::c_void);
        }
        if !(*lock_status).is_locked {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Session lock expired\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return (*lock_status).is_locked as ::core::ffi::c_int;
}
unsafe extern "C" fn get_del_result(
    mut redis_sock: *mut RedisSock,
    mut reply: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> delResult {
    let mut nocmd: zend_bool = 0 as ::core::ffi::c_int != 0;
    if php_zend_type_core::ptr_is_absent(reply.is_null()) {
        if php_zend_type_core::ptr_is_present((*redis_sock).err.is_null()) {
            nocmd = zend_string_starts_with_cstr(
                (*redis_sock).err,
                b"ERR unknown command\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) as zend_bool;
        }
        return (if php_zend_type_core::value_is_nonzero(nocmd as ::core::ffi::c_int) {
            DEL_NO_CMD as ::core::ffi::c_int
        } else {
            DEL_FAILURE as ::core::ffi::c_int
        }) as delResult;
    } else if len == 2 as ::core::ffi::c_int
        && *reply.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
        && (*reply.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
            || *reply.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '1' as i32)
    {
        return DEL_SUCCESS
    } else {
        return DEL_FAILURE
    };
}
unsafe extern "C" fn lock_release_delex(
    mut redis_sock: *mut RedisSock,
    mut status: *mut redis_session_lock_status,
) -> delResult {
    let mut result: delResult = DEL_SUCCESS;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    cmd = redis_cmd_create(
        redis_sock,
        b"DELEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, (*status).lock_key);
    redis_cmd_cat_str(
        cmd,
        b"IFEQ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, (*status).lock_secret);
    redis_simple_cmd(
        redis_sock,
        redis_cmd_str(cmd),
        redis_cmd_len(cmd) as ::core::ffi::c_int,
        &raw mut reply,
        &raw mut len,
    );
    result = get_del_result(redis_sock, reply, len);
    if php_zend_type_core::ptr_is_present(reply.is_null()) {
        _efree(reply as *mut ::core::ffi::c_void);
    }
    redis_cmd_free(cmd);
    return result;
}
unsafe extern "C" fn lock_release_delifeq(
    mut redis_sock: *mut RedisSock,
    mut status: *mut redis_session_lock_status,
) -> delResult {
    let mut result: delResult = DEL_SUCCESS;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut len: ::core::ffi::c_int = 0;
    cmd = redis_cmd_create(
        redis_sock,
        b"DELIFEQ\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, (*status).lock_key);
    redis_cmd_cat_zstr(cmd, (*status).lock_secret);
    redis_simple_cmd(
        redis_sock,
        redis_cmd_str(cmd),
        redis_cmd_len(cmd) as ::core::ffi::c_int,
        &raw mut reply,
        &raw mut len,
    );
    result = get_del_result(redis_sock, reply, len);
    if php_zend_type_core::ptr_is_present(reply.is_null()) {
        _efree(reply as *mut ::core::ffi::c_void);
    }
    redis_cmd_free(cmd);
    return result;
}
unsafe extern "C" fn lock_release_lua(
    mut redis_sock: *mut RedisSock,
    mut status: *mut redis_session_lock_status,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut replylen: ::core::ffi::c_int = 0;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut reply: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    i = 0 as ::core::ffi::c_int;
    while php_zend_type_core::value_is_nonzero((*status).is_locked as ::core::ffi::c_int)
        && (i as usize)
            < (::core::mem::size_of::<[evalCmd; 2]>() as usize)
                .wrapping_div(::core::mem::size_of::<evalCmd>() as usize)
    {
        cmd = redis_cmd_create(
            redis_sock,
            lua_cmd[i as usize].kw,
            lua_cmd[i as usize].kw_len,
        );
        redis_cmd_cat_str(cmd, lua_cmd[i as usize].str_0, lua_cmd[i as usize].len);
        redis_cmd_cat_long(cmd, 1 as zend_long);
        redis_cmd_cat_zstr(cmd, (*status).lock_key);
        redis_cmd_cat_zstr(cmd, (*status).lock_secret);
        redis_simple_cmd(
            redis_sock,
            redis_cmd_str(cmd),
            redis_cmd_len(cmd) as ::core::ffi::c_int,
            &raw mut reply,
            &raw mut replylen,
        );
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            (*status).is_locked = 0 as ::core::ffi::c_int != 0;
            _efree(reply as *mut ::core::ffi::c_void);
        }
        redis_cmd_free(cmd);
        i += 1;
    }
    if (*status).is_locked {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to release session lock\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn lock_release_cmd() -> lockDelCmd {
    let mut cmd: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    cmd = zend_ini_string(
        b"redis.session.lock_release_cmd\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(cmd.is_null()) {
        return LOCK_DEL_EVAL
    } else if strcasecmp(cmd, b"DELEX\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        return LOCK_DEL_DELEX
    } else if strcasecmp(cmd, b"DELIFEQ\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        return LOCK_DEL_DELIFEQ
    }
    return LOCK_DEL_EVAL;
}
unsafe extern "C" fn lock_release(
    mut redis_sock: *mut RedisSock,
    mut status: *mut redis_session_lock_status,
) {
    let mut res: delResult = DEL_NO_CMD;
    if !(*status).is_locked || php_zend_type_core::ptr_is_absent((*status).lock_key.is_null()) {
        return;
    }
    redis_sock_clear_err(redis_sock);
    match lock_release_cmd() as ::core::ffi::c_uint {
        1 => {
            res = lock_release_delex(redis_sock, status);
        }
        2 => {
            res = lock_release_delifeq(redis_sock, status);
        }
        0 | _ => {}
    }
    if res as ::core::ffi::c_uint
        == DEL_NO_CMD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        redis_sock_clear_err(redis_sock);
        lock_release_lua(redis_sock, status);
    } else if res as ::core::ffi::c_uint
        == DEL_SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*status).is_locked = 0 as ::core::ffi::c_int != 0;
    } else if php_zend_type_core::ptr_is_present((*redis_sock).err.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to release session lock: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*redis_sock).err).val as *mut ::core::ffi::c_char,
        );
        redis_sock_clear_err(redis_sock);
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to release session lock\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ps_open_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut save_path: *const ::core::ffi::c_char,
    mut session_name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut current_block: u64;
    let mut url: *mut php_url = ::core::ptr::null_mut::<php_url>();
    let mut params: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut context: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut path_len: ::core::ffi::c_int = 0;
    let mut save_path_str: *const ::core::ffi::c_char = save_path;
    let mut save_path_len: size_t = strlen(save_path);
    let mut pool: *mut redis_pool = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<redis_pool>() as size_t,
    ) as *mut redis_pool;
    i = 0 as ::core::ffi::c_int;
    path_len = save_path_len as ::core::ffi::c_int;
    loop {
        if !(i < path_len) {
            current_block = 2522825242109451841;
            break;
        }
        while i < path_len
            && (*(*__ctype_b_loc())
                .offset(*save_path_str.offset(i as isize) as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
                || *save_path_str.offset(i as isize) as ::core::ffi::c_int == ',' as i32)
        {
            i += 1;
        }
        j = i;
        while j < path_len
            && *(*__ctype_b_loc())
                .offset(*save_path_str.offset(j as isize) as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int == 0
            && *save_path_str.offset(j as isize) as ::core::ffi::c_int != ',' as i32
        {
            j += 1;
        }
        if i < j {
            let mut weight: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            let mut timeout: ::core::ffi::c_double = 86400.0f64;
            let mut read_timeout: ::core::ffi::c_double = 0.0f64;
            let mut persistent: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut db: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            let mut retry_interval: zend_long = 0 as zend_long;
            let mut persistent_id: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut prefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if redis_strncmp(
                save_path_str.offset(i as isize),
                b"unix:\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
            {
                let mut len: ::core::ffi::c_int = j - i;
                let mut path: *mut ::core::ffi::c_char = _estrndup(
                    save_path_str.offset(i as isize),
                    len as size_t,
                );
                memcpy(
                    path as *mut ::core::ffi::c_void,
                    b"file:\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                url = php_url_parse_ex(path, len as size_t);
                _efree(path as *mut ::core::ffi::c_void);
            } else {
                url = php_url_parse_ex(
                    save_path_str.offset(i as isize),
                    (j - i) as size_t,
                );
            }
            if php_zend_type_core::ptr_is_absent(url.is_null()) {
                let mut path_0: *mut ::core::ffi::c_char = _estrndup(
                    save_path_str.offset(i as isize),
                    (j - i) as size_t,
                );
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Failed to parse session.save_path (error at offset %d, url was '%s')\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    i,
                    path_0,
                );
                _efree(path_0 as *mut ::core::ffi::c_void);
                current_block = 16996733033580453885;
                break;
            } else {
                context.u1.type_info = IS_NULL as uint32_t;
                if php_zend_type_core::ptr_is_present((*url).query.is_null()) {
                    let mut ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
                    let mut query: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut __arr: *mut zend_array = if 0 != 0 {
                        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
                            _zend_new_array_0() as *mut zend_array
                        } else {
                            _zend_new_array(0 as uint32_t) as *mut zend_array
                        }
                    } else {
                        _zend_new_array(0 as uint32_t) as *mut zend_array
                    };
                    let mut __z: *mut zval = &raw mut params;
                    (*__z).value.arr = __arr as *mut zend_array;
                    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
                    if php_zend_type_core::ptr_is_present((*url).fragment.is_null()) {
                        zend_spprintf(
                            &raw mut query,
                            0 as size_t,
                            b"%s#%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*(*url).query).val as *mut ::core::ffi::c_char,
                            &raw mut (*(*url).fragment).val as *mut ::core::ffi::c_char,
                        );
                    } else {
                        query = _estrdup(
                            &raw mut (*(*url).query).val as *mut ::core::ffi::c_char,
                        );
                    }
                    sapi_module
                        .treat_data
                        .expect(
                            "non-null function pointer",
                        )(PARSE_STRING, query, &raw mut params);
                    ht = params.value.arr as *mut HashTable;
                    redis_conf_int(
                        ht,
                        b"weight\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut weight,
                    );
                    redis_conf_bool(
                        ht,
                        b"persistent\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut persistent,
                    );
                    redis_conf_int(
                        ht,
                        b"database\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut db,
                    );
                    redis_conf_double(
                        ht,
                        b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut timeout,
                    );
                    redis_conf_double(
                        ht,
                        b"read_timeout\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut read_timeout,
                    );
                    redis_conf_long(
                        ht,
                        b"retry_interval\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        &raw mut retry_interval,
                    );
                    redis_conf_string(
                        ht,
                        b"persistent_id\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut persistent_id,
                    );
                    redis_conf_string(
                        ht,
                        b"prefix\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut prefix,
                    );
                    redis_conf_auth(
                        ht,
                        b"auth\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        &raw mut user,
                        &raw mut pass,
                    );
                    zv = redis_hash_str_find_type(
                        ht,
                        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
                        7 as ::core::ffi::c_int,
                    );
                    if php_zend_type_core::ptr_is_present(zv.is_null()) {
                        let mut __z_0: *mut zval = &raw mut context;
                        let mut __zv: *mut zval = zv;
                        if !(zval_get_type(__zv) as ::core::ffi::c_int
                            == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
                            as ::core::ffi::c_long != 0
                        {
                            if 1 as ::core::ffi::c_int != 0
                                && 0 as ::core::ffi::c_int == 0
                            {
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
                                let mut _gc_0: *mut zend_refcounted = (*_z2_0)
                                    .value
                                    .counted;
                                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                                (*_z1_0).value.counted = _gc_0;
                                (*_z1_0).u1.type_info = _t_0;
                            }
                        } else {
                            let mut _z1_1: *mut zval = __z_0;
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
                    zval_ptr_dtor_nogc(&raw mut params);
                }
                if php_zend_type_core::ptr_is_absent((*url).path.is_null()) && php_zend_type_core::ptr_is_absent((*url).host.is_null())
                    || weight <= 0 as ::core::ffi::c_int
                    || timeout <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    let mut path_1: *mut ::core::ffi::c_char = _estrndup(
                        save_path_str.offset(i as isize),
                        (j - i) as size_t,
                    );
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"Failed to parse session.save_path (error at offset %d, url was '%s')\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        i,
                        path_1,
                    );
                    _efree(path_1 as *mut ::core::ffi::c_void);
                    php_url_free(url);
                    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
                        zend_string_release(persistent_id as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                        zend_string_release(prefix as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(user.is_null()) {
                        zend_string_release(user as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(pass.is_null()) {
                        zend_string_release(pass as *mut zend_string);
                    }
                    current_block = 16996733033580453885;
                    break;
                } else {
                    let mut redis_sock: *mut RedisSock = ::core::ptr::null_mut::<
                        RedisSock,
                    >();
                    let mut persistent_id_str: *const ::core::ffi::c_char = ::core::ptr::null::<
                        ::core::ffi::c_char,
                    >();
                    let mut addr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut scheme: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut addrlen: size_t = 0;
                    let mut port: ::core::ffi::c_int = 0;
                    let mut addr_free: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    scheme = (if php_zend_type_core::ptr_is_present((*url).scheme.is_null()) {
                        &raw mut (*(*url).scheme).val as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_char
                    } else {
                        b"tcp\0" as *const u8 as *const ::core::ffi::c_char
                    }) as *mut ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present((*url).host.is_null()) {
                        port = (*url).port as ::core::ffi::c_int;
                        addrlen = zend_spprintf(
                            &raw mut addr,
                            0 as size_t,
                            b"%s://%s\0" as *const u8 as *const ::core::ffi::c_char,
                            scheme,
                            &raw mut (*(*url).host).val as *mut ::core::ffi::c_char,
                        );
                        addr_free = 1 as ::core::ffi::c_int;
                    } else {
                        port = 0 as ::core::ffi::c_int;
                        addr = &raw mut (*(*url).path).val as *mut ::core::ffi::c_char;
                        addrlen = strlen(addr);
                    }
                    persistent_id_str = if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
                        &raw mut (*persistent_id).val as *mut ::core::ffi::c_char
                    } else {
                        ::core::ptr::null_mut::<::core::ffi::c_char>()
                    };
                    redis_sock = redis_sock_create(
                        REDIS_SOCK_SESSION,
                        addr,
                        addrlen as ::core::ffi::c_int,
                        port,
                        timeout,
                        read_timeout,
                        persistent,
                        persistent_id_str,
                        retry_interval as ::core::ffi::c_long,
                    );
                    if db >= 0 as ::core::ffi::c_int {
                        (*redis_sock).dbNumber = db as ::core::ffi::c_long;
                    }
                    (*redis_sock).compression = session_compression_type();
                    (*redis_sock).compression_level = zend_ini_long(
                        b"redis.session.compression_level\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        0 as ::core::ffi::c_int,
                    ) as ::core::ffi::c_int;
                    redis_sock_set_context_zval(redis_sock, &raw mut context);
                    redis_pool_add(pool, redis_sock, weight);
                    (*redis_sock).prefix = prefix;
                    redis_sock_set_auth(redis_sock, user, pass);
                    if php_zend_type_core::value_is_nonzero(addr_free) {
                        _efree(addr as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
                        zend_string_release(persistent_id as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(user.is_null()) {
                        zend_string_release(user as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(pass.is_null()) {
                        zend_string_release(pass as *mut zend_string);
                    }
                    php_url_free(url);
                }
            }
        }
        i = j + 1 as ::core::ffi::c_int;
    }
    match current_block {
        2522825242109451841 => {
            if php_zend_type_core::ptr_is_present((*pool).head.is_null()) {
                *mod_data = pool as *mut ::core::ffi::c_void;
                return SUCCESS;
            } else {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to extract any servers from session.save_path\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        _ => {}
    }
    redis_pool_free(pool);
    *mod_data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    return FAILURE;
}
#[no_mangle]
pub unsafe extern "C" fn ps_close_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> zend_result {
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    if php_zend_type_core::ptr_is_present(pool.is_null()) {
        if php_zend_type_core::value_is_nonzero((*pool).lock_status.is_locked as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*pool).lock_sock.is_null())
            && redis_sock_server_open((*pool).lock_sock) == SUCCESS as ::core::ffi::c_int
        {
            lock_release((*pool).lock_sock, &raw mut (*pool).lock_status);
        }
        redis_pool_free(pool);
        *mod_data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    return SUCCESS;
}
unsafe extern "C" fn redis_session_key(
    mut redis_sock: *mut RedisSock,
    mut key: *mut zend_string,
) -> *mut zend_string {
    if php_zend_type_core::ptr_is_absent((*redis_sock).prefix.is_null()) {
        return redis_string_concat2(
            b"PHPREDIS_SESSION:\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as size_t)
                .wrapping_sub(1 as size_t),
            &raw mut (*key).val as *mut ::core::ffi::c_char,
            (*key).len,
        );
    }
    return redis_string_concat2(
        &raw mut (*(*redis_sock).prefix).val as *mut ::core::ffi::c_char,
        (*(*redis_sock).prefix).len,
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ps_create_sid_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> *mut zend_string {
    let mut retries: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    if php_zend_type_core::ptr_is_absent(pool.is_null()) {
        return php_session_create_id(
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
    }
    loop {
        let fresh1 = retries;
        retries = retries - 1;
        if !(fresh1 > 0 as ::core::ffi::c_int) {
            break;
        }
        let mut sid: *mut zend_string = php_session_create_id(
            &raw mut pool as *mut *mut ::core::ffi::c_void,
        );
        let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, sid);
        let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
            (*rpm).redis_sock
        } else {
            ::core::ptr::null_mut::<RedisSock>()
        };
        if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Redis connection not available\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            zend_string_release(sid as *mut zend_string);
            return php_session_create_id(
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            );
        }
        if php_zend_type_core::ptr_is_present((*pool).lock_status.session_key.is_null()) {
            zend_string_release((*pool).lock_status.session_key as *mut zend_string);
        }
        (*pool).lock_status.session_key = redis_session_key(redis_sock, sid);
        if lock_acquire(pool, redis_sock) == SUCCESS as ::core::ffi::c_int {
            return sid;
        }
        zend_string_release(sid as *mut zend_string);
    }
    php_error_docref(
        ::core::ptr::null::<::core::ffi::c_char>(),
        E_WARNING,
        b"Acquiring session lock failed while creating session_id\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null_mut::<zend_string>();
}
#[no_mangle]
pub unsafe extern "C" fn ps_validate_sid_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut response_len: ::core::ffi::c_int = 0;
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    if (*key).len < 1 as size_t {
        return FAILURE;
    }
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, key);
    let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
        (*rpm).redis_sock
    } else {
        ::core::ptr::null_mut::<RedisSock>()
    };
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut session: *mut zend_string = redis_session_key(redis_sock, key);
    cmd = redis_cmd_create(
        redis_sock,
        b"EXISTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, session);
    zend_string_release(session as *mut zend_string);
    if redis_sock_write_cmd(redis_sock, cmd) < 0 as ::core::ffi::c_int
        || {
            response = redis_sock_read(redis_sock, &raw mut response_len);
            php_zend_type_core::ptr_is_absent(response.is_null())
        }
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    if response_len == 2 as ::core::ffi::c_int
        && *response.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
        && *response.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '1' as i32
    {
        _efree(response as *mut ::core::ffi::c_void);
        return SUCCESS;
    } else {
        _efree(response as *mut ::core::ffi::c_void);
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ps_update_timestamp_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut rlen: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut rstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*key).len < 1 as size_t {
        return FAILURE;
    }
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    if zend_ini_long(
        b"redis.session.early_refresh\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) != 0 && !(*pool).session_key_missing
    {
        return SUCCESS;
    }
    let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, key);
    let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
        (*rpm).redis_sock
    } else {
        ::core::ptr::null_mut::<RedisSock>()
    };
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut session: *mut zend_string = redis_session_key(redis_sock, key);
    cmd = redis_cmd_create(
        redis_sock,
        b"EXPIRE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, session);
    redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
    zend_string_release(session as *mut zend_string);
    if redis_sock_write(redis_sock, redis_cmd_str(cmd), redis_cmd_len(cmd))
        < 0 as ::core::ffi::c_int
        || {
            rstr = redis_sock_read(redis_sock, &raw mut rlen);
            php_zend_type_core::ptr_is_absent(rstr.is_null())
        }
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    res = (rlen == 2 as ::core::ffi::c_int
        && *rstr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32) as ::core::ffi::c_int;
    let mut missing: zend_bool = php_zend_type_core::value_is_nonzero(res)
        && *rstr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32;
    _efree(rstr as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_nonzero(missing as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*pool).session_key_missing as ::core::ffi::c_int)
    {
        if zend_ini_long(
            b"redis.session.locking_enabled\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) != 0 && !(*pool).lock_status.is_locked
            && zend_ini_long(
                b"redis.session.lock_failure_readonly\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                    .wrapping_sub(1 as size_t),
                0 as ::core::ffi::c_int,
            ) != 0
        {
            return SUCCESS;
        }
        return ps_write_redis(mod_data, key, val, maxlifetime);
    }
    return (if php_zend_type_core::value_is_nonzero(res) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn ps_read_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut resp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut compressed_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut resp_len: ::core::ffi::c_int = 0;
    let mut compressed_free: ::core::ffi::c_int = 0;
    let mut compressed_len: size_t = 0;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    if php_zend_type_core::value_is_zero((*key).len) {
        return FAILURE;
    }
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, key);
    let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
        (*rpm).redis_sock
    } else {
        ::core::ptr::null_mut::<RedisSock>()
    };
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present((*pool).lock_status.session_key.is_null()) {
        zend_string_release((*pool).lock_status.session_key as *mut zend_string);
    }
    (*pool).lock_status.session_key = redis_session_key(redis_sock, key);
    if zend_ini_long(
        b"redis.session.early_refresh\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) != 0
    {
        cmd = redis_cmd_create(
            redis_sock,
            b"GETEX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, (*pool).lock_status.session_key);
        redis_cmd_cat_str(
            cmd,
            b"EX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
    } else {
        cmd = redis_cmd_create(
            redis_sock,
            b"GET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, (*pool).lock_status.session_key);
    }
    if lock_acquire(pool, redis_sock) != SUCCESS as ::core::ffi::c_int {
        if zend_ini_long(
            b"redis.session.lock_failure_readonly\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int,
        ) != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to acquire session lock, session will be read only\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Failed to acquire session lock\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            redis_cmd_free(cmd);
            return FAILURE;
        }
    }
    if redis_sock_write_cmd(redis_sock, cmd) < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    resp = redis_sock_read(redis_sock, &raw mut resp_len);
    if php_zend_type_core::ptr_is_absent(resp.is_null()) && resp_len != -(1 as ::core::ffi::c_int) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    (*pool).session_key_missing = resp_len < 0 as ::core::ffi::c_int;
    if (*pool).session_key_missing {
        *val = zend_empty_string as *mut zend_string;
    } else {
        compressed_free = session_uncompress_data(
            redis_sock,
            resp,
            resp_len as size_t,
            &raw mut compressed_buf,
            &raw mut compressed_len,
        );
        *val = zend_string_init(
            compressed_buf,
            compressed_len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if php_zend_type_core::value_is_nonzero(compressed_free) {
            _efree(compressed_buf as *mut ::core::ffi::c_void);
        }
    }
    _efree(resp as *mut ::core::ffi::c_void);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_write_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut response: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut response_len: ::core::ffi::c_int = 0;
    let mut compressed_free: ::core::ffi::c_int = 0;
    let mut svallen: size_t = 0;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut sval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if (*key).len < 1 as size_t {
        return FAILURE;
    }
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, key);
    let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
        (*rpm).redis_sock
    } else {
        ::core::ptr::null_mut::<RedisSock>()
    };
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    let mut session: *mut zend_string = redis_session_key(redis_sock, key);
    compressed_free = session_compress_data(
        redis_sock,
        &raw mut (*val).val as *mut ::core::ffi::c_char,
        (*val).len,
        &raw mut sval,
        &raw mut svallen,
    );
    cmd = redis_cmd_create(
        redis_sock,
        b"SETEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, session);
    redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
    redis_cmd_cat_str(cmd, sval, svallen);
    zend_string_release(session as *mut zend_string);
    if php_zend_type_core::value_is_nonzero(compressed_free) {
        _efree(sval as *mut ::core::ffi::c_void);
    }
    if write_allowed(redis_sock, &raw mut (*pool).lock_status) == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to write session: session lock not held\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    if redis_sock_write_cmd(redis_sock, cmd) < 0 as ::core::ffi::c_int
        || {
            response = redis_sock_read(redis_sock, &raw mut response_len);
            php_zend_type_core::ptr_is_absent(response.is_null())
        }
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    if is_redis_ok(response, response_len as size_t) {
        _efree(response as *mut ::core::ffi::c_void);
        return SUCCESS;
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error writing session data to Redis: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            response,
        );
        _efree(response as *mut ::core::ffi::c_void);
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ps_delete_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut rlen: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_int = 0;
    let mut rstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pool: *mut redis_pool = *mod_data as *mut redis_pool;
    let mut rpm: *mut redis_pool_member = redis_pool_get_sock(pool, key);
    let mut redis_sock: *mut RedisSock = if php_zend_type_core::ptr_is_present(rpm.is_null()) {
        (*rpm).redis_sock
    } else {
        ::core::ptr::null_mut::<RedisSock>()
    };
    if php_zend_type_core::ptr_is_absent(redis_sock.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    lock_release(redis_sock, &raw mut (*pool).lock_status);
    let mut session: *mut zend_string = redis_session_key(redis_sock, key);
    cmd = redis_cmd_create(
        redis_sock,
        b"DEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, session);
    zend_string_release(session as *mut zend_string);
    if redis_sock_write_cmd(redis_sock, cmd) < 0 as ::core::ffi::c_int
        || {
            rstr = redis_sock_read(redis_sock, &raw mut rlen);
            php_zend_type_core::ptr_is_absent(rstr.is_null())
        }
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Error communicating with Redis server\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    res = (rlen == 2 as ::core::ffi::c_int
        && (memcmp(
            rstr as *const ::core::ffi::c_void,
            b":0\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            2 as size_t,
        ) == 0
            || memcmp(
                rstr as *const ::core::ffi::c_void,
                b":1\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                2 as size_t,
            ) == 0)) as ::core::ffi::c_int;
    _efree(rstr as *mut ::core::ffi::c_void);
    return (if php_zend_type_core::value_is_nonzero(res) {
        SUCCESS as ::core::ffi::c_int
    } else {
        FAILURE as ::core::ffi::c_int
    }) as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn ps_gc_redis(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut maxlifetime: zend_long,
    mut nrdels: *mut zend_long,
) -> zend_long {
    return SUCCESS as ::core::ffi::c_int as zend_long;
}
unsafe extern "C" fn cluster_session_key(
    mut c: *mut redisCluster,
    mut key: *mut zend_string,
    mut slot: *mut ::core::ffi::c_short,
) -> *mut zend_string {
    if (*(*(*c).flags).prefix).len > 0 as size_t {
        key = redis_string_concat2(
            &raw mut (*(*(*c).flags).prefix).val as *mut ::core::ffi::c_char,
            (*(*(*c).flags).prefix).len,
            &raw mut (*key).val as *mut ::core::ffi::c_char,
            (*key).len,
        );
    } else {
        key = zend_string_copy(key as *mut zend_string) as *mut zend_string;
    }
    *slot = cluster_hash_key_zstr(key) as ::core::ffi::c_short;
    return key;
}
#[no_mangle]
pub unsafe extern "C" fn ps_open_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut save_path: *const ::core::ffi::c_char,
    mut session_name: *const ::core::ffi::c_char,
) -> zend_result {
    let mut current_block: u64;
    let mut c: *mut redisCluster = ::core::ptr::null_mut::<redisCluster>();
    let mut z_conf: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut context: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut ht_conf: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut ht_seeds: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut timeout: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut read_timeout: ::core::ffi::c_double = 0 as ::core::ffi::c_int
        as ::core::ffi::c_double;
    let mut persistent: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut failover: ::core::ffi::c_int = REDIS_FAILOVER_NONE;
    let mut prefix: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut user: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut pass: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut failstr: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut save_path_str: *const ::core::ffi::c_char = save_path;
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = &raw mut z_conf;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    sapi_module
        .treat_data
        .expect(
            "non-null function pointer",
        )(PARSE_STRING, _estrdup(save_path_str), &raw mut z_conf);
    zv = redis_hash_str_find_type(
        z_conf.value.arr,
        b"seed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        zval_ptr_dtor_nogc(&raw mut z_conf);
        return FAILURE;
    }
    ht_conf = z_conf.value.arr as *mut HashTable;
    ht_seeds = (*zv).value.arr as *mut HashTable;
    redis_conf_double(
        ht_conf,
        b"timeout\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut timeout,
    );
    redis_conf_double(
        ht_conf,
        b"read_timeout\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut read_timeout,
    );
    redis_conf_bool(
        ht_conf,
        b"persistent\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        &raw mut persistent,
    );
    if timeout < 0 as ::core::ffi::c_int as ::core::ffi::c_double
        || read_timeout < 0 as ::core::ffi::c_int as ::core::ffi::c_double
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Can't set negative timeout values in session configuration\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor_nogc(&raw mut z_conf);
        return FAILURE;
    }
    redis_conf_string(
        ht_conf,
        b"prefix\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut prefix,
    );
    redis_conf_auth(
        ht_conf,
        b"auth\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut user,
        &raw mut pass,
    );
    redis_conf_string(
        ht_conf,
        b"failover\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
            .wrapping_sub(1 as size_t),
        &raw mut failstr,
    );
    if php_zend_type_core::ptr_is_present(failstr.is_null()) {
        if (*failstr).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*failstr).val as *mut ::core::ffi::c_char,
                (*failstr).len,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            failover = REDIS_FAILOVER_ERROR;
        } else if (*failstr).len
            == (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize)
            && zend_binary_strcasecmp(
                &raw mut (*failstr).val as *mut ::core::ffi::c_char,
                (*failstr).len,
                b"distribute\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            failover = REDIS_FAILOVER_DISTRIBUTE;
        }
    }
    let mut cc: *mut redisCachedCluster = ::core::ptr::null_mut::<redisCachedCluster>();
    let mut seeds: *mut *mut zend_string = ::core::ptr::null_mut::<*mut zend_string>();
    let mut hash: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut nseeds: uint32_t = 0;
    seeds = cluster_validate_args(
        timeout,
        read_timeout,
        ht_seeds,
        &raw mut nseeds,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
    );
    if php_zend_type_core::ptr_is_absent(seeds.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"No valid seeds detected\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(hash.is_null()) {
            zend_string_release(hash as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(failstr.is_null()) {
            zend_string_release(failstr as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(prefix.is_null()) {
            zend_string_release(prefix as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(user.is_null()) {
            zend_string_release(user as *mut zend_string);
        }
        if php_zend_type_core::ptr_is_present(pass.is_null()) {
            zend_string_release(pass as *mut zend_string);
        }
        free_seed_array(seeds, nseeds);
        zval_ptr_dtor_nogc(&raw mut z_conf);
        return FAILURE;
    }
    c = cluster_create(timeout, read_timeout, failover, persistent);
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        (*(*c).flags).prefix = zend_string_copy(prefix as *mut zend_string)
            as *mut zend_string;
    } else {
        (*(*c).flags).prefix = zend_string_init(
            CLUSTER_SESSION_PREFIX.as_ptr(),
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
    }
    (*(*c).flags).compression = session_compression_type();
    (*(*c).flags).compression_level = zend_ini_long(
        b"redis.session.compression_level\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
    redis_sock_set_auth((*c).flags, user, pass);
    context = redis_hash_str_find_type(
        ht_conf,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_present(context.is_null()) {
        redis_sock_set_context_zval((*c).flags, context);
    }
    if cluster_caching_enabled() {
        hash = cluster_hash_seeds(seeds, nseeds);
        cc = cluster_cache_load(hash);
        if php_zend_type_core::ptr_is_present(cc.is_null()) {
            cluster_init_cache(c, cc);
            current_block = 15848977638245507884;
        } else {
            current_block = 7420279277351916581;
        }
    } else {
        current_block = 7420279277351916581;
    }
    match current_block {
        7420279277351916581 => {
            cluster_init_seeds(c, seeds, nseeds);
            if cluster_map_keyspace(c) != SUCCESS as ::core::ffi::c_int {
                if php_zend_type_core::ptr_is_present(hash.is_null()) {
                    zend_string_release(hash as *mut zend_string);
                }
                if php_zend_type_core::ptr_is_present(failstr.is_null()) {
                    zend_string_release(failstr as *mut zend_string);
                }
                if php_zend_type_core::ptr_is_present(prefix.is_null()) {
                    zend_string_release(prefix as *mut zend_string);
                }
                if php_zend_type_core::ptr_is_present(user.is_null()) {
                    zend_string_release(user as *mut zend_string);
                }
                if php_zend_type_core::ptr_is_present(pass.is_null()) {
                    zend_string_release(pass as *mut zend_string);
                }
                free_seed_array(seeds, nseeds);
                zval_ptr_dtor_nogc(&raw mut z_conf);
                cluster_free(c, 1 as ::core::ffi::c_int);
                return FAILURE;
            } else if php_zend_type_core::ptr_is_present(hash.is_null()) {
                cluster_cache_store(hash, (*c).nodes);
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(hash.is_null()) {
        zend_string_release(hash as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(failstr.is_null()) {
        zend_string_release(failstr as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(prefix.is_null()) {
        zend_string_release(prefix as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(user.is_null()) {
        zend_string_release(user as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(pass.is_null()) {
        zend_string_release(pass as *mut zend_string);
    }
    free_seed_array(seeds, nseeds);
    zval_ptr_dtor_nogc(&raw mut z_conf);
    *mod_data = c as *mut ::core::ffi::c_void;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_create_sid_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> *mut zend_string {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut sid: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut retries: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let mut slot: ::core::ffi::c_short = 0;
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        return php_session_create_id(
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        );
    }
    if zend_ini_long(
        b"session.use_strict_mode\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) == 0 as zend_long
    {
        return php_session_create_id(&raw mut c as *mut *mut ::core::ffi::c_void);
    }
    loop {
        let fresh2 = retries;
        retries = retries - 1;
        if !(fresh2 > 0 as ::core::ffi::c_int) {
            break;
        }
        sid = php_session_create_id(&raw mut c as *mut *mut ::core::ffi::c_void);
        key = cluster_session_key(c, sid, &raw mut slot);
        cmd = redis_cmd_create(
            ::core::ptr::null_mut::<RedisSock>(),
            b"SET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, key);
        redis_cmd_cat_str(
            cmd,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_str(
            cmd,
            b"NX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_str(
            cmd,
            b"EX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
        zend_string_release(key as *mut zend_string);
        (*c).readonly = 0 as ::core::ffi::c_short;
        if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
            < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Redis connection not available\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            redis_cmd_free(cmd);
            zend_string_release(sid as *mut zend_string);
            return php_session_create_id(
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            );
        }
        redis_cmd_free(cmd);
        reply = cluster_read_resp(c, 1 as ::core::ffi::c_int);
        if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Unable to read redis response\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else if (*reply).len > 0 as ::core::ffi::c_longlong {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
            break;
        } else {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_NOTICE,
                b"Redis sid collision on %s, retrying %d time(s)\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*sid).val as *mut ::core::ffi::c_char,
                retries,
            );
        }
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
        }
        zend_string_release(sid as *mut zend_string);
        sid = ::core::ptr::null_mut::<zend_string>();
    }
    return sid;
}
#[no_mangle]
pub unsafe extern "C" fn ps_validate_sid_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut res: ::core::ffi::c_int = FAILURE as ::core::ffi::c_int;
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut slot: ::core::ffi::c_short = 0;
    if php_session_valid_key(&raw mut (*key).val as *mut ::core::ffi::c_char)
        as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Invalid session key: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*key).val as *mut ::core::ffi::c_char,
        );
        return FAILURE;
    }
    key = cluster_session_key(c, key, &raw mut slot);
    cmd = redis_cmd_create(
        ::core::ptr::null_mut::<RedisSock>(),
        b"EXISTS\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, key);
    zend_string_release(key as *mut zend_string);
    (*c).readonly = 0 as ::core::ffi::c_short;
    if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Redis connection not available\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    reply = cluster_read_resp(c, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Unable to read redis response\0" as *const u8 as *const ::core::ffi::c_char,
        );
        res = FAILURE as ::core::ffi::c_int;
    } else if (*reply).integer == 1 as ::core::ffi::c_longlong {
        res = SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(reply.is_null()) {
        cluster_free_reply(reply, 1 as ::core::ffi::c_int);
    }
    return res as zend_result;
}
#[no_mangle]
pub unsafe extern "C" fn ps_update_timestamp_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut slot: ::core::ffi::c_short = 0;
    if zend_ini_long(
        b"redis.session.early_refresh\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) != 0 && !(*c).session_key_missing
    {
        return SUCCESS;
    }
    let mut session: *mut zend_string = cluster_session_key(c, key, &raw mut slot);
    cmd = redis_cmd_create(
        ::core::ptr::null_mut::<RedisSock>(),
        b"EXPIRE\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, session);
    redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
    zend_string_release(session as *mut zend_string);
    (*c).readonly = 0 as ::core::ffi::c_short;
    if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_NOTICE,
            b"Redis unable to update session expiry\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    reply = cluster_read_resp(c, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
        }
        return FAILURE;
    }
    let mut missing: zend_bool = (*reply).type_0 as ::core::ffi::c_int
        == TYPE_INT as ::core::ffi::c_int
        && (*reply).integer == 0 as ::core::ffi::c_longlong;
    cluster_free_reply(reply, 1 as ::core::ffi::c_int);
    if php_zend_type_core::value_is_nonzero(missing as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero((*c).session_key_missing as ::core::ffi::c_int)
    {
        return ps_write_rediscluster(mod_data, key, val, maxlifetime);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_read_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut compressed_buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut compressed_free: ::core::ffi::c_int = 0;
    let mut compressed_len: size_t = 0;
    let mut slot: ::core::ffi::c_short = 0;
    key = cluster_session_key(c, key, &raw mut slot);
    if zend_ini_long(
        b"redis.session.early_refresh\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) != 0
    {
        cmd = redis_cmd_create(
            ::core::ptr::null_mut::<RedisSock>(),
            b"GETEX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, key);
        redis_cmd_cat_str(
            cmd,
            b"EX\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
        (*c).readonly = 0 as ::core::ffi::c_short;
    } else {
        cmd = redis_cmd_create(
            ::core::ptr::null_mut::<RedisSock>(),
            b"GET\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        redis_cmd_cat_zstr(cmd, key);
        (*c).readonly = 1 as ::core::ffi::c_short;
    }
    zend_string_release(key as *mut zend_string);
    if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
    {
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    reply = cluster_read_resp(c, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
        }
        return FAILURE;
    }
    (*c).session_key_missing = (*reply).len
        == -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong;
    if (*c).session_key_missing {
        *val = zend_empty_string as *mut zend_string;
    } else {
        compressed_free = session_uncompress_data(
            (*c).flags,
            (*reply).str_0,
            (*reply).len as size_t,
            &raw mut compressed_buf,
            &raw mut compressed_len,
        );
        *val = zend_string_init(
            compressed_buf,
            compressed_len,
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if php_zend_type_core::value_is_nonzero(compressed_free) {
            _efree(compressed_buf as *mut ::core::ffi::c_void);
        }
    }
    cluster_free_reply(reply, 1 as ::core::ffi::c_int);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_write_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
    mut val: *mut zend_string,
    mut maxlifetime: zend_long,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut sval: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut compressed_free: ::core::ffi::c_int = 0;
    let mut svallen: size_t = 0;
    let mut slot: ::core::ffi::c_short = 0;
    compressed_free = session_compress_data(
        (*c).flags,
        &raw mut (*val).val as *mut ::core::ffi::c_char,
        (*val).len,
        &raw mut sval,
        &raw mut svallen,
    );
    key = cluster_session_key(c, key, &raw mut slot);
    cmd = redis_cmd_create(
        ::core::ptr::null_mut::<RedisSock>(),
        b"SETEX\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, key);
    redis_cmd_cat_long(cmd, session_gc_maxlifetime() as zend_long);
    redis_cmd_cat_str(cmd, sval, svallen);
    zend_string_release(key as *mut zend_string);
    if php_zend_type_core::value_is_nonzero(compressed_free) {
        _efree(sval as *mut ::core::ffi::c_void);
    }
    (*c).readonly = 0 as ::core::ffi::c_short;
    if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
    {
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    reply = cluster_read_resp(c, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
        }
        return FAILURE;
    }
    cluster_free_reply(reply, 1 as ::core::ffi::c_int);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_delete_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut key: *mut zend_string,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    let mut reply: *mut clusterReply = ::core::ptr::null_mut::<clusterReply>();
    let mut cmd: *mut RedisCmd = ::core::ptr::null_mut::<RedisCmd>();
    let mut slot: ::core::ffi::c_short = 0;
    key = cluster_session_key(c, key, &raw mut slot);
    cmd = redis_cmd_create(
        ::core::ptr::null_mut::<RedisSock>(),
        b"DEL\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
            .wrapping_sub(1 as size_t),
    );
    redis_cmd_cat_zstr(cmd, key);
    zend_string_release(key as *mut zend_string);
    if (cluster_send_rcmd_ex(c, slot, cmd) as ::core::ffi::c_int)
        < 0 as ::core::ffi::c_int || php_zend_type_core::ptr_is_present((*c).err.is_null())
    {
        redis_cmd_free(cmd);
        return FAILURE;
    }
    redis_cmd_free(cmd);
    reply = cluster_read_resp(c, 0 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(reply.is_null()) || php_zend_type_core::ptr_is_present((*c).err.is_null()) {
        if php_zend_type_core::ptr_is_present(reply.is_null()) {
            cluster_free_reply(reply, 1 as ::core::ffi::c_int);
        }
        return FAILURE;
    }
    cluster_free_reply(reply, 1 as ::core::ffi::c_int);
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_close_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
) -> zend_result {
    let mut c: *mut redisCluster = *mod_data as *mut redisCluster;
    if php_zend_type_core::ptr_is_present(c.is_null()) {
        cluster_free(c, 1 as ::core::ffi::c_int);
        *mod_data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ps_gc_rediscluster(
    mut mod_data: *mut *mut ::core::ffi::c_void,
    mut maxlifetime: zend_long,
    mut nrdels: *mut zend_long,
) -> zend_long {
    return SUCCESS as ::core::ffi::c_int as zend_long;
}
#[inline(always)]
unsafe extern "C" fn redis_sock_write_cmd(
    mut redis_sock: *mut RedisSock,
    mut cmd: *mut RedisCmd,
) -> ::core::ffi::c_int {
    return redis_sock_write(redis_sock, redis_cmd_str(cmd), redis_cmd_len(cmd));
}
#[inline(always)]
unsafe extern "C" fn cluster_caching_enabled() -> zend_bool {
    return zend_ini_long(
        b"redis.clusters.cache_slots\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as size_t)
            .wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    ) == 1 as zend_long;
}
#[inline(always)]
unsafe extern "C" fn cluster_send_rcmd(
    mut c: *mut redisCluster,
    mut cmd: *mut RedisCmd,
) -> ::core::ffi::c_short {
    return cluster_send_command(
        c,
        (*cmd).slot,
        redis_cmd_str(cmd),
        redis_cmd_len(cmd) as ::core::ffi::c_int,
    );
}
#[inline(always)]
unsafe extern "C" fn cluster_send_rcmd_ex(
    mut c: *mut redisCluster,
    mut slot: ::core::ffi::c_short,
    mut cmd: *mut RedisCmd,
) -> ::core::ffi::c_short {
    (*cmd).slot = slot;
    return cluster_send_rcmd(c, cmd);
}
pub const PARSE_STRING: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const HOST_NAME_MAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    lua_cmd = [
        evalCmd {
            kw: b"EVALSHA\0" as *const u8 as *const ::core::ffi::c_char,
            kw_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            str_0: b"b70c2384248f88e6b75b9f89241a180f856ad852\0" as *const u8
                as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 41]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
        evalCmd {
            kw: b"EVAL\0" as *const u8 as *const ::core::ffi::c_char,
            kw_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
            str_0: b"if redis.call(\"get\",KEYS[1]) == ARGV[1] then return redis.call(\"del\",KEYS[1]) else return 0 end\0"
                as *const u8 as *const ::core::ffi::c_char,
            len: (::core::mem::size_of::<[::core::ffi::c_char; 96]>() as size_t)
                .wrapping_sub(1 as size_t),
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
