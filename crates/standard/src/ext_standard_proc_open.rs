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
pub struct __spawn_action {
    _private: [u8; 0],
}

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn zend_zval_value_name(arg: *const zval) -> *const ::core::ffi::c_char;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
    );
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *mut zend_string,
    );
    fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(arg_num: uint32_t, format: *const ::core::ffi::c_char, ...);
    fn zend_argument_must_not_be_empty_error(arg_num: uint32_t);
    fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: uint32_t) -> bool;
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _ecalloc(nmemb: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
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
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn pipe(__pipedes: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut environ: *mut *mut ::core::ffi::c_char;
    static mut zend_known_strings: *mut *mut zend_string;
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    fn kill(__pid: __pid_t, __sig: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_register_list_destructors_ex(
        ld: rsrc_dtor_func_t,
        pld: rsrc_dtor_func_t,
        type_name: *const ::core::ffi::c_char,
        module_number: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zend_list_delete(res: *mut zend_resource) -> zend_result;
    fn zend_list_close(res: *mut zend_resource);
    fn zend_register_resource(
        rsrc_pointer: *mut ::core::ffi::c_void,
        rsrc_type: ::core::ffi::c_int,
    ) -> *mut zend_resource;
    fn zend_fetch_resource(
        res: *mut zend_resource,
        resource_type_name: *const ::core::ffi::c_char,
        resource_type: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_file_le_stream() -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn _php_stream_open_wrapper_ex(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        options: ::core::ffi::c_int,
        opened_path: *mut *mut zend_string,
        context: *mut php_stream_context,
    ) -> *mut php_stream;
    fn socketpair(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
        __fds: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_fopen_from_fd(
        fd: ::core::ffi::c_int,
        mode: *const ::core::ffi::c_char,
        persistent_id: *const ::core::ffi::c_char,
        zero_position: bool,
    ) -> *mut php_stream;
    fn php_socket_error_str(err: ::core::ffi::c_long) -> *mut zend_string;
    fn _php_stream_sock_open_from_socket(
        socket: php_socket_t,
        persistent_id: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    static mut file_globals: php_file_globals;
    fn waitpid(
        __pid: __pid_t,
        __stat_loc: *mut ::core::ffi::c_int,
        __options: ::core::ffi::c_int,
    ) -> __pid_t;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn posix_spawn(
        __pid: *mut pid_t,
        __path: *const ::core::ffi::c_char,
        __file_actions: *const posix_spawn_file_actions_t,
        __attrp: *const posix_spawnattr_t,
        __argv: *const *mut ::core::ffi::c_char,
        __envp: *const *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn posix_spawnp(
        __pid: *mut pid_t,
        __file: *const ::core::ffi::c_char,
        __file_actions: *const posix_spawn_file_actions_t,
        __attrp: *const posix_spawnattr_t,
        __argv: *const *mut ::core::ffi::c_char,
        __envp: *const *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn posix_spawn_file_actions_init(
        __file_actions: *mut posix_spawn_file_actions_t,
    ) -> ::core::ffi::c_int;
    fn posix_spawn_file_actions_destroy(
        __file_actions: *mut posix_spawn_file_actions_t,
    ) -> ::core::ffi::c_int;
    fn posix_spawn_file_actions_addclose(
        __file_actions: *mut posix_spawn_file_actions_t,
        __fd: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn posix_spawn_file_actions_adddup2(
        __file_actions: *mut posix_spawn_file_actions_t,
        __fd: ::core::ffi::c_int,
        __newfd: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn posix_spawn_file_actions_addchdir_np(
        __actions: *mut posix_spawn_file_actions_t,
        __path: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn openpty(
        __amaster: *mut ::core::ffi::c_int,
        __aslave: *mut ::core::ffi::c_int,
        __name: *mut ::core::ffi::c_char,
        __termp: *const termios,
        __winp: *const winsize,
    ) -> ::core::ffi::c_int;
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
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type sigset_t = __sigset_t;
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
pub type rsrc_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_resource) -> ()>;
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

// Hand-written bitfield accessor (round 12): the c2rust-bitfields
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type php_socket_t = ::core::ffi::c_int;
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
pub type php_process_handle = _php_process_handle;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_process_handle {
    pub child: php_process_id_t,
    pub npipes: ::core::ffi::c_int,
    pub pipes: *mut *mut zend_resource,
    pub command: *mut zend_string,
    pub env: php_process_env,
    pub cached_exit_wait_status_value: ::core::ffi::c_int,
    pub has_cached_exit_wait_status: bool,
}
pub type php_process_env = _php_process_env;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_process_env {
    pub envp: *mut ::core::ffi::c_char,
    pub envarray: *mut *mut ::core::ffi::c_char,
}
pub type php_process_id_t = pid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sched_param {
    pub sched_priority: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct posix_spawnattr_t {
    pub __flags: ::core::ffi::c_short,
    pub __pgrp: pid_t,
    pub __sd: sigset_t,
    pub __ss: sigset_t,
    pub __sp: sched_param,
    pub __policy: ::core::ffi::c_int,
    pub __cgroup: ::core::ffi::c_int,
    pub __pad: [::core::ffi::c_int; 15],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct posix_spawn_file_actions_t {
    pub __allocated: ::core::ffi::c_int,
    pub __used: ::core::ffi::c_int,
    pub __actions: *mut __spawn_action,
    pub __pad: [::core::ffi::c_int; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct termios {
    pub c_iflag: tcflag_t,
    pub c_oflag: tcflag_t,
    pub c_cflag: tcflag_t,
    pub c_lflag: tcflag_t,
    pub c_line: cc_t,
    pub c_cc: [cc_t; 32],
    pub c_ispeed: speed_t,
    pub c_ospeed: speed_t,
}
pub type speed_t = ::core::ffi::c_uint;
pub type cc_t = ::core::ffi::c_uchar;
pub type tcflag_t = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct winsize {
    pub ws_row: ::core::ffi::c_ushort,
    pub ws_col: ::core::ffi::c_ushort,
    pub ws_xpixel: ::core::ffi::c_ushort,
    pub ws_ypixel: ::core::ffi::c_ushort,
}
pub type php_file_descriptor_t = ::core::ffi::c_int;
pub type _descriptor_type = ::core::ffi::c_uint;
pub const DESCRIPTOR_TYPE_SOCKET: _descriptor_type = 2;
pub const DESCRIPTOR_TYPE_PIPE: _descriptor_type = 1;
pub const DESCRIPTOR_TYPE_STD: _descriptor_type = 0;
pub type descriptor_type = _descriptor_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _descriptorspec_item {
    pub index: ::core::ffi::c_int,
    pub type_0: descriptor_type,
    pub childend: php_file_descriptor_t,
    pub parentend: php_file_descriptor_t,
    pub mode_flags: ::core::ffi::c_int,
}
pub type descriptorspec_item = _descriptorspec_item;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int =
    IS_ARRAY | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
pub const IS_RESOURCE_EX: ::core::ffi::c_int =
    IS_RESOURCE | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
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
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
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
unsafe extern "C" fn add_assoc_str(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *mut zend_string,
) {
    add_assoc_str_ex(arg, key, strlen(key), str);
}
#[inline(always)]
unsafe extern "C" fn add_index_zval(
    mut arg: *mut zval,
    mut index: zend_ulong,
    mut value: *mut zval,
) -> zend_result {
    return (if !zend_hash_index_update(
        (*arg).value.arr as *mut HashTable,
        index,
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
unsafe extern "C" fn zend_str_has_nul_byte(mut str: *const zend_string) -> bool {
    return (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char);
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init_size(mut zv: *mut zval, mut size: uint32_t) -> *mut zval {
    let mut arr: *mut zend_array = if 0 != 0 {
        if size <= HT_MIN_SIZE as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(size) as *mut zend_array
        }
    } else {
        _zend_new_array(size) as *mut zend_array
    };
    if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val as *mut zval;
    }
    zval_ptr_safe_dtor(zv as *mut zval);
    let mut __arr: *mut zend_array = arr;
    let mut __z: *mut zval = zv;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return zv;
}
#[inline(always)]
unsafe extern "C" fn zend_try_array_init(mut zv: *mut zval) -> *mut zval {
    return zend_try_array_init_size(zv, 0 as uint32_t);
}
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_parse_arg_array_ht(
    mut arg: *const zval,
    mut dest: *mut *mut HashTable,
    mut check_null: bool,
    mut or_object: bool,
    mut separate: bool,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest = (*arg).value.arr as *mut HashTable;
    } else if php_zend_type_core::value_is_nonzero(or_object as ::core::ffi::c_int)
        && (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut zobj: *mut zend_object = (*arg).value.obj as *mut zend_object;
        if php_zend_type_core::value_is_nonzero(separate as ::core::ffi::c_int)
            && php_zend_type_core::ptr_is_present((*zobj).properties.is_null())
            && (zend_gc_refcount(&raw mut (*(*zobj).properties).gc) > 1 as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
        {
            if (zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t
                == 0) as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                zend_gc_delref(&raw mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest = ::core::ptr::null_mut::<HashTable>();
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
unsafe extern "C" fn zend_parse_arg_array_ht_or_str(
    mut arg: *mut zval,
    mut dest_ht: *mut *mut HashTable,
    mut dest_str: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = (*arg).value.str_0 as *mut zend_string;
    } else if (zval_get_type(arg) as ::core::ffi::c_int == 7 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        *dest_ht = (*arg).value.arr as *mut HashTable;
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else if php_zend_type_core::value_is_nonzero(allow_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        *dest_str = ::core::ptr::null_mut::<zend_string>();
    } else {
        *dest_ht = ::core::ptr::null_mut::<HashTable>();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_addref(mut s: *mut zend_string) -> uint32_t {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        return zend_gc_addref(&raw mut (*s).gc);
    }
    return 1 as uint32_t;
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
unsafe extern "C" fn zend_string_starts_with_cstr(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    return (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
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
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_next_index_insert_ptr(
    mut ht: *mut HashTable,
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
    zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_hash_index_find_deref(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    let mut zv: *mut zval = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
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
unsafe extern "C" fn zval_get_string(mut op: *mut zval) -> *mut zend_string {
    return if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string
    } else {
        zval_get_string_func(op)
    };
}
#[inline(always)]
unsafe extern "C" fn zval_try_get_string(mut op: *mut zval) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string =
            zend_string_copy((*op).value.str_0 as *mut zend_string) as *mut zend_string;
        return ret;
    } else {
        return zval_try_get_string_func(op);
    };
}
pub const PHP_STREAM_FLAG_NO_SEEK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_NO_FCLOSE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
static mut le_proc_open: ::core::ffi::c_int = 0;
unsafe extern "C" fn php_array_to_envp(mut environment: *const HashTable) -> php_process_env {
    let mut element: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut env: php_process_env = _php_process_env {
        envp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        envarray: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    };
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ep: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sizeenv: size_t = 0 as size_t;
    let mut env_hash: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    memset(
        &raw mut env as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_process_env>() as size_t,
    );
    let mut cnt: uint32_t = zend_hash_num_elements(environment);
    if php_zend_type_core::value_is_zero(cnt) {
        env.envarray = _ecalloc(
            1 as size_t,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        ) as *mut *mut ::core::ffi::c_char;
        env.envp = _ecalloc(4 as size_t, 1 as size_t) as *mut ::core::ffi::c_char;
        return env;
    }
    env_hash = (if 0 != 0 {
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
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<HashTable>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<HashTable>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<HashTable>() as size_t)
    }) as *mut HashTable;
    _zend_hash_init(env_hash, cnt, None, 0 as ::core::ffi::c_int != 0);
    let mut __ht: *const HashTable = environment;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    while php_zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z = __z.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z as *mut Bucket;
            __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = __key;
            element = _z;
            str = zval_get_string(element as *mut zval);
            if php_zend_type_core::value_is_zero((*str).len) {
                zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
            } else {
                sizeenv = sizeenv.wrapping_add((*str).len.wrapping_add(1 as size_t));
                if php_zend_type_core::ptr_is_present(key.is_null()) && php_zend_type_core::value_is_nonzero((*key).len) {
                    sizeenv = sizeenv.wrapping_add((*key).len.wrapping_add(1 as size_t));
                    zend_hash_add_ptr(
                        env_hash,
                        key as *mut zend_string,
                        str as *mut ::core::ffi::c_void,
                    );
                } else {
                    zend_hash_next_index_insert_ptr(env_hash, str as *mut ::core::ffi::c_void);
                }
            }
        }
        _count = _count.wrapping_sub(1);
    }
    env.envarray = _ecalloc(
        cnt.wrapping_add(1 as uint32_t) as size_t,
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
    ) as *mut *mut ::core::ffi::c_char;
    ep = env.envarray;
    env.envp = _ecalloc(sizeenv.wrapping_add(4 as size_t), 1 as size_t) as *mut ::core::ffi::c_char;
    p = env.envp;
    let mut __ht_0: *const HashTable = env_hash;
    let mut __h_0: zend_ulong = 0;
    let mut __key_0: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx_0: uint32_t = 0 as uint32_t;
    let mut _size_0: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht_0).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z_0: *mut zval = ((*__ht_0).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx_0 as size_t).wrapping_mul(_size_0) as isize)
        as *mut zval;
    let mut _count_0: uint32_t = (*__ht_0).nNumUsed.wrapping_sub(_idx_0);
    while php_zend_type_core::value_is_positive(_count_0) {
        let mut _z_0: *mut zval = __z_0;
        if php_zend_type_core::flags_any_set((*__ht_0).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_0 = __z_0.offset(1);
            __h_0 = _idx_0 as zend_ulong;
            _idx_0 = _idx_0.wrapping_add(1);
        } else {
            let mut _p_0: *mut Bucket = __z_0 as *mut Bucket;
            __z_0 = &raw mut (*_p_0.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h_0 = (*_p_0).h;
            __key_0 = (*_p_0).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            key = __key_0;
            str = (*_z_0).value.ptr as *mut zend_string;
            *ep = p;
            ep = ep.offset(1);
            if php_zend_type_core::ptr_is_present(key.is_null()) {
                p = zend_mempcpy(
                    p as *mut ::core::ffi::c_void,
                    &raw mut (*key).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    (*key).len,
                ) as *mut ::core::ffi::c_char;
                let fresh1 = p;
                p = p.offset(1);
                *fresh1 = '=' as i32 as ::core::ffi::c_char;
            }
            p = zend_mempcpy(
                p as *mut ::core::ffi::c_void,
                &raw mut (*str).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (*str).len,
            ) as *mut ::core::ffi::c_char;
            let fresh2 = p;
            p = p.offset(1);
            *fresh2 = '\0' as i32 as ::core::ffi::c_char;
            zend_string_release_ex(str as *mut zend_string, 0 as ::core::ffi::c_int != 0);
        }
        _count_0 = _count_0.wrapping_sub(1);
    }
    zend_hash_destroy(env_hash);
    if 0 != 0 {
        if ::core::mem::size_of::<HashTable>() as usize <= 8 as usize {
            _efree_8(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 16 as usize {
            _efree_16(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 24 as usize {
            _efree_24(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 32 as usize {
            _efree_32(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 40 as usize {
            _efree_40(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 48 as usize {
            _efree_48(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 56 as usize {
            _efree_56(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 64 as usize {
            _efree_64(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 80 as usize {
            _efree_80(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 96 as usize {
            _efree_96(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 112 as usize {
            _efree_112(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 128 as usize {
            _efree_128(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 160 as usize {
            _efree_160(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 192 as usize {
            _efree_192(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 224 as usize {
            _efree_224(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 256 as usize {
            _efree_256(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 320 as usize {
            _efree_320(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 384 as usize {
            _efree_384(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 448 as usize {
            _efree_448(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 512 as usize {
            _efree_512(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 640 as usize {
            _efree_640(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 768 as usize {
            _efree_768(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 896 as usize {
            _efree_896(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1024 as usize {
            _efree_1024(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1280 as usize {
            _efree_1280(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1536 as usize {
            _efree_1536(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 1792 as usize {
            _efree_1792(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2048 as usize {
            _efree_2048(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 2560 as usize {
            _efree_2560(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= 3072 as usize {
            _efree_3072(env_hash as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<HashTable>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _efree_large(
                env_hash as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        } else {
            _efree_huge(
                env_hash as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<HashTable>() as size_t,
            );
        }
    } else {
        _efree(env_hash as *mut ::core::ffi::c_void);
    }
    return env;
}
unsafe extern "C" fn _php_free_envp(mut env: php_process_env) {
    if php_zend_type_core::ptr_is_present(env.envarray.is_null()) {
        _efree(env.envarray as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(env.envp.is_null()) {
        _efree(env.envp as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn waitpid_cached(
    mut proc_0: *mut php_process_handle,
    mut wait_status: *mut ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
) -> pid_t {
    if (*proc_0).has_cached_exit_wait_status {
        *wait_status = (*proc_0).cached_exit_wait_status_value;
        return (*proc_0).child as pid_t;
    }
    let mut wait_pid: pid_t = waitpid((*proc_0).child as __pid_t, wait_status, options) as pid_t;
    if wait_pid > 0 as ::core::ffi::c_int
        && *wait_status & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        (*proc_0).has_cached_exit_wait_status = php_zend_type_core::value_is_nonzero(true_0);
        (*proc_0).cached_exit_wait_status_value = *wait_status;
    }
    return wait_pid;
}
unsafe extern "C" fn proc_open_pipe_must_not_close(mut pipe_0: *const zend_resource) -> bool {
    let mut stream: *const php_stream = (*pipe_0).ptr as *const php_stream;
    return php_zend_type_core::ptr_is_present(stream.is_null())
        && php_zend_type_core::flags_any_set((*stream).flags, PHP_STREAM_FLAG_NO_FCLOSE as uint32_t);
}
unsafe extern "C" fn proc_open_rsrc_dtor(mut rsrc: *mut zend_resource) {
    let mut proc_0: *mut php_process_handle = (*rsrc).ptr as *mut php_process_handle;
    let mut wstatus: ::core::ffi::c_int = 0;
    let mut waitpid_options: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut wait_pid: pid_t = 0;
    let mut pipe_kept_open: bool = php_zend_type_core::value_is_nonzero(false_0);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*proc_0).npipes {
        if !(*(*proc_0).pipes.offset(i as isize)).is_null() {
            if proc_open_pipe_must_not_close(*(*proc_0).pipes.offset(i as isize)) {
                zend_list_delete(*(*proc_0).pipes.offset(i as isize));
                pipe_kept_open = php_zend_type_core::value_is_nonzero(true_0);
            } else {
                zend_gc_delref(&raw mut (**(*proc_0).pipes.offset(i as isize)).gc);
                zend_list_close(*(*proc_0).pipes.offset(i as isize));
            }
            let ref mut fresh0 = *(*proc_0).pipes.offset(i as isize);
            *fresh0 = ::core::ptr::null_mut::<zend_resource>();
        }
        i += 1;
    }
    if php_zend_type_core::value_is_zero(file_globals.pclose_wait) || php_zend_type_core::value_is_nonzero(pipe_kept_open as ::core::ffi::c_int) {
        waitpid_options = WNOHANG;
    }
    loop {
        wait_pid = waitpid_cached(proc_0, &raw mut wstatus, waitpid_options);
        if !(wait_pid == -(1 as ::core::ffi::c_int) && *__errno_location() == EINTR) {
            break;
        }
    }
    if wait_pid <= 0 as ::core::ffi::c_int {
        file_globals.pclose_ret = -(1 as ::core::ffi::c_int);
    } else {
        if wstatus & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            wstatus = (wstatus & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
        }
        file_globals.pclose_ret = wstatus;
    }
    _php_free_envp((*proc_0).env);
    _efree((*proc_0).pipes as *mut ::core::ffi::c_void);
    zend_string_release_ex((*proc_0).command as *mut zend_string, php_zend_type_core::value_is_nonzero(false_0));
    _efree(proc_0 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn zm_startup_proc_open(
    mut type_0: ::core::ffi::c_int,
    mut module_number: ::core::ffi::c_int,
) -> zend_result {
    le_proc_open = zend_register_list_destructors_ex(
        Some(proc_open_rsrc_dtor as unsafe extern "C" fn(*mut zend_resource) -> ()),
        None,
        b"process\0" as *const u8 as *const ::core::ffi::c_char,
        module_number,
    );
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zif_proc_terminate(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zproc: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut proc_0: *mut php_process_handle = ::core::ptr::null_mut::<php_process_handle>();
    let mut sig_no: zend_long = SIGTERM as zend_long;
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
                current_block_71 = 2168227384378665163;
            } else {
                current_block_71 = 26972500619410423;
            }
        } else {
            current_block_71 = 26972500619410423;
        }
        match current_block_71 {
            2168227384378665163 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(_arg, &raw mut zproc, 0 as ::core::ffi::c_int != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_RESOURCE_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_RESOURCE as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _optional = 1 as ::core::ffi::c_int != 0;
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_71 = 2168227384378665163;
                        } else {
                            current_block_71 = 13619784596304402172;
                        }
                    } else {
                        current_block_71 = 13619784596304402172;
                    }
                    match current_block_71 {
                        2168227384378665163 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_long(
                                _arg,
                                &raw mut sig_no,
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
    proc_0 = zend_fetch_resource(
        (*zproc).value.res,
        b"process\0" as *const u8 as *const ::core::ffi::c_char,
        le_proc_open,
    ) as *mut php_process_handle;
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return;
    }
    (*return_value).u1.type_info =
        (if kill((*proc_0).child as __pid_t, sig_no as ::core::ffi::c_int)
            == 0 as ::core::ffi::c_int
        {
            IS_TRUE
        } else {
            IS_FALSE
        }) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_proc_close(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zproc: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut proc_0: *mut php_process_handle = ::core::ptr::null_mut::<php_process_handle>();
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
                current_block_41 = 6717214610478484138;
            } else {
                current_block_41 = 13797916685926291137;
            }
        } else {
            current_block_41 = 13797916685926291137;
        }
        match current_block_41 {
            6717214610478484138 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(_arg, &raw mut zproc, 0 as ::core::ffi::c_int != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    proc_0 = zend_fetch_resource(
        (*zproc).value.res,
        b"process\0" as *const u8 as *const ::core::ffi::c_char,
        le_proc_open,
    ) as *mut php_process_handle;
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*proc_0).npipes {
        if !(*(*proc_0).pipes.offset(i as isize)).is_null()
            && proc_open_pipe_must_not_close(*(*proc_0).pipes.offset(i as isize))
                as ::core::ffi::c_int
                != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Cannot close the process, as one of its pipes must not be manually closed\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            let mut __z_0: *mut zval = return_value;
            (*__z_0).value.lval = -(1 as ::core::ffi::c_int) as zend_long;
            (*__z_0).u1.type_info = IS_LONG as uint32_t;
            return;
        }
        i += 1;
    }
    file_globals.pclose_wait = 1 as ::core::ffi::c_int;
    zend_list_close((*zproc).value.res);
    file_globals.pclose_wait = 0 as ::core::ffi::c_int;
    let mut __z_1: *mut zval = return_value;
    (*__z_1).value.lval = file_globals.pclose_ret as zend_long;
    (*__z_1).u1.type_info = IS_LONG as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn zif_proc_get_status(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zproc: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut proc_0: *mut php_process_handle = ::core::ptr::null_mut::<php_process_handle>();
    let mut wstatus: ::core::ffi::c_int = 0;
    let mut wait_pid: pid_t = 0;
    let mut running: bool = 1 as ::core::ffi::c_int != 0;
    let mut signaled: bool = 0 as ::core::ffi::c_int != 0;
    let mut stopped: bool = 0 as ::core::ffi::c_int != 0;
    let mut exitcode: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut termsig: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut stopsig: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
                current_block_41 = 10399321362245223758;
            } else {
                current_block_41 = 15089075282327824602;
            }
        } else {
            current_block_41 = 15089075282327824602;
        }
        match current_block_41 {
            10399321362245223758 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_resource(_arg, &raw mut zproc, 0 as ::core::ffi::c_int != 0)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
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
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    proc_0 = zend_fetch_resource(
        (*zproc).value.res,
        b"process\0" as *const u8 as *const ::core::ffi::c_char,
        le_proc_open,
    ) as *mut php_process_handle;
    if php_zend_type_core::ptr_is_absent(proc_0.is_null()) {
        return;
    }
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = return_value;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_str(
        return_value,
        b"command\0" as *const u8 as *const ::core::ffi::c_char,
        zend_string_copy((*proc_0).command as *mut zend_string) as *mut zend_string,
    );
    add_assoc_long(
        return_value,
        b"pid\0" as *const u8 as *const ::core::ffi::c_char,
        (*proc_0).child as zend_long,
    );
    wait_pid = waitpid_cached(proc_0, &raw mut wstatus, WNOHANG | WUNTRACED);
    if wait_pid == (*proc_0).child {
        if wstatus & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            running = 0 as ::core::ffi::c_int != 0;
            exitcode = (wstatus & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
        }
        if ((wstatus & 0x7f as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
            as ::core::ffi::c_schar as ::core::ffi::c_int
            >> 1 as ::core::ffi::c_int
            > 0 as ::core::ffi::c_int
        {
            running = 0 as ::core::ffi::c_int != 0;
            signaled = 1 as ::core::ffi::c_int != 0;
            termsig = wstatus & 0x7f as ::core::ffi::c_int;
        }
        if wstatus & 0xff as ::core::ffi::c_int == 0x7f as ::core::ffi::c_int {
            stopped = 1 as ::core::ffi::c_int != 0;
            stopsig = (wstatus & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
        }
    } else if wait_pid == -(1 as ::core::ffi::c_int) {
        running = 0 as ::core::ffi::c_int != 0;
    }
    add_assoc_bool(
        return_value,
        b"cached\0" as *const u8 as *const ::core::ffi::c_char,
        (*proc_0).has_cached_exit_wait_status,
    );
    add_assoc_bool(
        return_value,
        b"running\0" as *const u8 as *const ::core::ffi::c_char,
        running,
    );
    add_assoc_bool(
        return_value,
        b"signaled\0" as *const u8 as *const ::core::ffi::c_char,
        signaled,
    );
    add_assoc_bool(
        return_value,
        b"stopped\0" as *const u8 as *const ::core::ffi::c_char,
        stopped,
    );
    add_assoc_long(
        return_value,
        b"exitcode\0" as *const u8 as *const ::core::ffi::c_char,
        exitcode as zend_long,
    );
    add_assoc_long(
        return_value,
        b"termsig\0" as *const u8 as *const ::core::ffi::c_char,
        termsig as zend_long,
    );
    add_assoc_long(
        return_value,
        b"stopsig\0" as *const u8 as *const ::core::ffi::c_char,
        stopsig as zend_long,
    );
}
unsafe extern "C" fn get_valid_arg_string(
    mut zv: *mut zval,
    mut elem_num: uint32_t,
) -> *mut zend_string {
    let mut str: *mut zend_string = zval_try_get_string(zv as *mut zval);
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::value_is_one(elem_num) && php_zend_type_core::value_is_zero((*str).len) {
        zend_value_error(
            b"First element must contain a non-empty program name\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        zend_string_release(str as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    if zend_str_has_nul_byte(str) {
        zend_value_error(
            b"Command array element %d contains a null byte\0" as *const u8
                as *const ::core::ffi::c_char,
            elem_num,
        );
        zend_string_release(str as *mut zend_string);
        return ::core::ptr::null_mut::<zend_string>();
    }
    return str;
}
unsafe extern "C" fn get_command_from_array(
    mut array: *const HashTable,
    mut argv: *mut *mut *mut ::core::ffi::c_char,
    mut num_elems: uint32_t,
) -> *mut zend_string {
    let mut arg_zv: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut command: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut i: uint32_t = 0 as uint32_t;
    *argv = _safe_emalloc(
        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        num_elems.wrapping_add(1 as uint32_t) as size_t,
        0 as size_t,
    ) as *mut *mut ::core::ffi::c_char;
    let mut __ht: *const HashTable = array;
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
            arg_zv = _z;
            let mut arg_str: *mut zend_string =
                get_valid_arg_string(arg_zv, i.wrapping_add(1 as uint32_t));
            if php_zend_type_core::ptr_is_absent(arg_str.is_null()) {
                let ref mut fresh3 = *(*argv).offset(i as isize);
                *fresh3 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                if php_zend_type_core::ptr_is_present(command.is_null()) {
                    zend_string_release_ex(command as *mut zend_string, php_zend_type_core::value_is_nonzero(false_0));
                }
                return ::core::ptr::null_mut::<zend_string>();
            }
            if php_zend_type_core::value_is_zero(i) {
                command = zend_string_copy(arg_str as *mut zend_string) as *mut zend_string;
            }
            let fresh4 = i;
            i = i.wrapping_add(1);
            let ref mut fresh5 = *(*argv).offset(fresh4 as isize);
            *fresh5 = _estrdup(&raw mut (*arg_str).val as *mut ::core::ffi::c_char);
            zend_string_release(arg_str as *mut zend_string);
        }
        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
        _count = _count.wrapping_sub(1);
    }
    let ref mut fresh6 = *(*argv).offset(i as isize);
    *fresh6 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    return command;
}
unsafe extern "C" fn alloc_descriptor_array(
    mut descriptorspec: *const HashTable,
) -> *mut descriptorspec_item {
    let mut ndescriptors: uint32_t = zend_hash_num_elements(descriptorspec);
    return _ecalloc(
        ndescriptors as size_t,
        ::core::mem::size_of::<descriptorspec_item>() as size_t,
    ) as *mut descriptorspec_item;
}
unsafe extern "C" fn get_string_parameter(
    mut ht: *const HashTable,
    mut index: ::core::ffi::c_uint,
    mut param_name: *const ::core::ffi::c_char,
) -> *mut zend_string {
    let mut array_item: *mut zval = ::core::ptr::null_mut::<zval>();
    array_item = zend_hash_index_find(ht, index as zend_ulong) as *mut zval;
    if php_zend_type_core::ptr_is_absent(array_item.is_null()) {
        zend_value_error(
            b"Missing %s\0" as *const u8 as *const ::core::ffi::c_char,
            param_name,
        );
        return ::core::ptr::null_mut::<zend_string>();
    }
    return zval_try_get_string(array_item as *mut zval);
}
unsafe extern "C" fn set_proc_descriptor_to_blackhole(
    mut desc: *mut descriptorspec_item,
) -> zend_result {
    (*desc).childend = open(
        b"/dev/null\0" as *const u8 as *const ::core::ffi::c_char,
        O_RDWR,
    ) as php_file_descriptor_t;
    if (*desc).childend < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to open /dev/null: %s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn set_proc_descriptor_to_pty(
    mut desc: *mut descriptorspec_item,
    mut master_fd: *mut ::core::ffi::c_int,
    mut slave_fd: *mut ::core::ffi::c_int,
) -> zend_result {
    if *master_fd == -(1 as ::core::ffi::c_int) {
        if openpty(
            master_fd,
            slave_fd,
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ::core::ptr::null::<termios>(),
            ::core::ptr::null::<winsize>(),
        ) != 0
        {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Could not open PTY (pseudoterminal): %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
            );
            return FAILURE;
        }
    }
    (*desc).type_0 = DESCRIPTOR_TYPE_PIPE;
    (*desc).childend = dup(*slave_fd) as php_file_descriptor_t;
    (*desc).parentend = dup(*master_fd) as php_file_descriptor_t;
    (*desc).mode_flags = O_RDWR;
    return SUCCESS;
}
unsafe extern "C" fn make_descriptor_cloexec(
    mut fd: php_file_descriptor_t,
) -> php_file_descriptor_t {
    fcntl(fd as ::core::ffi::c_int, F_SETFD, FD_CLOEXEC);
    return fd;
}
unsafe extern "C" fn set_proc_descriptor_to_pipe(
    mut desc: *mut descriptorspec_item,
    mut zmode: *mut zend_string,
) -> zend_result {
    let mut newpipe: [php_file_descriptor_t; 2] = [0; 2];
    if pipe(&raw mut newpipe as *mut ::core::ffi::c_int) != 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create pipe %s\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        return FAILURE;
    }
    (*desc).type_0 = DESCRIPTOR_TYPE_PIPE;
    if !zend_string_starts_with_cstr(
        zmode,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"w\0" as *const u8 as *const ::core::ffi::c_char),
    ) {
        (*desc).parentend = newpipe[1 as ::core::ffi::c_int as usize];
        (*desc).childend = newpipe[0 as ::core::ffi::c_int as usize];
        (*desc).mode_flags = O_WRONLY;
    } else {
        (*desc).parentend = newpipe[0 as ::core::ffi::c_int as usize];
        (*desc).childend = newpipe[1 as ::core::ffi::c_int as usize];
        (*desc).mode_flags = O_RDONLY;
    }
    (*desc).parentend = make_descriptor_cloexec((*desc).parentend);
    return SUCCESS;
}
unsafe extern "C" fn set_proc_descriptor_to_socket(
    mut desc: *mut descriptorspec_item,
) -> zend_result {
    let mut sock: [php_socket_t; 2] = [0; 2];
    if socketpair(
        AF_UNIX,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut sock as *mut ::core::ffi::c_int,
    ) != 0
    {
        let mut err: *mut zend_string =
            php_socket_error_str(*__errno_location() as ::core::ffi::c_long);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to create socket pair: %s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*err).val as *mut ::core::ffi::c_char,
        );
        zend_string_release(err as *mut zend_string);
        return FAILURE;
    }
    (*desc).type_0 = DESCRIPTOR_TYPE_SOCKET;
    (*desc).parentend = make_descriptor_cloexec(sock[0 as ::core::ffi::c_int as usize]);
    (*desc).childend = sock[1 as ::core::ffi::c_int as usize];
    return SUCCESS;
}
unsafe extern "C" fn set_proc_descriptor_to_file(
    mut desc: *mut descriptorspec_item,
    mut file_path: *mut zend_string,
    mut file_mode: *mut zend_string,
) -> zend_result {
    let mut fd: php_socket_t = 0;
    let mut stream: *mut php_stream = _php_stream_open_wrapper_ex(
        &raw mut (*file_path).val as *mut ::core::ffi::c_char,
        &raw mut (*file_mode).val as *mut ::core::ffi::c_char,
        0x8 as ::core::ffi::c_int | 0x20 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<*mut zend_string>(),
        ::core::ptr::null_mut::<php_stream_context>(),
    );
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return FAILURE;
    }
    if _php_stream_cast(
        stream,
        0x40000000 as ::core::ffi::c_int | 1 as ::core::ffi::c_int,
        &raw mut fd as *mut *mut ::core::ffi::c_void,
        0x8 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return FAILURE;
    }
    (*desc).childend = fd as php_file_descriptor_t;
    return SUCCESS;
}
unsafe extern "C" fn dup_proc_descriptor(
    mut from: php_file_descriptor_t,
    mut to: *mut php_file_descriptor_t,
    mut nindex: zend_ulong,
) -> zend_result {
    *to = dup(from as ::core::ffi::c_int) as php_file_descriptor_t;
    if *to < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Failed to dup() for descriptor %ld: %s\0" as *const u8 as *const ::core::ffi::c_char,
            nindex,
            strerror(*__errno_location()),
        );
        return FAILURE;
    }
    return SUCCESS;
}
unsafe extern "C" fn redirect_proc_descriptor(
    mut desc: *mut descriptorspec_item,
    mut target: ::core::ffi::c_int,
    mut descriptors: *const descriptorspec_item,
    mut ndesc: ::core::ffi::c_int,
    mut nindex: ::core::ffi::c_int,
) -> zend_result {
    let mut redirect_to: php_file_descriptor_t = PHP_INVALID_FD;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < ndesc {
        if (*descriptors.offset(i as isize)).index == target {
            redirect_to = (*descriptors.offset(i as isize)).childend;
            break;
        } else {
            i += 1;
        }
    }
    if redirect_to == PHP_INVALID_FD {
        if target < 0 as ::core::ffi::c_int || target > 2 as ::core::ffi::c_int {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"Redirection target %d not found\0" as *const u8 as *const ::core::ffi::c_char,
                target,
            );
            return FAILURE;
        }
        redirect_to = target as php_file_descriptor_t;
    }
    return dup_proc_descriptor(redirect_to, &raw mut (*desc).childend, nindex as zend_ulong);
}
unsafe extern "C" fn set_proc_descriptor_from_array(
    mut ht: *const HashTable,
    mut descriptors: *mut descriptorspec_item,
    mut ndesc: ::core::ffi::c_int,
    mut nindex: ::core::ffi::c_int,
    mut pty_master_fd: *mut ::core::ffi::c_int,
    mut pty_slave_fd: *mut ::core::ffi::c_int,
) -> zend_result {
    let mut ztype: *mut zend_string = get_string_parameter(
        ht,
        0 as ::core::ffi::c_uint,
        b"handle qualifier\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if php_zend_type_core::ptr_is_absent(ztype.is_null()) {
        return FAILURE;
    }
    let mut zmode: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut zfile: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut retval: zend_result = FAILURE;
    if zend_string_equals_cstr(
        ztype,
        b"pipe\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        zmode = get_string_parameter(
            ht,
            1 as ::core::ffi::c_uint,
            b"mode parameter for 'pipe'\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(zmode.is_null()) {
            retval = set_proc_descriptor_to_pipe(
                descriptors.offset(ndesc as isize) as *mut descriptorspec_item,
                zmode,
            );
        }
    } else if zend_string_equals_cstr(
        ztype,
        b"socket\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        retval = set_proc_descriptor_to_socket(
            descriptors.offset(ndesc as isize) as *mut descriptorspec_item
        );
    } else if zend_string_equals(
        ztype,
        *zend_known_strings.offset(ZEND_STR_FILE as ::core::ffi::c_int as isize),
    ) {
        zfile = get_string_parameter(
            ht,
            1 as ::core::ffi::c_uint,
            b"file name parameter for 'file'\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(zfile.is_null()) {
            zmode = get_string_parameter(
                ht,
                2 as ::core::ffi::c_uint,
                b"mode parameter for 'file'\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(zmode.is_null()) {
                retval = set_proc_descriptor_to_file(
                    descriptors.offset(ndesc as isize) as *mut descriptorspec_item,
                    zfile,
                    zmode,
                );
            }
        }
    } else if zend_string_equals_cstr(
        ztype,
        b"redirect\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        let mut ztarget: *mut zval = zend_hash_index_find_deref(ht, 1 as zend_ulong) as *mut zval;
        if php_zend_type_core::ptr_is_absent(ztarget.is_null()) {
            zend_value_error(
                b"Missing redirection target\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if zval_get_type(ztarget) as ::core::ffi::c_int != IS_LONG {
            zend_value_error(
                b"Redirection target must be of type int, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(ztarget),
            );
        } else {
            retval = redirect_proc_descriptor(
                descriptors.offset(ndesc as isize) as *mut descriptorspec_item,
                (*ztarget).value.lval as ::core::ffi::c_int,
                descriptors,
                ndesc,
                nindex,
            );
        }
    } else if zend_string_equals(
        ztype,
        *zend_known_strings.offset(ZEND_STR_NULL_LOWERCASE as ::core::ffi::c_int as isize),
    ) {
        retval = set_proc_descriptor_to_blackhole(
            descriptors.offset(ndesc as isize) as *mut descriptorspec_item
        );
    } else if zend_string_equals_cstr(
        ztype,
        b"pty\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t).wrapping_sub(1 as size_t),
    ) {
        retval = set_proc_descriptor_to_pty(
            descriptors.offset(ndesc as isize) as *mut descriptorspec_item,
            pty_master_fd,
            pty_slave_fd,
        );
    } else {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"%s is not a valid descriptor spec/mode\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*ztype).val as *mut ::core::ffi::c_char,
        );
    }
    if php_zend_type_core::ptr_is_present(zmode.is_null()) {
        zend_string_release(zmode as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(zfile.is_null()) {
        zend_string_release(zfile as *mut zend_string);
    }
    zend_string_release(ztype as *mut zend_string);
    return retval;
}
unsafe extern "C" fn set_proc_descriptor_from_resource(
    mut resource: *mut zval,
    mut desc: *mut descriptorspec_item,
    mut nindex: ::core::ffi::c_int,
) -> zend_result {
    let mut stream: *mut php_stream = zend_fetch_resource(
        (*resource).value.res,
        b"stream\0" as *const u8 as *const ::core::ffi::c_char,
        php_file_le_stream(),
    ) as *mut php_stream;
    if php_zend_type_core::ptr_is_absent(stream.is_null()) {
        return FAILURE;
    }
    let mut fd: php_socket_t = 0;
    let mut status: zend_result = _php_stream_cast(
        stream,
        1 as ::core::ffi::c_int,
        &raw mut fd as *mut *mut ::core::ffi::c_void,
        0x8 as ::core::ffi::c_int,
    );
    if status as ::core::ffi::c_int == FAILURE as ::core::ffi::c_int {
        return FAILURE;
    }
    let mut fd_t: php_file_descriptor_t = fd as php_file_descriptor_t;
    return dup_proc_descriptor(fd_t, &raw mut (*desc).childend, nindex as zend_ulong);
}
unsafe extern "C" fn close_parentends_of_pipes(
    mut actions: *mut posix_spawn_file_actions_t,
    mut descriptors: *const descriptorspec_item,
    mut ndesc: ::core::ffi::c_int,
) -> zend_result {
    let mut r: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < ndesc {
        if (*descriptors.offset(i as isize)).type_0 as ::core::ffi::c_uint
            != DESCRIPTOR_TYPE_STD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            r = posix_spawn_file_actions_addclose(
                actions,
                (*descriptors.offset(i as isize)).parentend as ::core::ffi::c_int,
            );
            if r != 0 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Cannot close file descriptor %d: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*descriptors.offset(i as isize)).parentend,
                    strerror(r),
                );
                return FAILURE;
            }
        }
        if (*descriptors.offset(i as isize)).childend != (*descriptors.offset(i as isize)).index {
            r = posix_spawn_file_actions_adddup2(
                actions,
                (*descriptors.offset(i as isize)).childend as ::core::ffi::c_int,
                (*descriptors.offset(i as isize)).index,
            );
            if r != 0 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Unable to copy file descriptor %d (for pipe) into file descriptor %d: %s\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    (*descriptors.offset(i as isize)).childend,
                    (*descriptors.offset(i as isize)).index,
                    strerror(r),
                );
                return FAILURE;
            }
            r = posix_spawn_file_actions_addclose(
                actions,
                (*descriptors.offset(i as isize)).childend as ::core::ffi::c_int,
            );
            if r != 0 as ::core::ffi::c_int {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"Cannot close file descriptor %d: %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*descriptors.offset(i as isize)).childend,
                    strerror(r),
                );
                return FAILURE;
            }
        }
        i += 1;
    }
    return SUCCESS;
}
unsafe extern "C" fn close_all_descriptors(
    mut descriptors: *mut descriptorspec_item,
    mut ndesc: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < ndesc {
        close((*descriptors.offset(i as isize)).childend as ::core::ffi::c_int);
        if (*descriptors.offset(i as isize)).type_0 as ::core::ffi::c_uint
            != DESCRIPTOR_TYPE_STD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            close((*descriptors.offset(i as isize)).parentend as ::core::ffi::c_int);
        }
        i += 1;
    }
}
unsafe extern "C" fn efree_argv(mut argv: *mut *mut ::core::ffi::c_char) {
    if php_zend_type_core::ptr_is_present(argv.is_null()) {
        let mut arg: *mut *mut ::core::ffi::c_char = argv;
        while php_zend_type_core::ptr_is_present((*arg).is_null()) {
            _efree(*arg as *mut ::core::ffi::c_void);
            arg = arg.offset(1);
        }
        _efree(argv as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zif_proc_open(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut factions: posix_spawn_file_actions_t = posix_spawn_file_actions_t {
        __allocated: 0,
        __used: 0,
        __actions: ::core::ptr::null_mut::<__spawn_action>(),
        __pad: [0; 16],
    };
    let mut r: ::core::ffi::c_int = 0;
    let mut current_block: u64;
    let mut command_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut command_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut descriptorspec: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut pipes: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut cwd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cwd_len: size_t = 0 as size_t;
    let mut environment: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut other_options: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut env: php_process_env = _php_process_env {
        envp: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        envarray: ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    };
    let mut ndesc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut descitem: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut str_index: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut nindex: zend_ulong = 0;
    let mut descriptors: *mut descriptorspec_item = ::core::ptr::null_mut::<descriptorspec_item>();
    let mut argv: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut pty_master_fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut pty_slave_fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut child: php_process_id_t = 0;
    let mut proc_0: *mut php_process_handle = ::core::ptr::null_mut::<php_process_handle>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 3 as uint32_t;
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
    let mut current_block_187: u64;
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
                current_block_187 = 7147782476509834402;
            } else {
                current_block_187 = 11057878835866523405;
            }
        } else {
            current_block_187 = 11057878835866523405;
        }
        match current_block_187 {
            7147782476509834402 => {}
            _ => {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_array_ht_or_str(
                    _arg,
                    &raw mut command_ht,
                    &raw mut command_str,
                    0 as ::core::ffi::c_int != 0,
                    _i,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                        Z_EXPECTED_ARRAY_OR_STRING_OR_NULL as ::core::ffi::c_int
                    } else {
                        Z_EXPECTED_ARRAY_OR_STRING as ::core::ffi::c_int
                    }) as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    _i = _i.wrapping_add(1);
                    if _optional {
                        if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            current_block_187 = 7147782476509834402;
                        } else {
                            current_block_187 = 7343950298149844727;
                        }
                    } else {
                        current_block_187 = 7343950298149844727;
                    }
                    match current_block_187 {
                        7147782476509834402 => {}
                        _ => {
                            _real_arg = _real_arg.offset(1);
                            _arg = _real_arg;
                            if !zend_parse_arg_array_ht(
                                _arg,
                                &raw mut descriptorspec,
                                0 as ::core::ffi::c_int != 0,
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
                                _i = _i.wrapping_add(1);
                                if _optional {
                                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long
                                        != 0
                                    {
                                        current_block_187 = 7147782476509834402;
                                    } else {
                                        current_block_187 = 12027283704867122503;
                                    }
                                } else {
                                    current_block_187 = 12027283704867122503;
                                }
                                match current_block_187 {
                                    7147782476509834402 => {}
                                    _ => {
                                        _real_arg = _real_arg.offset(1);
                                        _arg = _real_arg;
                                        zend_parse_arg_zval_deref(
                                            _arg,
                                            &raw mut pipes,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        _optional = 1 as ::core::ffi::c_int != 0;
                                        _i = _i.wrapping_add(1);
                                        if _optional {
                                            if (_i > _num_args) as ::core::ffi::c_int
                                                as ::core::ffi::c_long
                                                != 0
                                            {
                                                current_block_187 = 7147782476509834402;
                                            } else {
                                                current_block_187 = 5404178929002277151;
                                            }
                                        } else {
                                            current_block_187 = 5404178929002277151;
                                        }
                                        match current_block_187 {
                                            7147782476509834402 => {}
                                            _ => {
                                                _real_arg = _real_arg.offset(1);
                                                _arg = _real_arg;
                                                if !zend_parse_arg_string(
                                                    _arg,
                                                    &raw mut cwd,
                                                    &raw mut cwd_len,
                                                    1 as ::core::ffi::c_int != 0,
                                                    _i,
                                                )
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_long
                                                    != 0
                                                {
                                                    _expected_type =
                                                        (if 1 as ::core::ffi::c_int != 0 {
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
                                                        if (_i > _num_args) as ::core::ffi::c_int
                                                            as ::core::ffi::c_long
                                                            != 0
                                                        {
                                                            current_block_187 = 7147782476509834402;
                                                        } else {
                                                            current_block_187 = 9838996637140935403;
                                                        }
                                                    } else {
                                                        current_block_187 = 9838996637140935403;
                                                    }
                                                    match current_block_187 {
                                                        7147782476509834402 => {}
                                                        _ => {
                                                            _real_arg = _real_arg.offset(1);
                                                            _arg = _real_arg;
                                                            if !zend_parse_arg_array_ht(
                                                                _arg,
                                                                &raw mut environment,
                                                                1 as ::core::ffi::c_int != 0,
                                                                0 as ::core::ffi::c_int != 0,
                                                                0 as ::core::ffi::c_int != 0,
                                                            )
                                                                as ::core::ffi::c_int
                                                                as ::core::ffi::c_long
                                                                != 0
                                                            {
                                                                _expected_type = (if 1
                                                                    as ::core::ffi::c_int
                                                                    != 0
                                                                {
                                                                    Z_EXPECTED_ARRAY_OR_NULL
                                                                        as ::core::ffi::c_int
                                                                } else {
                                                                    Z_EXPECTED_ARRAY
                                                                        as ::core::ffi::c_int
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
                                                                        current_block_187 =
                                                                            7147782476509834402;
                                                                    } else {
                                                                        current_block_187 =
                                                                            6644752249785531703;
                                                                    }
                                                                } else {
                                                                    current_block_187 =
                                                                        6644752249785531703;
                                                                }
                                                                match current_block_187 {
                                                                    7147782476509834402 => {}
                                                                    _ => {
                                                                        _real_arg =
                                                                            _real_arg.offset(1);
                                                                        _arg = _real_arg;
                                                                        if !zend_parse_arg_array(
                                                                            _arg,
                                                                            &raw mut other_options,
                                                                            1 as ::core::ffi::c_int
                                                                                != 0,
                                                                            0 as ::core::ffi::c_int
                                                                                != 0,
                                                                        )
                                                                            as ::core::ffi::c_int
                                                                            as ::core::ffi::c_long
                                                                            != 0
                                                                        {
                                                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                                                Z_EXPECTED_ARRAY_OR_NULL as ::core::ffi::c_int
                                                                            } else {
                                                                                Z_EXPECTED_ARRAY as ::core::ffi::c_int
                                                                            }) as zend_expected_type;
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
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if php_zend_type_core::flags_are_clear(_flags, ZEND_PARSE_PARAMS_QUIET) {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    memset(
        &raw mut env as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_process_env>() as size_t,
    );
    if php_zend_type_core::ptr_is_present(command_ht.is_null()) {
        let mut num_elems: uint32_t = zend_hash_num_elements(command_ht);
        if (php_zend_type_core::value_is_zero(num_elems)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            zend_argument_must_not_be_empty_error(1 as uint32_t);
            return;
        }
        command_str = get_command_from_array(command_ht, &raw mut argv, num_elems);
        if php_zend_type_core::ptr_is_absent(command_str.is_null()) {
            efree_argv(argv);
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        zend_string_addref(command_str as *mut zend_string);
    }
    if php_zend_type_core::ptr_is_present(environment.is_null()) {
        env = php_array_to_envp(environment);
    }
    descriptors = alloc_descriptor_array(descriptorspec);
    let mut __ht: *const HashTable = descriptorspec;
    let mut __h: zend_ulong = 0;
    let mut __key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut _idx: uint32_t = 0 as uint32_t;
    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
        ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
            (::core::mem::size_of::<Bucket>() as size_t)
                .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                .wrapping_div(HASH_FLAG_PACKED as size_t),
        ),
    );
    let mut __z_5: *mut zval = ((*__ht).c2rust_unnamed.arPacked as *mut ::core::ffi::c_char)
        .offset((_idx as size_t).wrapping_mul(_size) as isize)
        as *mut zval;
    let mut _count: uint32_t = (*__ht).nNumUsed.wrapping_sub(_idx);
    loop {
        if !(php_zend_type_core::value_is_positive(_count)) {
            current_block = 8291680902000829970;
            break;
        }
        let mut _z: *mut zval = __z_5;
        if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
            __z_5 = __z_5.offset(1);
            __h = _idx as zend_ulong;
            _idx = _idx.wrapping_add(1);
        } else {
            let mut _p: *mut Bucket = __z_5 as *mut Bucket;
            __z_5 = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
            __h = (*_p).h;
            __key = (*_p).key as *mut zend_string;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
        }
        if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            nindex = __h;
            str_index = __key;
            descitem = _z;
            if php_zend_type_core::ptr_is_present(str_index.is_null()) {
                zend_argument_value_error(
                    2 as uint32_t,
                    b"must be an integer indexed array\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 10817869515044274826;
                break;
            } else {
                (*descriptors.offset(ndesc as isize)).index = nindex as ::core::ffi::c_int;
                if (zval_get_type(descitem) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    descitem = &raw mut (*(*descitem).value.ref_0).val as *mut zval;
                }
                if zval_get_type(descitem) as ::core::ffi::c_int == IS_RESOURCE {
                    if set_proc_descriptor_from_resource(
                        descitem,
                        descriptors.offset(ndesc as isize) as *mut descriptorspec_item,
                        ndesc,
                    ) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        current_block = 10817869515044274826;
                        break;
                    }
                } else if zval_get_type(descitem) as ::core::ffi::c_int == IS_ARRAY {
                    if set_proc_descriptor_from_array(
                        (*descitem).value.arr,
                        descriptors,
                        ndesc,
                        nindex as ::core::ffi::c_int,
                        &raw mut pty_master_fd,
                        &raw mut pty_slave_fd,
                    ) as ::core::ffi::c_int
                        == FAILURE as ::core::ffi::c_int
                    {
                        current_block = 10817869515044274826;
                        break;
                    }
                } else {
                    zend_argument_value_error(
                        2 as uint32_t,
                        b"must only contain arrays and streams\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 10817869515044274826;
                    break;
                }
                ndesc += 1;
            }
        }
        _count = _count.wrapping_sub(1);
    }
    match current_block {
        8291680902000829970 => {
            factions = posix_spawn_file_actions_t {
                __allocated: 0,
                __used: 0,
                __actions: ::core::ptr::null_mut::<__spawn_action>(),
                __pad: [0; 16],
            };
            r = 0;
            posix_spawn_file_actions_init(&raw mut factions);
            if close_parentends_of_pipes(&raw mut factions, descriptors, ndesc)
                as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                posix_spawn_file_actions_destroy(&raw mut factions);
                current_block = 10817869515044274826;
            } else {
                if php_zend_type_core::ptr_is_present(cwd.is_null()) {
                    r = posix_spawn_file_actions_addchdir_np(&raw mut factions, cwd);
                    if r != 0 as ::core::ffi::c_int {
                        php_error_docref(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            E_WARNING,
                            b"posix_spawn_file_actions_addchdir_np() failed: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            strerror(r),
                        );
                    }
                }
                if php_zend_type_core::ptr_is_present(argv.is_null()) {
                    r = posix_spawnp(
                        &raw mut child,
                        &raw mut (*command_str).val as *mut ::core::ffi::c_char,
                        &raw mut factions,
                        ::core::ptr::null::<posix_spawnattr_t>(),
                        argv as *const *mut ::core::ffi::c_char,
                        (if php_zend_type_core::ptr_is_present(env.envarray.is_null()) {
                            env.envarray
                        } else {
                            environ
                        }) as *const *mut ::core::ffi::c_char,
                    );
                } else {
                    let fresh7: [*mut ::core::ffi::c_char; 4] = [
                        b"sh\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"-c\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        &raw mut (*command_str).val as *mut ::core::ffi::c_char,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    ];
                    r = posix_spawn(
                        &raw mut child,
                        b"/bin/sh\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut factions,
                        ::core::ptr::null::<posix_spawnattr_t>(),
                        &raw const fresh7 as *const *mut ::core::ffi::c_char,
                        if php_zend_type_core::ptr_is_present(env.envarray.is_null()) {
                            env.envarray
                        } else {
                            environ
                        },
                    );
                }
                posix_spawn_file_actions_destroy(&raw mut factions);
                if r != 0 as ::core::ffi::c_int {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"posix_spawn() failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
                        strerror(r),
                    );
                    current_block = 10817869515044274826;
                } else {
                    pipes = zend_try_array_init(pipes);
                    if php_zend_type_core::ptr_is_absent(pipes.is_null()) {
                        current_block = 10817869515044274826;
                    } else {
                        proc_0 = (if 0 != 0 {
                            if ::core::mem::size_of::<php_process_handle>() as usize <= 8 as usize {
                                _emalloc_8()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if ::core::mem::size_of::<php_process_handle>() as usize
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    ::core::mem::size_of::<php_process_handle>() as size_t
                                )
                            } else {
                                _emalloc_huge(::core::mem::size_of::<php_process_handle>() as size_t)
                            }
                        } else {
                            _emalloc(::core::mem::size_of::<php_process_handle>() as size_t)
                        }) as *mut php_process_handle;
                        (*proc_0).command =
                            zend_string_copy(command_str as *mut zend_string) as *mut zend_string;
                        (*proc_0).pipes = (if 0 != 0 {
                            if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 8 as usize
                            {
                                _emalloc_8()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 16 as usize
                            {
                                _emalloc_16()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 24 as usize
                            {
                                _emalloc_24()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 32 as usize
                            {
                                _emalloc_32()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 40 as usize
                            {
                                _emalloc_40()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 48 as usize
                            {
                                _emalloc_48()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 56 as usize
                            {
                                _emalloc_56()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 64 as usize
                            {
                                _emalloc_64()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 80 as usize
                            {
                                _emalloc_80()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 96 as usize
                            {
                                _emalloc_96()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 112 as usize
                            {
                                _emalloc_112()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 128 as usize
                            {
                                _emalloc_128()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 160 as usize
                            {
                                _emalloc_160()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 192 as usize
                            {
                                _emalloc_192()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 224 as usize
                            {
                                _emalloc_224()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 256 as usize
                            {
                                _emalloc_256()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 320 as usize
                            {
                                _emalloc_320()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 384 as usize
                            {
                                _emalloc_384()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 448 as usize
                            {
                                _emalloc_448()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 512 as usize
                            {
                                _emalloc_512()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 640 as usize
                            {
                                _emalloc_640()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 768 as usize
                            {
                                _emalloc_768()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 896 as usize
                            {
                                _emalloc_896()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 1024 as usize
                            {
                                _emalloc_1024()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 1280 as usize
                            {
                                _emalloc_1280()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 1536 as usize
                            {
                                _emalloc_1536()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 1792 as usize
                            {
                                _emalloc_1792()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 2048 as usize
                            {
                                _emalloc_2048()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 2560 as usize
                            {
                                _emalloc_2560()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= 3072 as usize
                            {
                                _emalloc_3072()
                            } else if (::core::mem::size_of::<*mut zend_resource>() as usize)
                                .wrapping_mul(ndesc as usize)
                                <= ZEND_MM_MAX_LARGE_SIZE
                            {
                                _emalloc_large(
                                    (::core::mem::size_of::<*mut zend_resource>() as size_t)
                                        .wrapping_mul(ndesc as size_t),
                                )
                            } else {
                                _emalloc_huge(
                                    (::core::mem::size_of::<*mut zend_resource>() as size_t)
                                        .wrapping_mul(ndesc as size_t),
                                )
                            }
                        } else {
                            _emalloc(
                                (::core::mem::size_of::<*mut zend_resource>() as size_t)
                                    .wrapping_mul(ndesc as size_t),
                            )
                        }) as *mut *mut zend_resource;
                        (*proc_0).npipes = ndesc;
                        (*proc_0).child = child;
                        (*proc_0).env = env;
                        (*proc_0).has_cached_exit_wait_status = php_zend_type_core::value_is_nonzero(false_0);
                        i = 0 as ::core::ffi::c_int;
                        while i < ndesc {
                            let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
                            close((*descriptors.offset(i as isize)).childend as ::core::ffi::c_int);
                            if (*descriptors.offset(i as isize)).type_0 as ::core::ffi::c_uint
                                == DESCRIPTOR_TYPE_PIPE as ::core::ffi::c_int as ::core::ffi::c_uint
                            {
                                let mut mode_string: *mut ::core::ffi::c_char =
                                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                                match (*descriptors.offset(i as isize)).mode_flags {
                                    O_WRONLY => {
                                        mode_string = b"w\0" as *const u8
                                            as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char;
                                    }
                                    O_RDONLY => {
                                        mode_string = b"r\0" as *const u8
                                            as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char;
                                    }
                                    O_RDWR => {
                                        mode_string = b"r+\0" as *const u8
                                            as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char;
                                    }
                                    _ => {}
                                }
                                stream = _php_stream_fopen_from_fd(
                                    (*descriptors.offset(i as isize)).parentend
                                        as ::core::ffi::c_int,
                                    mode_string,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                    php_zend_type_core::value_is_nonzero(false_0),
                                );
                            } else if (*descriptors.offset(i as isize)).type_0
                                as ::core::ffi::c_uint
                                == DESCRIPTOR_TYPE_SOCKET as ::core::ffi::c_int
                                    as ::core::ffi::c_uint
                            {
                                stream = _php_stream_sock_open_from_socket(
                                    (*descriptors.offset(i as isize)).parentend,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                            } else {
                                let ref mut fresh8 = *(*proc_0).pipes.offset(i as isize);
                                *fresh8 = ::core::ptr::null_mut::<zend_resource>();
                            }
                            if php_zend_type_core::ptr_is_present(stream.is_null()) {
                                let mut retfp: zval = _zval_struct {
                                    value: _zend_value { lval: 0 },
                                    u1: C2RustUnnamed_0 { type_info: 0 },
                                    u2: C2RustUnnamed { next: 0 },
                                };
                                (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
                                let mut __z_6: *mut zval = &raw mut retfp;
                                (*__z_6).value.res = (*stream).res;
                                (*__z_6).u1.type_info = IS_RESOURCE_EX as uint32_t;
                                (*stream).set___exposed(1 as uint16_t as uint16_t);
                                add_index_zval(
                                    pipes,
                                    (*descriptors.offset(i as isize)).index as zend_ulong,
                                    &raw mut retfp,
                                );
                                let ref mut fresh9 = *(*proc_0).pipes.offset(i as isize);
                                *fresh9 = retfp.value.res;
                                zval_addref_p(&raw mut retfp);
                            }
                            i += 1;
                        }
                        let mut __z_7: *mut zval = return_value;
                        (*__z_7).value.res = zend_register_resource(
                            proc_0 as *mut ::core::ffi::c_void,
                            le_proc_open,
                        );
                        (*__z_7).u1.type_info = IS_RESOURCE_EX as uint32_t;
                        current_block = 7523553576683964919;
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        10817869515044274826 => {
            _php_free_envp(env);
            if php_zend_type_core::ptr_is_present(descriptors.is_null()) {
                close_all_descriptors(descriptors, ndesc);
            }
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
        }
        _ => {}
    }
    zend_string_release_ex(command_str as *mut zend_string, php_zend_type_core::value_is_nonzero(false_0));
    efree_argv(argv);
    if pty_master_fd != -(1 as ::core::ffi::c_int) {
        close(pty_master_fd);
    }
    if pty_slave_fd != -(1 as ::core::ffi::c_int) {
        close(pty_slave_fd);
    }
    if php_zend_type_core::ptr_is_present(descriptors.is_null()) {
        _efree(descriptors as *mut ::core::ffi::c_void);
    }
}
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const O_WRONLY: ::core::ffi::c_int = 0o1 as ::core::ffi::c_int;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_INVALID_FD: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const WNOHANG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WUNTRACED: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
