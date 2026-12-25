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
pub struct __dirstream {
    _private: [u8; 0],
}

extern "C" {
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fdopen(__fd: ::core::ffi::c_int, __modes: *const ::core::ffi::c_char) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn ftell(__stream: *mut FILE) -> ::core::ffi::c_long;
    fn feof(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn pclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    fn add_assoc_bool_ex(arg: *mut zval, key: *const ::core::ffi::c_char, key_len: size_t, b: bool);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(s: *const ::core::ffi::c_char, length: size_t) -> *mut ::core::ffi::c_char;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn access(__name: *const ::core::ffi::c_char, __type: ::core::ffi::c_int)
        -> ::core::ffi::c_int;
    fn lseek(__fd: ::core::ffi::c_int, __offset: __off_t, __whence: ::core::ffi::c_int) -> __off_t;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn read(__fd: ::core::ffi::c_int, __buf: *mut ::core::ffi::c_void, __nbytes: size_t)
        -> ssize_t;
    fn write(__fd: ::core::ffi::c_int, __buf: *const ::core::ffi::c_void, __n: size_t) -> ssize_t;
    fn chown(
        __file: *const ::core::ffi::c_char,
        __owner: __uid_t,
        __group: __gid_t,
    ) -> ::core::ffi::c_int;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rmdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fsync(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn ftruncate(__fd: ::core::ffi::c_int, __length: __off_t) -> ::core::ffi::c_int;
    fn fdatasync(__fildes: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    fn lstat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn chmod(__file: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn umask(__mask: __mode_t) -> __mode_t;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_get_executed_filename_ex() -> *mut zend_string;
    fn zend_is_executing() -> bool;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn php_error_docref1(
        docref: *const ::core::ffi::c_char,
        param1: *const ::core::ffi::c_char,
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
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _php_stream_alloc(
        ops: *const php_stream_ops,
        abstract_0: *mut ::core::ffi::c_void,
        persistent_id: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut php_stream;
    fn php_stream_from_persistent_id(
        persistent_id: *const ::core::ffi::c_char,
        stream: *mut *mut php_stream,
    ) -> ::core::ffi::c_int;
    fn _php_stream_free(
        stream: *mut php_stream,
        close_options: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn _php_stream_cast(
        stream: *mut php_stream,
        castas: ::core::ffi::c_int,
        ret: *mut *mut ::core::ffi::c_void,
        show_err: ::core::ffi::c_int,
    ) -> zend_result;
    fn php_stream_wrapper_log_error(
        wrapper: *const php_stream_wrapper,
        options: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn php_get_uid_by_name(name: *const ::core::ffi::c_char, uid: *mut uid_t)
        -> ::core::ffi::c_int;
    fn php_get_gid_by_name(name: *const ::core::ffi::c_char, gid: *mut gid_t)
        -> ::core::ffi::c_int;
    static php_glob_stream_wrapper: php_stream_wrapper;
    fn expand_filepath(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn expand_filepath_with_mode(
        filepath: *const ::core::ffi::c_char,
        real_path: *mut ::core::ffi::c_char,
        relative_to: *const ::core::ffi::c_char,
        relative_to_len: size_t,
        use_realpath: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn php_check_open_basedir(path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn php_check_open_basedir_ex(
        path: *const ::core::ffi::c_char,
        warn: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn utime(
        __file: *const ::core::ffi::c_char,
        __file_times: *const utimbuf,
    ) -> ::core::ffi::c_int;
    fn closedir(__dirp: *mut DIR) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
    fn rewinddir(__dirp: *mut DIR);
    fn php_socket_strerror(
        err: ::core::ffi::c_long,
        buf: *mut ::core::ffi::c_char,
        bufsize: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn php_open_temporary_fd(
        dir: *const ::core::ffi::c_char,
        pfx: *const ::core::ffi::c_char,
        opened_path_p: *mut *mut zend_string,
    ) -> ::core::ffi::c_int;
    fn php_copy_file(
        src: *const ::core::ffi::c_char,
        dest: *const ::core::ffi::c_char,
    ) -> zend_result;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn flock(__fd: ::core::ffi::c_int, __operation: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn php_clear_stat_cache(
        clear_realpath_cache: bool,
        filename: *const ::core::ffi::c_char,
        filename_len: size_t,
    );
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    fn php_stream_mode_sanitize_fdopen_fopencookie(
        stream: *mut php_stream,
        result: *mut ::core::ffi::c_char,
    );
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
pub type mode_t = __mode_t;
pub type uid_t = __uid_t;
pub type ssize_t = isize;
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
pub type ptrdiff_t = isize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_stream_dirent {
    pub d_name: [::core::ffi::c_char; 4096],
    pub d_type: ::core::ffi::c_uchar,
}
pub type php_stream_dirent = _php_stream_dirent;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stdio_stream_data {
    pub file: *mut FILE,
    pub fd: ::core::ffi::c_int,
    pub is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved:
        [u8; 4],
    pub lock_flag: ::core::ffi::c_int,
    pub temp_name: *mut zend_string,
    pub last_mapped_addr: *mut ::core::ffi::c_char,
    pub last_mapped_len: size_t,
    pub sb: zend_stat_t,
}
pub const PHP_STREAM_MMAP_UNMAP: C2RustUnnamed_15 = 2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_stream_mmap_range {
    pub offset: size_t,
    pub length: size_t,
    pub mode: php_stream_mmap_access_t,
    pub mapped: *mut ::core::ffi::c_char,
}
pub type php_stream_mmap_access_t = ::core::ffi::c_uint;
pub const PHP_STREAM_MAP_MODE_SHARED_READWRITE: php_stream_mmap_access_t = 3;
pub const PHP_STREAM_MAP_MODE_SHARED_READONLY: php_stream_mmap_access_t = 2;
pub const PHP_STREAM_MAP_MODE_READWRITE: php_stream_mmap_access_t = 1;
pub const PHP_STREAM_MAP_MODE_READONLY: php_stream_mmap_access_t = 0;
pub const PHP_STREAM_MMAP_MAP_RANGE: C2RustUnnamed_15 = 1;
pub const PHP_STREAM_MMAP_SUPPORTED: C2RustUnnamed_15 = 0;
pub type php_socket_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct utimbuf {
    pub actime: __time_t,
    pub modtime: __time_t,
}
pub type DIR = __dirstream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_SHARED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAP_PRIVATE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const _IOLBF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const _IONBF: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BUFSIZ: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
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
pub const PHP_STREAM_FLAG_NO_SEEK: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_STREAM_FLAG_SUPPRESS_ERRORS: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_STREAM_PERSISTENT_SUCCESS: ::core::ffi::c_int = 0;
pub const PHP_STREAM_PERSISTENT_FAILURE: ::core::ffi::c_int = 1;
pub const PHP_STREAM_FREE_CALL_DTOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_RELEASE_STREAM: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_FREE_CLOSE: ::core::ffi::c_int =
    PHP_STREAM_FREE_CALL_DTOR | PHP_STREAM_FREE_RELEASE_STREAM;
pub const PHP_STREAM_MKDIR_RECURSIVE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_URL_STAT_LINK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_URL_STAT_QUIET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_URL_STAT_IGNORE_OPEN_BASEDIR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_BLOCKING: ::core::ffi::c_int = 1;
pub const PHP_STREAM_OPTION_WRITE_BUFFER: ::core::ffi::c_int = 3;
pub const PHP_STREAM_BUFFER_NONE: ::core::ffi::c_int = 0;
pub const PHP_STREAM_BUFFER_LINE: ::core::ffi::c_int = 1;
pub const PHP_STREAM_BUFFER_FULL: ::core::ffi::c_int = 2;
pub const PHP_STREAM_OPTION_LOCKING: ::core::ffi::c_int = 6;
pub const PHP_STREAM_LOCK_SUPPORTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_MMAP_API: ::core::ffi::c_int = 9;
pub const PHP_STREAM_OPTION_TRUNCATE_API: ::core::ffi::c_int = 10;
pub const PHP_STREAM_TRUNCATE_SUPPORTED: ::core::ffi::c_int = 0;
pub const PHP_STREAM_TRUNCATE_SET_SIZE: ::core::ffi::c_int = 1;
pub const PHP_STREAM_OPTION_META_DATA_API: ::core::ffi::c_int = 11;
pub const PHP_STREAM_OPTION_SYNC_API: ::core::ffi::c_int = 14;
pub const PHP_STREAM_SYNC_SUPPORTED: ::core::ffi::c_int = 0;
pub const PHP_STREAM_SYNC_FSYNC: ::core::ffi::c_int = 1;
pub const PHP_STREAM_SYNC_FDSYNC: ::core::ffi::c_int = 2;
pub const PHP_STREAM_OPTION_RETURN_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PHP_STREAM_OPTION_RETURN_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_STREAM_OPTION_RETURN_NOTIMPL: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_STREAM_AS_STDIO: ::core::ffi::c_int = 0;
pub const PHP_STREAM_AS_FD: ::core::ffi::c_int = 1;
pub const PHP_STREAM_AS_FD_FOR_SELECT: ::core::ffi::c_int = 3;
pub const REPORT_ERRORS: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const STREAM_OPEN_FOR_INCLUDE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const STREAM_DISABLE_OPEN_BASEDIR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const STREAM_OPEN_PERSISTENT: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const STREAM_USE_GLOB_DIR_OPEN: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const STREAM_ASSUME_REALPATH: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const STREAM_USE_BLOCKING_PIPE: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const PHP_STREAM_META_TOUCH: ::core::ffi::c_int = 1;
pub const PHP_STREAM_META_OWNER_NAME: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PHP_STREAM_META_OWNER: ::core::ffi::c_int = 3;
pub const PHP_STREAM_META_GROUP_NAME: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const PHP_STREAM_META_GROUP: ::core::ffi::c_int = 5;
pub const PHP_STREAM_META_ACCESS: ::core::ffi::c_int = 6;
#[no_mangle]
pub unsafe extern "C" fn php_stream_parse_fopen_modes(
    mut mode: *const ::core::ffi::c_char,
    mut open_flags: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut flags: ::core::ffi::c_int = 0;
    match *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
        114 => {
            flags = 0 as ::core::ffi::c_int;
        }
        119 => {
            flags = O_TRUNC | O_CREAT;
        }
        97 => {
            flags = O_CREAT | O_APPEND;
        }
        120 => {
            flags = O_CREAT | O_EXCL;
        }
        99 => {
            flags = O_CREAT;
        }
        _ => return FAILURE as ::core::ffi::c_int,
    }
    if !strchr(mode, '+' as i32).is_null() {
        flags |= O_RDWR;
    } else if php_zend_type_core::value_is_nonzero(flags) {
        flags |= O_WRONLY;
    } else {
        flags |= O_RDONLY;
    }
    if !strchr(mode, 'e' as i32).is_null() {
        flags |= O_CLOEXEC;
    }
    if !strchr(mode, 'n' as i32).is_null() {
        flags |= O_NONBLOCK;
    }
    *open_flags = flags;
    return SUCCESS as ::core::ffi::c_int;
}
unsafe extern "C" fn do_fstat(
    mut d: *mut php_stdio_stream_data,
    mut force: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*d).cached_fstat() == 0 || php_zend_type_core::value_is_nonzero(force) && (*d).no_forced_fstat() == 0 {
        let mut fd: ::core::ffi::c_int = 0;
        let mut r: ::core::ffi::c_int = 0;
        fd = if php_zend_type_core::ptr_is_present((*d).file.is_null()) {
            fileno((*d).file)
        } else {
            (*d).fd
        };
        r = fstat(fd, &raw mut (*d).sb);
        (*d).set_cached_fstat(
            (r == 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_uint
                as ::core::ffi::c_uint,
        );
        return r;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn _php_stream_fopen_from_fd_int(
    mut fd: ::core::ffi::c_int,
    mut mode: *const ::core::ffi::c_char,
    mut persistent_id: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut self_0: *mut php_stdio_stream_data = ::core::ptr::null_mut::<php_stdio_stream_data>();
    self_0 = (if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        __zend_malloc(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
    } else if 0 != 0 {
        if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
    }) as *mut php_stdio_stream_data;
    memset(
        self_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stdio_stream_data>() as size_t,
    );
    (*self_0).file = ::core::ptr::null_mut::<FILE>();
    (*self_0).set_is_seekable(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).set_is_pipe(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).lock_flag = LOCK_UN;
    (*self_0).set_is_process_pipe(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).temp_name = ::core::ptr::null_mut::<zend_string>();
    (*self_0).fd = fd;
    return _php_stream_alloc(
        &raw mut php_stream_stdio_ops,
        self_0 as *mut ::core::ffi::c_void,
        persistent_id,
        mode,
    );
}
unsafe extern "C" fn _php_stream_fopen_from_file_int(
    mut file: *mut FILE,
    mut mode: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut self_0: *mut php_stdio_stream_data = ::core::ptr::null_mut::<php_stdio_stream_data>();
    self_0 = (if 0 != 0 {
        if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
    }) as *mut php_stdio_stream_data;
    memset(
        self_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stdio_stream_data>() as size_t,
    );
    (*self_0).file = file;
    (*self_0).set_is_seekable(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).set_is_pipe(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).lock_flag = LOCK_UN;
    (*self_0).set_is_process_pipe(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).temp_name = ::core::ptr::null_mut::<zend_string>();
    (*self_0).fd = fileno(file);
    return _php_stream_alloc(
        &raw mut php_stream_stdio_ops,
        self_0 as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        mode,
    );
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_temporary_file(
    mut dir: *const ::core::ffi::c_char,
    mut pfx: *const ::core::ffi::c_char,
    mut opened_path_ptr: *mut *mut zend_string,
) -> *mut php_stream {
    let mut opened_path: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut fd: ::core::ffi::c_int = 0;
    fd = php_open_temporary_fd(dir, pfx, &raw mut opened_path);
    if fd != -(1 as ::core::ffi::c_int) {
        let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
        if php_zend_type_core::ptr_is_present(opened_path_ptr.is_null()) {
            *opened_path_ptr = opened_path;
        }
        stream = _php_stream_fopen_from_fd_int(
            fd,
            b"r+b\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if php_zend_type_core::ptr_is_present(stream.is_null()) {
            let mut self_0: *mut php_stdio_stream_data =
                (*stream).abstract_0 as *mut php_stdio_stream_data;
            (*stream).wrapper = &raw mut php_plain_files_wrapper;
            (*stream).orig_path = _estrndup(
                &raw mut (*opened_path).val as *mut ::core::ffi::c_char,
                (*opened_path).len,
            );
            (*self_0).temp_name = opened_path;
            (*self_0).lock_flag = LOCK_UN;
            return stream;
        }
        close(fd);
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Unable to allocate stream\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    return ::core::ptr::null_mut::<php_stream>();
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_tmpfile(
    mut dummy: ::core::ffi::c_int,
) -> *mut php_stream {
    return _php_stream_fopen_temporary_file(
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"php\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<*mut zend_string>(),
    );
}
unsafe extern "C" fn detect_is_seekable(mut self_0: *mut php_stdio_stream_data) {
    if (*self_0).fd >= 0 as ::core::ffi::c_int
        && do_fstat(self_0, 0 as ::core::ffi::c_int) == 0 as ::core::ffi::c_int
    {
        if (*self_0).sb.st_mode & __S_IFMT as __mode_t == 0o20000 as __mode_t {
            if gnu_dev_major((*self_0).sb.st_rdev) == 1 as ::core::ffi::c_uint {
                let mut m: ::core::ffi::c_uint = gnu_dev_minor((*self_0).sb.st_rdev);
                (*self_0).set_is_seekable(
                    (m == 1 as ::core::ffi::c_uint
                        || m == 2 as ::core::ffi::c_uint
                        || m == 3 as ::core::ffi::c_uint
                        || m == 4 as ::core::ffi::c_uint
                        || m == 5 as ::core::ffi::c_uint
                        || m == 7 as ::core::ffi::c_uint) as ::core::ffi::c_int
                        as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            } else {
                (*self_0).set_is_seekable(false_0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            }
        } else {
            (*self_0).set_is_seekable(
                !((*self_0).sb.st_mode & __S_IFMT as __mode_t == 0o10000 as __mode_t)
                    as ::core::ffi::c_int as ::core::ffi::c_uint
                    as ::core::ffi::c_uint,
            );
        }
        (*self_0).set_is_pipe(
            ((*self_0).sb.st_mode & __S_IFMT as __mode_t == 0o10000 as __mode_t)
                as ::core::ffi::c_int as ::core::ffi::c_uint as ::core::ffi::c_uint,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_from_fd(
    mut fd: ::core::ffi::c_int,
    mut mode: *const ::core::ffi::c_char,
    mut persistent_id: *const ::core::ffi::c_char,
    mut zero_position: bool,
) -> *mut php_stream {
    let mut stream: *mut php_stream = _php_stream_fopen_from_fd_int(fd, mode, persistent_id);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut self_0: *mut php_stdio_stream_data =
            (*stream).abstract_0 as *mut php_stdio_stream_data;
        detect_is_seekable(self_0);
        if (*self_0).is_seekable() == 0 {
            (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
            (*stream).position = -(1 as ::core::ffi::c_int) as zend_off_t;
        } else if zero_position {
            (*stream).position = 0 as zend_off_t;
        } else {
            (*stream).position = lseek((*self_0).fd, 0 as __off_t, SEEK_CUR) as zend_off_t;
            if (*stream).position == -(1 as ::core::ffi::c_int) as zend_off_t
                && *__errno_location() == ESPIPE
            {
                (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
                (*self_0).set_is_seekable(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            }
        }
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_from_file(
    mut file: *mut FILE,
    mut mode: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut stream: *mut php_stream = _php_stream_fopen_from_file_int(file, mode);
    if php_zend_type_core::ptr_is_present(stream.is_null()) {
        let mut self_0: *mut php_stdio_stream_data =
            (*stream).abstract_0 as *mut php_stdio_stream_data;
        detect_is_seekable(self_0);
        if (*self_0).is_seekable() == 0 {
            (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
            (*stream).position = -(1 as ::core::ffi::c_int) as zend_off_t;
        } else {
            (*stream).position = ftell(file) as zend_off_t;
        }
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_from_pipe(
    mut file: *mut FILE,
    mut mode: *const ::core::ffi::c_char,
) -> *mut php_stream {
    let mut self_0: *mut php_stdio_stream_data = ::core::ptr::null_mut::<php_stdio_stream_data>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    self_0 = (if 0 != 0 {
        if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<php_stdio_stream_data>() as usize <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<php_stdio_stream_data>() as size_t)
    }) as *mut php_stdio_stream_data;
    memset(
        self_0 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<php_stdio_stream_data>() as size_t,
    );
    (*self_0).file = file;
    (*self_0).set_is_seekable(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).set_is_pipe(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).lock_flag = LOCK_UN;
    (*self_0).set_is_process_pipe(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*self_0).fd = fileno(file);
    (*self_0).temp_name = ::core::ptr::null_mut::<zend_string>();
    stream = _php_stream_alloc(
        &raw mut php_stream_stdio_ops,
        self_0 as *mut ::core::ffi::c_void,
        ::core::ptr::null::<::core::ffi::c_char>(),
        mode,
    );
    (*stream).flags |= PHP_STREAM_FLAG_NO_SEEK as uint32_t;
    return stream;
}
unsafe extern "C" fn php_stdiop_write(
    mut stream: *mut php_stream,
    mut buf: *const ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    let mut bytes_written: ssize_t = 0;
    if (*data).fd >= 0 as ::core::ffi::c_int {
        bytes_written = write((*data).fd, buf as *const ::core::ffi::c_void, count);
        if php_zend_type_core::value_is_negative(bytes_written) {
            if *__errno_location() == EAGAIN {
                return 0 as ssize_t;
            }
            if *__errno_location() == EINTR {
                return bytes_written;
            }
            if php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_SUPPRESS_ERRORS as uint32_t) {
                let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"Write of %zu bytes failed with errno=%d %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    count,
                    *__errno_location(),
                    php_socket_strerror(
                        *__errno_location() as ::core::ffi::c_long,
                        &raw mut errstr as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                    ),
                );
            }
        }
    } else {
        bytes_written = fwrite(
            buf as *const ::core::ffi::c_void,
            1 as size_t,
            count,
            (*data).file,
        ) as ssize_t;
    }
    if executor_globals.active {
        php_clear_stat_cache(
            0 as ::core::ffi::c_int != 0,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    }
    return bytes_written;
}
unsafe extern "C" fn php_stdiop_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    let mut ret: ssize_t = 0;
    if (*data).fd >= 0 as ::core::ffi::c_int {
        ret = read((*data).fd, buf as *mut ::core::ffi::c_void, count);
        if ret as size_t == -(1 as ::core::ffi::c_int) as size_t && *__errno_location() == EINTR {
            ret = read((*data).fd, buf as *mut ::core::ffi::c_void, count);
        }
        if php_zend_type_core::value_is_negative(ret) {
            if *__errno_location() == EAGAIN {
                ret = 0 as ssize_t;
            } else if !(*__errno_location() == EINTR) {
                if php_zend_type_core::flags_are_clear((*stream).flags, PHP_STREAM_FLAG_SUPPRESS_ERRORS as uint32_t) {
                    let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_NOTICE,
                        b"Read of %zu bytes failed with errno=%d %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        count,
                        *__errno_location(),
                        php_socket_strerror(
                            *__errno_location() as ::core::ffi::c_long,
                            &raw mut errstr as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        ),
                    );
                }
                if *__errno_location() != EBADF {
                    (*stream).set_eof(1 as uint16_t as uint16_t);
                }
            }
        } else if php_zend_type_core::value_is_zero(ret) {
            (*stream).set_eof(1 as uint16_t as uint16_t);
        }
    } else {
        ret = fread(
            buf as *mut ::core::ffi::c_void,
            1 as size_t,
            count,
            (*data).file,
        ) as ssize_t;
        (*stream).set_eof(feof((*data).file) as uint16_t as uint16_t);
    }
    if executor_globals.active {
        php_clear_stat_cache(
            0 as ::core::ffi::c_int != 0,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
        );
    }
    return ret;
}
unsafe extern "C" fn php_stdiop_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    if php_zend_type_core::ptr_is_present((*data).last_mapped_addr.is_null()) {
        munmap(
            (*data).last_mapped_addr as *mut ::core::ffi::c_void,
            (*data).last_mapped_len,
        );
        (*data).last_mapped_addr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::value_is_nonzero(close_handle) {
        if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
            if (*data).is_process_pipe() != 0 {
                *__errno_location() = 0 as ::core::ffi::c_int;
                ret = pclose((*data).file);
                if ret & 0x7f as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    ret = (ret & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
                }
            } else {
                ret = fclose((*data).file);
                (*data).file = ::core::ptr::null_mut::<FILE>();
            }
        } else if (*data).fd != -(1 as ::core::ffi::c_int) {
            ret = close((*data).fd);
            (*data).fd = -(1 as ::core::ffi::c_int);
        } else {
            return 0 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present((*data).temp_name.is_null()) {
            unlink(&raw mut (*(*data).temp_name).val as *mut ::core::ffi::c_char);
            zend_string_release_ex(
                (*data).temp_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            (*data).temp_name = ::core::ptr::null_mut::<zend_string>();
        }
    } else {
        ret = 0 as ::core::ffi::c_int;
        (*data).file = ::core::ptr::null_mut::<FILE>();
        (*data).fd = -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_nonzero((*stream).is_persistent() as ::core::ffi::c_int) {
        free(data as *mut ::core::ffi::c_void);
    } else {
        _efree(data as *mut ::core::ffi::c_void);
    };
    return ret;
}
unsafe extern "C" fn php_stdiop_flush(mut stream: *mut php_stream) -> ::core::ffi::c_int {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
        if executor_globals.active {
            php_clear_stat_cache(
                0 as ::core::ffi::c_int != 0,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
        }
        return fflush((*data).file);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_stdiop_sync(
    mut stream: *mut php_stream,
    mut dataonly: bool,
) -> ::core::ffi::c_int {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fd: ::core::ffi::c_int = 0;
    if _php_stream_cast(
        stream,
        0 as ::core::ffi::c_int,
        &raw mut fp as *mut *mut ::core::ffi::c_void,
        0x8 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_stdiop_flush(stream) == 0 as ::core::ffi::c_int {
        fd = if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
            fileno((*data).file)
        } else {
            (*data).fd
        };
        if dataonly {
            return fdatasync(fd);
        } else {
            return fsync(fd);
        }
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn php_stdiop_seek(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffset: *mut zend_off_t,
) -> ::core::ffi::c_int {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    let mut ret: ::core::ffi::c_int = 0;
    if (*data).is_seekable() == 0 {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Cannot seek on this stream\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*data).fd >= 0 as ::core::ffi::c_int {
        let mut result: zend_off_t = 0;
        result = lseek((*data).fd, offset as __off_t, whence) as zend_off_t;
        if result == -(1 as ::core::ffi::c_int) as zend_off_t {
            return -(1 as ::core::ffi::c_int);
        }
        *newoffset = result;
        return 0 as ::core::ffi::c_int;
    } else {
        ret = fseek((*data).file, offset as ::core::ffi::c_long, whence);
        *newoffset = ftell((*data).file) as zend_off_t;
        return ret;
    };
}
unsafe extern "C" fn php_stdiop_cast(
    mut stream: *mut php_stream,
    mut castas: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut fd: php_socket_t = 0;
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    match castas {
        PHP_STREAM_AS_STDIO => {
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                if php_zend_type_core::ptr_is_absent((*data).file.is_null()) {
                    let mut fixed_mode: [::core::ffi::c_char; 5] = [0; 5];
                    php_stream_mode_sanitize_fdopen_fopencookie(
                        stream,
                        &raw mut fixed_mode as *mut ::core::ffi::c_char,
                    );
                    (*data).file =
                        fdopen((*data).fd, &raw mut fixed_mode as *mut ::core::ffi::c_char);
                    if php_zend_type_core::ptr_is_absent((*data).file.is_null()) {
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                let ref mut fresh0 = *(ret as *mut *mut FILE);
                *fresh0 = (*data).file;
                (*data).fd = SOCK_ERR;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        PHP_STREAM_AS_FD_FOR_SELECT => {
            fd = (if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
                fileno((*data).file)
            } else {
                (*data).fd
            }) as php_socket_t;
            if SOCK_ERR == fd {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                *(ret as *mut php_socket_t) = fd;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        PHP_STREAM_AS_FD => {
            fd = (if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
                fileno((*data).file)
            } else {
                (*data).fd
            }) as php_socket_t;
            if SOCK_ERR == fd {
                return FAILURE as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
                fflush((*data).file);
            }
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                *(ret as *mut php_socket_t) = fd;
            }
            return SUCCESS as ::core::ffi::c_int;
        }
        _ => return FAILURE as ::core::ffi::c_int,
    };
}
unsafe extern "C" fn php_stdiop_stat(
    mut stream: *mut php_stream,
    mut ssb: *mut php_stream_statbuf,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    ret = do_fstat(data, 1 as ::core::ffi::c_int);
    if ret == 0 as ::core::ffi::c_int {
        memcpy(
            &raw mut (*ssb).sb as *mut ::core::ffi::c_void,
            &raw mut (*data).sb as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_stat_t>() as size_t,
        );
    }
    return ret;
}
unsafe extern "C" fn php_stdiop_set_option(
    mut stream: *mut php_stream,
    mut option: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
    mut ptrparam: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut data: *mut php_stdio_stream_data = (*stream).abstract_0 as *mut php_stdio_stream_data;
    let mut size: size_t = 0;
    let mut fd: ::core::ffi::c_int = 0;
    let mut flags: ::core::ffi::c_int = 0;
    let mut oldval: ::core::ffi::c_int = 0;
    fd = if php_zend_type_core::ptr_is_present((*data).file.is_null()) {
        fileno((*data).file)
    } else {
        (*data).fd
    };
    match option {
        PHP_STREAM_OPTION_BLOCKING => {
            if fd == -(1 as ::core::ffi::c_int) {
                return -(1 as ::core::ffi::c_int);
            }
            flags = fcntl(fd, F_GETFL, 0 as ::core::ffi::c_int);
            oldval = if php_zend_type_core::flags_any_set(flags, O_NONBLOCK) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            };
            if php_zend_type_core::value_is_nonzero(value) {
                flags &= !O_NONBLOCK;
            } else {
                flags |= O_NONBLOCK;
            }
            if -(1 as ::core::ffi::c_int) == fcntl(fd, F_SETFL, flags) {
                return -(1 as ::core::ffi::c_int);
            }
            return oldval;
        }
        PHP_STREAM_OPTION_WRITE_BUFFER => {
            if php_zend_type_core::ptr_is_absent((*data).file.is_null()) {
                return -(1 as ::core::ffi::c_int);
            }
            if php_zend_type_core::ptr_is_present(ptrparam.is_null()) {
                size = *(ptrparam as *mut size_t);
            } else {
                size = BUFSIZ as size_t;
            }
            match value {
                PHP_STREAM_BUFFER_NONE => {
                    return setvbuf(
                        (*data).file,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        _IONBF,
                        0 as size_t,
                    );
                }
                PHP_STREAM_BUFFER_LINE => {
                    return setvbuf(
                        (*data).file,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        _IOLBF,
                        size,
                    );
                }
                PHP_STREAM_BUFFER_FULL => {
                    return setvbuf(
                        (*data).file,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                        _IOFBF,
                        size,
                    );
                }
                _ => return -(1 as ::core::ffi::c_int),
            }
        }
        PHP_STREAM_OPTION_LOCKING => {
            if fd == -(1 as ::core::ffi::c_int) {
                return -(1 as ::core::ffi::c_int);
            }
            if ptrparam as uintptr_t == PHP_STREAM_LOCK_SUPPORTED as uintptr_t {
                return 0 as ::core::ffi::c_int;
            }
            if flock(fd, value) == 0 {
                (*data).lock_flag = value;
                return 0 as ::core::ffi::c_int;
            } else {
                return -(1 as ::core::ffi::c_int);
            }
        }
        PHP_STREAM_OPTION_MMAP_API => {
            let mut range: *mut php_stream_mmap_range = ptrparam as *mut php_stream_mmap_range;
            let mut prot: ::core::ffi::c_int = 0;
            let mut flags_0: ::core::ffi::c_int = 0;
            match value {
                0 => {
                    return if fd == -(1 as ::core::ffi::c_int) {
                        PHP_STREAM_OPTION_RETURN_ERR
                    } else {
                        PHP_STREAM_OPTION_RETURN_OK
                    };
                }
                1 => {
                    if do_fstat(data, 1 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
                        return PHP_STREAM_OPTION_RETURN_ERR;
                    }
                    if (*range).offset > (*data).sb.st_size as size_t {
                        (*range).offset = (*data).sb.st_size as size_t;
                    }
                    if php_zend_type_core::value_is_zero((*range).length)
                        || (*range).length
                            > ((*data).sb.st_size as size_t).wrapping_sub((*range).offset)
                    {
                        (*range).length =
                            ((*data).sb.st_size as size_t).wrapping_sub((*range).offset);
                    }
                    match (*range).mode as ::core::ffi::c_uint {
                        0 => {
                            prot = PROT_READ;
                            flags_0 = MAP_PRIVATE;
                        }
                        1 => {
                            prot = PROT_READ | PROT_WRITE;
                            flags_0 = MAP_PRIVATE;
                        }
                        2 => {
                            prot = PROT_READ;
                            flags_0 = MAP_SHARED;
                        }
                        3 => {
                            prot = PROT_READ | PROT_WRITE;
                            flags_0 = MAP_SHARED;
                        }
                        _ => return PHP_STREAM_OPTION_RETURN_ERR,
                    }
                    (*range).mapped = mmap(
                        NULL,
                        (*range).length,
                        prot,
                        flags_0,
                        fd,
                        (*range).offset as __off_t,
                    ) as *mut ::core::ffi::c_char;
                    if (*range).mapped == MAP_FAILED as *mut ::core::ffi::c_char {
                        (*range).mapped = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        return PHP_STREAM_OPTION_RETURN_ERR;
                    }
                    (*data).last_mapped_addr = (*range).mapped;
                    (*data).last_mapped_len = (*range).length;
                    return PHP_STREAM_OPTION_RETURN_OK;
                }
                2 => {
                    if php_zend_type_core::ptr_is_present((*data).last_mapped_addr.is_null()) {
                        munmap(
                            (*data).last_mapped_addr as *mut ::core::ffi::c_void,
                            (*data).last_mapped_len,
                        );
                        (*data).last_mapped_addr = ::core::ptr::null_mut::<::core::ffi::c_char>();
                        return PHP_STREAM_OPTION_RETURN_OK;
                    }
                    return PHP_STREAM_OPTION_RETURN_ERR;
                }
                _ => {}
            }
            return PHP_STREAM_OPTION_RETURN_NOTIMPL;
        }
        PHP_STREAM_OPTION_SYNC_API => {
            match value {
                PHP_STREAM_SYNC_SUPPORTED => {
                    return if fd == -(1 as ::core::ffi::c_int) {
                        PHP_STREAM_OPTION_RETURN_ERR
                    } else {
                        PHP_STREAM_OPTION_RETURN_OK
                    };
                }
                PHP_STREAM_SYNC_FSYNC => {
                    return if php_stdiop_sync(stream, 0 as ::core::ffi::c_int != 0)
                        == 0 as ::core::ffi::c_int
                    {
                        PHP_STREAM_OPTION_RETURN_OK
                    } else {
                        PHP_STREAM_OPTION_RETURN_ERR
                    };
                }
                PHP_STREAM_SYNC_FDSYNC => {
                    return if php_stdiop_sync(stream, 1 as ::core::ffi::c_int != 0)
                        == 0 as ::core::ffi::c_int
                    {
                        PHP_STREAM_OPTION_RETURN_OK
                    } else {
                        PHP_STREAM_OPTION_RETURN_ERR
                    };
                }
                _ => {}
            }
            return PHP_STREAM_OPTION_RETURN_ERR;
        }
        PHP_STREAM_OPTION_TRUNCATE_API => {
            match value {
                PHP_STREAM_TRUNCATE_SUPPORTED => {
                    return if fd == -(1 as ::core::ffi::c_int) {
                        PHP_STREAM_OPTION_RETURN_ERR
                    } else {
                        PHP_STREAM_OPTION_RETURN_OK
                    };
                }
                PHP_STREAM_TRUNCATE_SET_SIZE => {
                    let mut new_size: ptrdiff_t = *(ptrparam as *mut ptrdiff_t);
                    if php_zend_type_core::value_is_negative(new_size) {
                        return PHP_STREAM_OPTION_RETURN_ERR;
                    }
                    return if ftruncate(fd, new_size as __off_t) == 0 as ::core::ffi::c_int {
                        PHP_STREAM_OPTION_RETURN_OK
                    } else {
                        PHP_STREAM_OPTION_RETURN_ERR
                    };
                }
                _ => {}
            }
            return PHP_STREAM_OPTION_RETURN_NOTIMPL;
        }
        PHP_STREAM_OPTION_META_DATA_API => {
            if fd == -(1 as ::core::ffi::c_int) {
                return -(1 as ::core::ffi::c_int);
            }
            flags = fcntl(fd, F_GETFL, 0 as ::core::ffi::c_int);
            add_assoc_bool(
                ptrparam as *mut zval,
                b"timed_out\0" as *const u8 as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_int != 0,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"blocked\0" as *const u8 as *const ::core::ffi::c_char,
                if php_zend_type_core::flags_any_set(flags, O_NONBLOCK) {
                    0 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                } != 0,
            );
            add_assoc_bool(
                ptrparam as *mut zval,
                b"eof\0" as *const u8 as *const ::core::ffi::c_char,
                (*stream).eof() != 0,
            );
            return PHP_STREAM_OPTION_RETURN_OK;
        }
        _ => return PHP_STREAM_OPTION_RETURN_NOTIMPL,
    };
}
#[no_mangle]
pub static mut php_stream_stdio_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: Some(
            php_stdiop_write
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        read: Some(
            php_stdiop_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_stdiop_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: Some(
            php_stdiop_flush as unsafe extern "C" fn(*mut php_stream) -> ::core::ffi::c_int,
        ),
        label: b"STDIO\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_stdiop_seek
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: Some(
            php_stdiop_cast
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    *mut *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        stat: Some(
            php_stdiop_stat
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut php_stream_statbuf,
                ) -> ::core::ffi::c_int,
        ),
        set_option: Some(
            php_stdiop_set_option
                as unsafe extern "C" fn(
                    *mut php_stream,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    }
};
unsafe extern "C" fn php_plain_files_dirstream_read(
    mut stream: *mut php_stream,
    mut buf: *mut ::core::ffi::c_char,
    mut count: size_t,
) -> ssize_t {
    let mut dir: *mut DIR = (*stream).abstract_0 as *mut DIR;
    let mut result: *mut dirent = ::core::ptr::null_mut::<dirent>();
    let mut ent: *mut php_stream_dirent = buf as *mut php_stream_dirent;
    if count != ::core::mem::size_of::<php_stream_dirent>() as usize {
        return -(1 as ::core::ffi::c_int) as ssize_t;
    }
    result = readdir(dir);
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        let mut len: size_t = strlen(&raw mut (*result).d_name as *mut ::core::ffi::c_char);
        if (len >= ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as usize)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            return -(1 as ::core::ffi::c_int) as ssize_t;
        }
        memcpy(
            &raw mut (*ent).d_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            &raw mut (*result).d_name as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            len.wrapping_add(1 as size_t),
        );
        (*ent).d_type = (*result).d_type;
        return ::core::mem::size_of::<php_stream_dirent>() as ssize_t;
    }
    return 0 as ssize_t;
}
unsafe extern "C" fn php_plain_files_dirstream_close(
    mut stream: *mut php_stream,
    mut close_handle: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return closedir((*stream).abstract_0 as *mut DIR);
}
unsafe extern "C" fn php_plain_files_dirstream_rewind(
    mut stream: *mut php_stream,
    mut offset: zend_off_t,
    mut whence: ::core::ffi::c_int,
    mut newoffs: *mut zend_off_t,
) -> ::core::ffi::c_int {
    rewinddir((*stream).abstract_0 as *mut DIR);
    return 0 as ::core::ffi::c_int;
}
static mut php_plain_files_dirstream_ops: php_stream_ops = unsafe {
    _php_stream_ops {
        write: None,
        read: Some(
            php_plain_files_dirstream_read
                as unsafe extern "C" fn(
                    *mut php_stream,
                    *mut ::core::ffi::c_char,
                    size_t,
                ) -> ssize_t,
        ),
        close: Some(
            php_plain_files_dirstream_close
                as unsafe extern "C" fn(*mut php_stream, ::core::ffi::c_int) -> ::core::ffi::c_int,
        ),
        flush: None,
        label: b"dir\0" as *const u8 as *const ::core::ffi::c_char,
        seek: Some(
            php_plain_files_dirstream_rewind
                as unsafe extern "C" fn(
                    *mut php_stream,
                    zend_off_t,
                    ::core::ffi::c_int,
                    *mut zend_off_t,
                ) -> ::core::ffi::c_int,
        ),
        cast: None,
        stat: None,
        set_option: None,
    }
};
unsafe extern "C" fn php_plain_files_dir_opener(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    let mut dir: *mut DIR = ::core::ptr::null_mut::<DIR>();
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    if php_zend_type_core::flags_any_set(options, STREAM_USE_GLOB_DIR_OPEN) {
        return (*php_glob_stream_wrapper.wops)
            .dir_opener
            .expect("non-null function pointer")(
            &raw const php_glob_stream_wrapper as *mut php_stream_wrapper,
            path,
            mode,
            options,
            opened_path,
            context,
        );
    }
    if php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_OPEN_BASEDIR)
        && php_check_open_basedir(path) != 0
    {
        return ::core::ptr::null_mut::<php_stream>();
    }
    dir = opendir(path);
    if php_zend_type_core::ptr_is_present(dir.is_null()) {
        stream = _php_stream_alloc(
            &raw const php_plain_files_dirstream_ops,
            dir as *mut ::core::ffi::c_void,
            ::core::ptr::null::<::core::ffi::c_char>(),
            mode,
        );
        if php_zend_type_core::ptr_is_absent(stream.is_null()) {
            closedir(dir);
        }
    }
    return stream;
}
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen(
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut opened_path: *mut *mut zend_string,
    mut options: ::core::ffi::c_int,
) -> *mut php_stream {
    let mut realpath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut open_flags: ::core::ffi::c_int = 0;
    let mut fd: ::core::ffi::c_int = 0;
    let mut ret: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut persistent: ::core::ffi::c_int = options & STREAM_OPEN_PERSISTENT;
    let mut persistent_id: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if FAILURE as ::core::ffi::c_int == php_stream_parse_fopen_modes(mode, &raw mut open_flags) {
        php_stream_wrapper_log_error(
            &raw mut php_plain_files_wrapper,
            options,
            b"`%s' is not a valid mode for fopen\0" as *const u8 as *const ::core::ffi::c_char,
            mode,
        );
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::flags_any_set(options, STREAM_ASSUME_REALPATH) {
        strlcpy(
            &raw mut realpath as *mut ::core::ffi::c_char,
            filename,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    } else if expand_filepath(filename, &raw mut realpath as *mut ::core::ffi::c_char).is_null() {
        return ::core::ptr::null_mut::<php_stream>();
    }
    if php_zend_type_core::value_is_nonzero(persistent) {
        zend_spprintf(
            &raw mut persistent_id,
            0 as size_t,
            b"streams_stdio_%d_%s\0" as *const u8 as *const ::core::ffi::c_char,
            open_flags,
            &raw mut realpath as *mut ::core::ffi::c_char,
        );
        's_88: {
            match php_stream_from_persistent_id(persistent_id, &raw mut ret) {
                PHP_STREAM_PERSISTENT_SUCCESS => {
                    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                        *opened_path = zend_string_init(
                            &raw mut realpath as *mut ::core::ffi::c_char,
                            strlen(&raw mut realpath as *mut ::core::ffi::c_char),
                            0 as ::core::ffi::c_int != 0,
                        ) as *mut zend_string;
                    }
                }
                PHP_STREAM_PERSISTENT_FAILURE => {}
                _ => {
                    break 's_88;
                }
            }
            _efree(persistent_id as *mut ::core::ffi::c_void);
            return ret;
        }
    }
    fd = open(
        &raw mut realpath as *mut ::core::ffi::c_char,
        open_flags,
        0o666 as ::core::ffi::c_int,
    );
    if fd != -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) {
            ret = _php_stream_fopen_from_fd_int(fd, mode, persistent_id);
        } else {
            ret = _php_stream_fopen_from_fd(
                fd,
                mode,
                persistent_id,
                open_flags & 0o2000 as ::core::ffi::c_int == 0 as ::core::ffi::c_int,
            );
        }
        if executor_globals.active {
            php_clear_stat_cache(
                0 as ::core::ffi::c_int != 0,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as size_t,
            );
        }
        if php_zend_type_core::ptr_is_present(ret.is_null()) {
            if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                *opened_path = zend_string_init(
                    &raw mut realpath as *mut ::core::ffi::c_char,
                    strlen(&raw mut realpath as *mut ::core::ffi::c_char),
                    0 as ::core::ffi::c_int != 0,
                ) as *mut zend_string;
            }
            if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
                _efree(persistent_id as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::flags_any_set(options, STREAM_OPEN_FOR_INCLUDE) {
                let mut self_0: *mut php_stdio_stream_data =
                    (*ret).abstract_0 as *mut php_stdio_stream_data;
                let mut r: ::core::ffi::c_int = 0;
                r = do_fstat(self_0, 0 as ::core::ffi::c_int);
                if r == 0 as ::core::ffi::c_int
                    && !((*self_0).sb.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t)
                {
                    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
                        zend_string_release_ex(*opened_path, 0 as ::core::ffi::c_int != 0);
                        *opened_path = ::core::ptr::null_mut::<zend_string>();
                    }
                    _php_stream_free(ret, PHP_STREAM_FREE_CLOSE);
                    return ::core::ptr::null_mut::<php_stream>();
                }
                (*self_0).set_no_forced_fstat(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            }
            if php_zend_type_core::flags_any_set(options, STREAM_USE_BLOCKING_PIPE) {
                let mut self_1: *mut php_stdio_stream_data =
                    (*ret).abstract_0 as *mut php_stdio_stream_data;
                (*self_1).set_is_pipe_blocking(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            }
            return ret;
        }
        close(fd);
    }
    if php_zend_type_core::ptr_is_present(persistent_id.is_null()) {
        _efree(persistent_id as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<php_stream>();
}
unsafe extern "C" fn php_plain_files_stream_opener(
    mut wrapper: *mut php_stream_wrapper,
    mut path: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut opened_path: *mut *mut zend_string,
    mut context: *mut php_stream_context,
) -> *mut php_stream {
    if php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_OPEN_BASEDIR)
        && php_check_open_basedir(path) != 0
    {
        return ::core::ptr::null_mut::<php_stream>();
    }
    return _php_stream_fopen(path, mode, opened_path, options);
}
unsafe extern "C" fn php_plain_files_url_stater(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut ssb: *mut php_stream_statbuf,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    if php_zend_type_core::flags_are_clear(flags, PHP_STREAM_URL_STAT_IGNORE_OPEN_BASEDIR) {
        if strncasecmp(
            url,
            b"file://\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) == 0 as ::core::ffi::c_int
        {
            url = url.offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            );
        }
        if php_check_open_basedir_ex(
            url,
            if php_zend_type_core::flags_any_set(flags, PHP_STREAM_URL_STAT_QUIET) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            },
        ) != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::flags_any_set(flags, PHP_STREAM_URL_STAT_LINK) {
        return lstat(url, &raw mut (*ssb).sb);
    } else {
        return stat(url, &raw mut (*ssb).sb);
    };
}
unsafe extern "C" fn php_plain_files_unlink(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    if strncasecmp(
        url,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        url = url.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if php_check_open_basedir(url) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    ret = unlink(url);
    if ret == -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
            php_error_docref1(
                ::core::ptr::null::<::core::ffi::c_char>(),
                url,
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                php_socket_strerror(
                    *__errno_location() as ::core::ffi::c_long,
                    &raw mut errstr as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                ),
            );
        }
        return 0 as ::core::ffi::c_int;
    }
    php_clear_stat_cache(
        1 as ::core::ffi::c_int != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_plain_files_rename(
    mut wrapper: *mut php_stream_wrapper,
    mut url_from: *const ::core::ffi::c_char,
    mut url_to: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(url_from.is_null()) || php_zend_type_core::ptr_is_absent(url_to.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if strncasecmp(
        url_from,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        url_from = url_from.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if strncasecmp(
        url_to,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        url_to = url_to.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if php_check_open_basedir(url_from) != 0 || php_check_open_basedir(url_to) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    ret = rename(url_from, url_to);
    if ret == -(1 as ::core::ffi::c_int) {
        let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
        if *__errno_location() == EXDEV {
            let mut sb: zend_stat_t = stat {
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
            };
            let mut oldmask: ::core::ffi::c_int = umask(0o77 as __mode_t) as ::core::ffi::c_int;
            let mut success: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if php_copy_file(url_from, url_to) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int
            {
                if stat(url_from, &raw mut sb) == 0 as ::core::ffi::c_int {
                    success = 1 as ::core::ffi::c_int;
                    if chown(url_to, sb.st_uid, sb.st_gid) != 0 {
                        php_error_docref2(
                            ::core::ptr::null::<::core::ffi::c_char>(),
                            url_from,
                            url_to,
                            E_WARNING,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            php_socket_strerror(
                                *__errno_location() as ::core::ffi::c_long,
                                &raw mut errstr as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                            ),
                        );
                        if *__errno_location() != EPERM {
                            success = 0 as ::core::ffi::c_int;
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(success) {
                        if chmod(url_to, sb.st_mode) != 0 {
                            php_error_docref2(
                                ::core::ptr::null::<::core::ffi::c_char>(),
                                url_from,
                                url_to,
                                E_WARNING,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                php_socket_strerror(
                                    *__errno_location() as ::core::ffi::c_long,
                                    &raw mut errstr as *mut ::core::ffi::c_char,
                                    ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                                ),
                            );
                            if *__errno_location() != EPERM {
                                success = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(success) {
                        unlink(url_from);
                    }
                } else {
                    php_error_docref2(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        url_from,
                        url_to,
                        E_WARNING,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        php_socket_strerror(
                            *__errno_location() as ::core::ffi::c_long,
                            &raw mut errstr as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        ),
                    );
                }
            } else {
                php_error_docref2(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    url_from,
                    url_to,
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    php_socket_strerror(
                        *__errno_location() as ::core::ffi::c_long,
                        &raw mut errstr as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                    ),
                );
            }
            umask(oldmask as __mode_t);
            return success;
        }
        php_error_docref2(
            ::core::ptr::null::<::core::ffi::c_char>(),
            url_from,
            url_to,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut errstr as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return 0 as ::core::ffi::c_int;
    }
    php_clear_stat_cache(
        1 as ::core::ffi::c_int != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_plain_files_mkdir(
    mut wrapper: *mut php_stream_wrapper,
    mut dir: *const ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    if strncasecmp(
        dir,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        dir = dir.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if php_zend_type_core::flags_are_clear(options, PHP_STREAM_MKDIR_RECURSIVE) {
        if php_check_open_basedir(dir) != 0 {
            return 0 as ::core::ffi::c_int;
        }
        let mut ret: ::core::ffi::c_int = mkdir(dir, mode as __mode_t);
        if ret < 0 as ::core::ffi::c_int && php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
            php_error_docref(
                ::core::ptr::null::<::core::ffi::c_char>(),
                E_WARNING,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                strerror(*__errno_location()),
            );
            return 0 as ::core::ffi::c_int;
        }
        return 1 as ::core::ffi::c_int;
    }
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    if expand_filepath_with_mode(
        dir,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
        CWD_EXPAND,
    )
    .is_null()
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Invalid path\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    if php_check_open_basedir(&raw mut buf as *mut ::core::ffi::c_char) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sb: zend_stat_t = stat {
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
    };
    let mut dir_len: size_t = strlen(dir);
    let mut offset: size_t = 0 as size_t;
    let mut e: *mut ::core::ffi::c_char = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(strlen(&raw mut buf as *mut ::core::ffi::c_char) as isize);
    p = memchr(
        &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        DEFAULT_SLASH,
        dir_len,
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        offset = (p.offset_from(&raw mut buf as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            + 1 as ::core::ffi::c_long) as size_t;
    }
    if !(php_zend_type_core::ptr_is_present(p.is_null()) && php_zend_type_core::value_is_one(dir_len)) {
        loop {
            p = strrchr(
                (&raw mut buf as *mut ::core::ffi::c_char).offset(offset as isize),
                DEFAULT_SLASH,
            );
            if !(php_zend_type_core::ptr_is_present(p.is_null())
                || php_zend_type_core::value_is_not_one(offset) && {
                    p = strrchr(&raw mut buf as *mut ::core::ffi::c_char, DEFAULT_SLASH);
                    php_zend_type_core::ptr_is_present(p.is_null())
                })
            {
                break;
            }
            let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            *p = '\0' as i32 as ::core::ffi::c_char;
            while p > &raw mut buf as *mut ::core::ffi::c_char
                && *p.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                    == DEFAULT_SLASH
            {
                n += 1;
                p = p.offset(-1);
                *p = '\0' as i32 as ::core::ffi::c_char;
            }
            if !(stat(&raw mut buf as *mut ::core::ffi::c_char, &raw mut sb)
                == 0 as ::core::ffi::c_int)
            {
                continue;
            }
            loop {
                *p = DEFAULT_SLASH as ::core::ffi::c_char;
                if php_zend_type_core::value_is_zero(n) {
                    break;
                }
                n -= 1;
                p = p.offset(1);
            }
            break;
        }
    }
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        p = &raw mut buf as *mut ::core::ffi::c_char;
    }
    let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
    loop {
        let mut ret_0: ::core::ffi::c_int =
            mkdir(&raw mut buf as *mut ::core::ffi::c_char, mode as __mode_t);
        if ret_0 < 0 as ::core::ffi::c_int && *__errno_location() != EEXIST {
            if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_WARNING,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    php_socket_strerror(
                        *__errno_location() as ::core::ffi::c_long,
                        &raw mut errstr as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                    ),
                );
            }
            return 0 as ::core::ffi::c_int;
        }
        let mut replaced_slash: bool = false_0 != 0;
        loop {
            p = p.offset(1);
            if !(p != e) {
                break;
            }
            if !(*p as ::core::ffi::c_int == '\0' as i32) {
                continue;
            }
            replaced_slash = true_0 != 0;
            *p = DEFAULT_SLASH as ::core::ffi::c_char;
            if *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '\0' as i32 {
                break;
            }
        }
        if p == e || !replaced_slash {
            if ret_0 < 0 as ::core::ffi::c_int {
                if php_zend_type_core::flags_any_set(options, REPORT_ERRORS) {
                    php_error_docref(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        E_WARNING,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        php_socket_strerror(
                            *__errno_location() as ::core::ffi::c_long,
                            &raw mut errstr as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        ),
                    );
                }
                return 0 as ::core::ffi::c_int;
            }
            return 1 as ::core::ffi::c_int;
        }
    }
}
unsafe extern "C" fn php_plain_files_rmdir(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut options: ::core::ffi::c_int,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    if strncasecmp(
        url,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        url = url.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if php_check_open_basedir(url) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
    if rmdir(url) < 0 as ::core::ffi::c_int {
        php_error_docref1(
            ::core::ptr::null::<::core::ffi::c_char>(),
            url,
            E_WARNING,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut errstr as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return 0 as ::core::ffi::c_int;
    }
    php_clear_stat_cache(
        1 as ::core::ffi::c_int != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn php_plain_files_metadata(
    mut wrapper: *mut php_stream_wrapper,
    mut url: *const ::core::ffi::c_char,
    mut option: ::core::ffi::c_int,
    mut value: *mut ::core::ffi::c_void,
    mut context: *mut php_stream_context,
) -> ::core::ffi::c_int {
    let mut newtime: *mut utimbuf = ::core::ptr::null_mut::<utimbuf>();
    let mut uid: uid_t = 0;
    let mut gid: gid_t = 0;
    let mut mode: mode_t = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut errstr: [::core::ffi::c_char; 256] = [0; 256];
    if strncasecmp(
        url,
        b"file://\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t).wrapping_sub(1 as size_t),
    ) == 0 as ::core::ffi::c_int
    {
        url = url.offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize).wrapping_sub(1 as usize)
                as isize,
        );
    }
    if php_check_open_basedir(url) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    match option {
        PHP_STREAM_META_TOUCH => {
            newtime = value as *mut utimbuf;
            if access(url, 0 as ::core::ffi::c_int) != 0 as ::core::ffi::c_int {
                let mut file: *mut FILE =
                    fopen(url, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
                if php_zend_type_core::ptr_is_absent(file.is_null()) {
                    php_error_docref1(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        url,
                        E_WARNING,
                        b"Unable to create file %s because %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        url,
                        php_socket_strerror(
                            *__errno_location() as ::core::ffi::c_long,
                            &raw mut errstr as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                        ),
                    );
                    return 0 as ::core::ffi::c_int;
                }
                fclose(file);
            }
            ret = utime(url, newtime);
        }
        PHP_STREAM_META_OWNER_NAME | PHP_STREAM_META_OWNER => {
            if option == PHP_STREAM_META_OWNER_NAME {
                if php_get_uid_by_name(value as *mut ::core::ffi::c_char, &raw mut uid)
                    != SUCCESS as ::core::ffi::c_int
                {
                    php_error_docref1(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        url,
                        E_WARNING,
                        b"Unable to find uid for %s\0" as *const u8 as *const ::core::ffi::c_char,
                        value as *mut ::core::ffi::c_char,
                    );
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                uid = *(value as *mut ::core::ffi::c_long) as uid_t;
            }
            ret = chown(url, uid as __uid_t, -(1 as ::core::ffi::c_int) as __gid_t);
        }
        PHP_STREAM_META_GROUP | PHP_STREAM_META_GROUP_NAME => {
            if option == PHP_STREAM_META_GROUP_NAME {
                if php_get_gid_by_name(value as *mut ::core::ffi::c_char, &raw mut gid)
                    != SUCCESS as ::core::ffi::c_int
                {
                    php_error_docref1(
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        url,
                        E_WARNING,
                        b"Unable to find gid for %s\0" as *const u8 as *const ::core::ffi::c_char,
                        value as *mut ::core::ffi::c_char,
                    );
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                gid = *(value as *mut ::core::ffi::c_long) as gid_t;
            }
            ret = chown(url, -(1 as ::core::ffi::c_int) as __uid_t, gid as __gid_t);
        }
        PHP_STREAM_META_ACCESS => {
            mode = *(value as *mut zend_long) as mode_t;
            ret = chmod(url, mode as __mode_t);
        }
        _ => {
            zend_value_error(
                b"Unknown option %d for stream_metadata\0" as *const u8
                    as *const ::core::ffi::c_char,
                option,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    if ret == -(1 as ::core::ffi::c_int) {
        php_error_docref1(
            ::core::ptr::null::<::core::ffi::c_char>(),
            url,
            E_WARNING,
            b"Operation failed: %s\0" as *const u8 as *const ::core::ffi::c_char,
            php_socket_strerror(
                *__errno_location() as ::core::ffi::c_long,
                &raw mut errstr as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            ),
        );
        return 0 as ::core::ffi::c_int;
    }
    php_clear_stat_cache(
        0 as ::core::ffi::c_int != 0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        0 as size_t,
    );
    return 1 as ::core::ffi::c_int;
}
static mut php_plain_files_wrapper_ops: php_stream_wrapper_ops = unsafe {
    _php_stream_wrapper_ops {
        stream_opener: Some(
            php_plain_files_stream_opener
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        stream_closer: None,
        stream_stat: None,
        url_stat: Some(
            php_plain_files_url_stater
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_statbuf,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        dir_opener: Some(
            php_plain_files_dir_opener
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut *mut zend_string,
                    *mut php_stream_context,
                ) -> *mut php_stream,
        ),
        label: b"plainfile\0" as *const u8 as *const ::core::ffi::c_char,
        unlink: Some(
            php_plain_files_unlink
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        rename: Some(
            php_plain_files_rename
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_mkdir: Some(
            php_plain_files_mkdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_rmdir: Some(
            php_plain_files_rmdir
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
        stream_metadata: Some(
            php_plain_files_metadata
                as unsafe extern "C" fn(
                    *mut php_stream_wrapper,
                    *const ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_void,
                    *mut php_stream_context,
                ) -> ::core::ffi::c_int,
        ),
    }
};
#[no_mangle]
pub static mut php_plain_files_wrapper: php_stream_wrapper = unsafe {
    _php_stream_wrapper {
        wops: &raw const php_plain_files_wrapper_ops,
        abstract_0: NULL,
        is_url: 0 as ::core::ffi::c_int,
    }
};
#[no_mangle]
pub unsafe extern "C" fn _php_stream_fopen_with_path(
    mut filename: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut path: *const ::core::ffi::c_char,
    mut opened_path: *mut *mut zend_string,
    mut options: ::core::ffi::c_int,
) -> *mut php_stream {
    let mut current_block: u64;
    let mut pathbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut trypath: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut stream: *mut php_stream = ::core::ptr::null_mut::<php_stream>();
    let mut filename_length: size_t = 0;
    let mut exec_filename: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::ptr_is_present(opened_path.is_null()) {
        *opened_path = ::core::ptr::null_mut::<zend_string>();
    }
    if php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return ::core::ptr::null_mut::<php_stream>();
    }
    filename_length = strlen(filename);
    if *filename as ::core::ffi::c_int == '.' as i32
        && (*filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32
            || *filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '.' as i32)
    {
        ptr = filename.offset(1 as ::core::ffi::c_int as isize);
        if *ptr as ::core::ffi::c_int == '.' as i32 {
            loop {
                ptr = ptr.offset(1);
                if !(*ptr as ::core::ffi::c_int == '.' as i32) {
                    break;
                }
            }
            if !(*ptr as ::core::ffi::c_int == '/' as i32) {
                current_block = 14709561682656773267;
            } else {
                current_block = 10599921512955367680;
            }
        } else {
            current_block = 10599921512955367680;
        }
        match current_block {
            14709561682656773267 => {}
            _ => {
                if php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_OPEN_BASEDIR)
                    && php_check_open_basedir(filename) != 0
                {
                    return ::core::ptr::null_mut::<php_stream>();
                }
                return _php_stream_fopen(filename, mode, opened_path, options);
            }
        }
    }
    if *filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '/' as i32 {
        if php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_OPEN_BASEDIR)
            && php_check_open_basedir(filename) != 0
        {
            return ::core::ptr::null_mut::<php_stream>();
        }
        return _php_stream_fopen(filename, mode, opened_path, options);
    }
    if php_zend_type_core::ptr_is_absent(path.is_null()) || *path == 0 {
        return _php_stream_fopen(filename, mode, opened_path, options);
    }
    if php_zend_type_core::value_is_nonzero(zend_is_executing() as ::core::ffi::c_int) && {
        exec_filename = zend_get_executed_filename_ex();
        php_zend_type_core::ptr_is_present(exec_filename.is_null())
    } {
        let mut exec_fname: *const ::core::ffi::c_char =
            &raw mut (*exec_filename).val as *mut ::core::ffi::c_char;
        let mut exec_fname_length: size_t = (*exec_filename).len;
        loop {
            exec_fname_length = exec_fname_length.wrapping_sub(1);
            if !(exec_fname_length < SIZE_MAX as size_t
                && !(*exec_fname.offset(exec_fname_length as isize) as ::core::ffi::c_int
                    == '/' as i32))
            {
                break;
            }
        }
        if php_zend_type_core::value_is_nonpositive(exec_fname_length) {
            pathbuf = _estrdup(path);
        } else {
            let mut path_length: size_t = strlen(path);
            pathbuf = (if 0 != 0 {
                if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 8 as size_t
                {
                    _emalloc_8()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 16 as size_t
                {
                    _emalloc_16()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 24 as size_t
                {
                    _emalloc_24()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 32 as size_t
                {
                    _emalloc_32()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 40 as size_t
                {
                    _emalloc_40()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 48 as size_t
                {
                    _emalloc_48()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 56 as size_t
                {
                    _emalloc_56()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 64 as size_t
                {
                    _emalloc_64()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 80 as size_t
                {
                    _emalloc_80()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 96 as size_t
                {
                    _emalloc_96()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 112 as size_t
                {
                    _emalloc_112()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 128 as size_t
                {
                    _emalloc_128()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 160 as size_t
                {
                    _emalloc_160()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 192 as size_t
                {
                    _emalloc_192()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 224 as size_t
                {
                    _emalloc_224()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 256 as size_t
                {
                    _emalloc_256()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 320 as size_t
                {
                    _emalloc_320()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 384 as size_t
                {
                    _emalloc_384()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 448 as size_t
                {
                    _emalloc_448()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 512 as size_t
                {
                    _emalloc_512()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 640 as size_t
                {
                    _emalloc_640()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 768 as size_t
                {
                    _emalloc_768()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 896 as size_t
                {
                    _emalloc_896()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1024 as size_t
                {
                    _emalloc_1024()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1280 as size_t
                {
                    _emalloc_1280()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1536 as size_t
                {
                    _emalloc_1536()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 1792 as size_t
                {
                    _emalloc_1792()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 2048 as size_t
                {
                    _emalloc_2048()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 2560 as size_t
                {
                    _emalloc_2560()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= 3072 as size_t
                {
                    _emalloc_3072()
                } else if exec_fname_length
                    .wrapping_add(path_length)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(1 as size_t)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        exec_fname_length
                            .wrapping_add(path_length)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(1 as size_t),
                    )
                } else {
                    _emalloc_huge(
                        exec_fname_length
                            .wrapping_add(path_length)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(1 as size_t),
                    )
                }
            } else {
                _emalloc(
                    exec_fname_length
                        .wrapping_add(path_length)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(1 as size_t),
                )
            }) as *mut ::core::ffi::c_char;
            memcpy(
                pathbuf as *mut ::core::ffi::c_void,
                path as *const ::core::ffi::c_void,
                path_length,
            );
            *pathbuf.offset(path_length as isize) = DEFAULT_DIR_SEPARATOR as ::core::ffi::c_char;
            memcpy(
                pathbuf
                    .offset(path_length as isize)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                exec_fname as *const ::core::ffi::c_void,
                exec_fname_length,
            );
            *pathbuf.offset(
                path_length
                    .wrapping_add(exec_fname_length)
                    .wrapping_add(1 as size_t) as isize,
            ) = '\0' as i32 as ::core::ffi::c_char;
        }
    } else {
        pathbuf = _estrdup(path);
    }
    ptr = pathbuf;
    while php_zend_type_core::ptr_is_present(ptr.is_null()) && php_zend_type_core::value_is_nonzero(*ptr as ::core::ffi::c_int) {
        end = strchr(ptr, DEFAULT_DIR_SEPARATOR);
        if php_zend_type_core::ptr_is_present(end.is_null()) {
            *end = '\0' as i32 as ::core::ffi::c_char;
            end = end.offset(1);
        }
        if !(*ptr as ::core::ffi::c_int == '\0' as i32) {
            if ap_php_snprintf(
                &raw mut trypath as *mut ::core::ffi::c_char,
                MAXPATHLEN as size_t,
                b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                ptr,
                filename,
            ) >= MAXPATHLEN
            {
                php_error_docref(
                    ::core::ptr::null::<::core::ffi::c_char>(),
                    E_NOTICE,
                    b"%s/%s path was truncated to %d\0" as *const u8 as *const ::core::ffi::c_char,
                    ptr,
                    filename,
                    MAXPATHLEN,
                );
            }
            if !(php_zend_type_core::flags_are_clear(options, STREAM_DISABLE_OPEN_BASEDIR)
                && php_check_open_basedir_ex(
                    &raw mut trypath as *mut ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                ) != 0)
            {
                stream = _php_stream_fopen(
                    &raw mut trypath as *mut ::core::ffi::c_char,
                    mode,
                    opened_path,
                    options,
                );
                if php_zend_type_core::ptr_is_present(stream.is_null()) {
                    _efree(pathbuf as *mut ::core::ffi::c_void);
                    return stream;
                }
            }
        }
        ptr = end;
    }
    _efree(pathbuf as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<php_stream>();
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const DEFAULT_DIR_SEPARATOR: ::core::ffi::c_int = ':' as i32;
pub const CWD_EXPAND: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SOCK_ERR: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const O_WRONLY: ::core::ffi::c_int = 0o1 as ::core::ffi::c_int;
pub const O_RDWR: ::core::ffi::c_int = 0o2 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_EXCL: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const O_TRUNC: ::core::ffi::c_int = 0o1000 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const __O_CLOEXEC: ::core::ffi::c_int = 0o2000000 as ::core::ffi::c_int;
pub const O_CLOEXEC: ::core::ffi::c_int = __O_CLOEXEC;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const SEEK_CUR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_UN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const MAP_FAILED: *mut ::core::ffi::c_void =
    -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
#[inline]
unsafe extern "C" fn gnu_dev_major(mut __dev: __dev_t) -> ::core::ffi::c_uint {
    let mut __major: ::core::ffi::c_uint = 0;
    __major = ((__dev & 0xfff00 as ::core::ffi::c_uint as __dev_t) >> 8 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    __major = (__major as __dev_t
        | (__dev & 0xfffff00000000000 as ::core::ffi::c_ulong) >> 32 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    return __major;
}
#[inline]
unsafe extern "C" fn gnu_dev_minor(mut __dev: __dev_t) -> ::core::ffi::c_uint {
    let mut __minor: ::core::ffi::c_uint = 0;
    __minor = ((__dev & 0xff as ::core::ffi::c_uint as __dev_t) >> 0 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    __minor = (__minor as __dev_t
        | (__dev & 0xffffff00000 as ::core::ffi::c_ulong) >> 12 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    return __minor;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_long;
pub const E_NOTICE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_long;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const EPERM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EBADF: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const EEXIST: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const EXDEV: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const ESPIPE: ::core::ffi::c_int = 29 as ::core::ffi::c_int;

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors the C header; the storage field holds the integer
// little-endian.
impl _php_stream {
    pub fn is_persistent(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 0) & 1
    }
    pub fn set_is_persistent(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn in_free(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 1) & 3
    }
    pub fn set_in_free(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 1)) | ((value & 3) << 1);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn eof(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 3) & 1
    }
    pub fn set_eof(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn __exposed(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 4) & 1
    }
    pub fn set___exposed(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 5) & 3
    }
    pub fn set_fclose_stdiocast(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(3 << 5)) | ((value & 3) << 5);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn has_buffered_data(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 7) & 1
    }
    pub fn set_has_buffered_data(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fclose_stdiocast_flush_in_progress(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 8) & 1
    }
    pub fn set_fclose_stdiocast_flush_in_progress(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
    pub fn fatal_error(&self) -> u16 {
        (u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error) >> 9) & 1
    }
    pub fn set_fatal_error(&mut self, value: u16) {
        let mut bits = u16::from_le_bytes(self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.is_persistent_in_free_eof___exposed_fclose_stdiocast_has_buffered_data_fclose_stdiocast_flush_in_progress_fatal_error = bits.to_le_bytes();
    }
}

// Hand-written bitfield accessors (round 7): the c2rust-bitfields
// derive was dropped (the crate is not a dependency). Bit layout
// mirrors the C header; the storage field holds the integer
// little-endian.
impl php_stdio_stream_data {
    pub fn is_process_pipe(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 0) & 1
    }
    pub fn set_is_process_pipe(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn is_pipe(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 1) & 1
    }
    pub fn set_is_pipe(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn cached_fstat(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 2) & 1
    }
    pub fn set_cached_fstat(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn is_pipe_blocking(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 3) & 1
    }
    pub fn set_is_pipe_blocking(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn no_forced_fstat(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 4) & 1
    }
    pub fn set_no_forced_fstat(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn is_seekable(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 5) & 1
    }
    pub fn set_is_seekable(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
    pub fn _reserved(&self) -> ::core::ffi::c_uint {
        (u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved) >> 6) & 67108863
    }
    pub fn set__reserved(&mut self, value: ::core::ffi::c_uint) {
        let mut bits = u32::from_le_bytes(self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved);
        bits = (bits & !(67108863 << 6)) | ((value & 67108863) << 6);
        self.is_process_pipe_is_pipe_cached_fstat_is_pipe_blocking_no_forced_fstat_is_seekable__reserved = bits.to_le_bytes();
    }
}
