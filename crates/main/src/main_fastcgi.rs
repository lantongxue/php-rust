// Round 551: main/fastcgi.c translated mechanically with
// c2rust (see NOTES.md), in the main crate like the other
// main/*.c translations; shared by the php-fpm bin (crates/fpm)
// and php-cgi, as PHP_FASTCGI_OBJS is shared in the C build.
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
extern "C" {
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static mut stderr: *mut FILE;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn chmod(__file: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn sigemptyset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigaction(
        __sig: ::core::ffi::c_int,
        __act: *const sigaction,
        __oact: *mut sigaction,
    ) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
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
    fn getpeername(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn accept(
        __fd: ::core::ffi::c_int,
        __addr: __SOCKADDR_ARG,
        __addr_len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn shutdown(
        __fd: ::core::ffi::c_int,
        __how: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn poll(
        __fds: *mut pollfd,
        __nfds: nfds_t,
        __timeout: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn inet_ntop(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_void,
        __buf: *mut ::core::ffi::c_char,
        __len: socklen_t,
    ) -> *const ::core::ffi::c_char;
    fn php_network_gethostbyname(name: *const ::core::ffi::c_char) -> *mut hostent;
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
pub type __uid_t = ::core::ffi::c_uint;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type sigset_t = __sigset_t;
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
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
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
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_24,
    pub _timer: C2RustUnnamed_23,
    pub _rt: C2RustUnnamed_22,
    pub _sigchld: C2RustUnnamed_21,
    pub _sigfault: C2RustUnnamed_18,
    pub _sigpoll: C2RustUnnamed_17,
    pub _sigsys: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_19,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub _addr_bnd: C2RustUnnamed_20,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_25,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_25 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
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
pub type C2RustUnnamed_26 = ::core::ffi::c_uint;
pub const SHUT_RDWR: C2RustUnnamed_26 = 2;
pub const SHUT_WR: C2RustUnnamed_26 = 1;
pub const SHUT_RD: C2RustUnnamed_26 = 0;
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
pub struct sockaddr_un {
    pub sun_family: sa_family_t,
    pub sun_path: [::core::ffi::c_char; 108],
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
    pub __in6_u: C2RustUnnamed_27,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_27 {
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
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_28 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_28 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_28 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_28 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_28 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_28 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_28 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_28 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_28 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_28 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_28 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_28 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_28 = 92;
pub const IPPROTO_AH: C2RustUnnamed_28 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_28 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_28 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_28 = 46;
pub const IPPROTO_IPV6: C2RustUnnamed_28 = 41;
pub const IPPROTO_DCCP: C2RustUnnamed_28 = 33;
pub const IPPROTO_TP: C2RustUnnamed_28 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_28 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_28 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_28 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_28 = 8;
pub const IPPROTO_TCP: C2RustUnnamed_28 = 6;
pub const IPPROTO_IPIP: C2RustUnnamed_28 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_28 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_28 = 1;
pub const IPPROTO_IP: C2RustUnnamed_28 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hostent {
    pub h_name: *mut ::core::ffi::c_char,
    pub h_aliases: *mut *mut ::core::ffi::c_char,
    pub h_addrtype: ::core::ffi::c_int,
    pub h_length: ::core::ffi::c_int,
    pub h_addr_list: *mut *mut ::core::ffi::c_char,
}
pub type nfds_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pollfd {
    pub fd: ::core::ffi::c_int,
    pub events: ::core::ffi::c_short,
    pub revents: ::core::ffi::c_short,
}
pub type _fcgi_role = ::core::ffi::c_uint;
pub const FCGI_FILTER: _fcgi_role = 3;
pub const FCGI_AUTHORIZER: _fcgi_role = 2;
pub const FCGI_RESPONDER: _fcgi_role = 1;
pub type C2RustUnnamed_29 = ::core::ffi::c_uint;
pub const FCGI_ALERT: C2RustUnnamed_29 = 5;
pub const FCGI_ERROR: C2RustUnnamed_29 = 4;
pub const FCGI_WARNING: C2RustUnnamed_29 = 3;
pub const FCGI_NOTICE: C2RustUnnamed_29 = 2;
pub const FCGI_DEBUG: C2RustUnnamed_29 = 1;
pub type _fcgi_request_type = ::core::ffi::c_uint;
pub const FCGI_GET_VALUES_RESULT: _fcgi_request_type = 10;
pub const FCGI_GET_VALUES: _fcgi_request_type = 9;
pub const FCGI_DATA: _fcgi_request_type = 8;
pub const FCGI_STDERR: _fcgi_request_type = 7;
pub const FCGI_STDOUT: _fcgi_request_type = 6;
pub const FCGI_STDIN: _fcgi_request_type = 5;
pub const FCGI_PARAMS: _fcgi_request_type = 4;
pub const FCGI_END_REQUEST: _fcgi_request_type = 3;
pub const FCGI_ABORT_REQUEST: _fcgi_request_type = 2;
pub const FCGI_BEGIN_REQUEST: _fcgi_request_type = 1;
pub type fcgi_request_type = _fcgi_request_type;
pub type _fcgi_protocol_status = ::core::ffi::c_uint;
pub const FCGI_UNKNOWN_ROLE: _fcgi_protocol_status = 3;
pub const FCGI_OVERLOADED: _fcgi_protocol_status = 2;
pub const FCGI_CANT_MPX_CONN: _fcgi_protocol_status = 1;
pub const FCGI_REQUEST_COMPLETE: _fcgi_protocol_status = 0;
pub type fcgi_apply_func = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_char,
        ::core::ffi::c_uint,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_request {
    pub listen_socket: ::core::ffi::c_int,
    pub tcp: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
    pub keep: ::core::ffi::c_int,
    pub nodelay: ::core::ffi::c_int,
    pub ended: ::core::ffi::c_int,
    pub in_len: ::core::ffi::c_int,
    pub in_pad: ::core::ffi::c_int,
    pub out_hdr: *mut fcgi_header,
    pub out_pos: *mut ::core::ffi::c_uchar,
    pub out_buf: [::core::ffi::c_uchar; 8192],
    pub reserved: [::core::ffi::c_uchar; 16],
    pub hook: fcgi_req_hook,
    pub has_env: ::core::ffi::c_int,
    pub env: fcgi_hash,
}
pub type fcgi_hash = _fcgi_hash;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_hash {
    pub hash_table: [*mut fcgi_hash_bucket; 128],
    pub list: *mut fcgi_hash_bucket,
    pub buckets: *mut fcgi_hash_buckets,
    pub data: *mut fcgi_data_seg,
}
pub type fcgi_data_seg = _fcgi_data_seg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_data_seg {
    pub pos: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub next: *mut _fcgi_data_seg,
    pub data: [::core::ffi::c_char; 1],
}
pub type fcgi_hash_buckets = _fcgi_hash_buckets;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_hash_buckets {
    pub idx: ::core::ffi::c_uint,
    pub next: *mut _fcgi_hash_buckets,
    pub data: [_fcgi_hash_bucket; 128],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_hash_bucket {
    pub hash_value: ::core::ffi::c_uint,
    pub var_len: ::core::ffi::c_uint,
    pub var: *mut ::core::ffi::c_char,
    pub val_len: ::core::ffi::c_uint,
    pub val: *mut ::core::ffi::c_char,
    pub next: *mut _fcgi_hash_bucket,
    pub list_next: *mut _fcgi_hash_bucket,
}
pub type fcgi_hash_bucket = _fcgi_hash_bucket;
pub type fcgi_req_hook = _fcgi_req_hook;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_req_hook {
    pub on_accept: Option<unsafe extern "C" fn() -> ()>,
    pub on_read: Option<unsafe extern "C" fn() -> ()>,
    pub on_close: Option<unsafe extern "C" fn() -> ()>,
}
pub type fcgi_header = _fcgi_header;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_header {
    pub version: ::core::ffi::c_uchar,
    pub type_0: ::core::ffi::c_uchar,
    pub requestIdB1: ::core::ffi::c_uchar,
    pub requestIdB0: ::core::ffi::c_uchar,
    pub contentLengthB1: ::core::ffi::c_uchar,
    pub contentLengthB0: ::core::ffi::c_uchar,
    pub paddingLength: ::core::ffi::c_uchar,
    pub reserved: ::core::ffi::c_uchar,
}
pub type fcgi_request = _fcgi_request;
pub type sa_t = _sa_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _sa_t {
    pub sa: sockaddr,
    pub sa_unix: sockaddr_un,
    pub sa_inet: sockaddr_in,
    pub sa_inet6: sockaddr_in6,
}
pub type fcgi_begin_request = _fcgi_begin_request;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_begin_request {
    pub roleB1: ::core::ffi::c_uchar,
    pub roleB0: ::core::ffi::c_uchar,
    pub flags: ::core::ffi::c_uchar,
    pub reserved: [::core::ffi::c_uchar; 5],
}
pub type fcgi_end_request_rec = _fcgi_end_request_rec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_end_request_rec {
    pub hdr: fcgi_header,
    pub body: fcgi_end_request,
}
pub type fcgi_end_request = _fcgi_end_request;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _fcgi_end_request {
    pub appStatusB3: ::core::ffi::c_uchar,
    pub appStatusB2: ::core::ffi::c_uchar,
    pub appStatusB1: ::core::ffi::c_uchar,
    pub appStatusB0: ::core::ffi::c_uchar,
    pub protocolStatus: ::core::ffi::c_uchar,
    pub reserved: [::core::ffi::c_uchar; 3],
}
pub const POLLIN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_REUSEADDR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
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
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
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
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const PF_LOCAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PF_UNIX: ::core::ffi::c_int = PF_LOCAL;
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_UNIX: ::core::ffi::c_int = PF_UNIX;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const INET6_ADDRSTRLEN: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FCGI_VERSION_1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FCGI_MAX_LENGTH: ::core::ffi::c_int = 0xffff as ::core::ffi::c_int;
pub const FCGI_KEEP_CONN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FCGI_HASH_TABLE_SIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const FCGI_HASH_TABLE_MASK: ::core::ffi::c_int = FCGI_HASH_TABLE_SIZE
    - 1 as ::core::ffi::c_int;
pub const FCGI_HASH_SEG_SIZE: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
static mut fcgi_mgmt_vars: HashTable = _zend_array {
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
static mut is_initialized: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut is_fastcgi: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut in_shutdown: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut allowed_clients: *mut sa_t = ::core::ptr::null::<sa_t>() as *mut sa_t;
static mut client_sa: sa_t = _sa_t {
    sa: sockaddr {
        sa_family: 0,
        sa_data: [0; 14],
    },
};
unsafe extern "C" fn fcgi_hash_init(mut h: *mut fcgi_hash) {
    memset(
        &raw mut (*h).hash_table as *mut *mut fcgi_hash_bucket
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut fcgi_hash_bucket; 128]>() as size_t,
    );
    (*h).list = ::core::ptr::null_mut::<fcgi_hash_bucket>();
    (*h).buckets = malloc(::core::mem::size_of::<fcgi_hash_buckets>() as size_t)
        as *mut fcgi_hash_buckets;
    (*(*h).buckets).idx = 0 as ::core::ffi::c_uint;
    (*(*h).buckets).next = ::core::ptr::null_mut::<_fcgi_hash_buckets>();
    (*h).data = malloc(
        (::core::mem::size_of::<fcgi_data_seg>() as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_add(FCGI_HASH_SEG_SIZE as size_t),
    ) as *mut fcgi_data_seg;
    (*(*h).data).pos = &raw mut (*(*h).data).data as *mut ::core::ffi::c_char;
    (*(*h).data).end = (*(*h).data).pos.offset(FCGI_HASH_SEG_SIZE as isize);
    (*(*h).data).next = ::core::ptr::null_mut::<_fcgi_data_seg>();
}
unsafe extern "C" fn fcgi_hash_destroy(mut h: *mut fcgi_hash) {
    let mut b: *mut fcgi_hash_buckets = ::core::ptr::null_mut::<fcgi_hash_buckets>();
    let mut p: *mut fcgi_data_seg = ::core::ptr::null_mut::<fcgi_data_seg>();
    b = (*h).buckets;
    while php_zend_type_core::ptr_is_present(b.is_null()) {
        let mut q: *mut fcgi_hash_buckets = b;
        b = (*b).next as *mut fcgi_hash_buckets;
        free(q as *mut ::core::ffi::c_void);
    }
    p = (*h).data;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        let mut q_0: *mut fcgi_data_seg = p;
        p = (*p).next as *mut fcgi_data_seg;
        free(q_0 as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn fcgi_hash_clean(mut h: *mut fcgi_hash) {
    memset(
        &raw mut (*h).hash_table as *mut *mut fcgi_hash_bucket
            as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut fcgi_hash_bucket; 128]>() as size_t,
    );
    (*h).list = ::core::ptr::null_mut::<fcgi_hash_bucket>();
    while !(*(*h).buckets).next.is_null() {
        let mut q: *mut fcgi_hash_buckets = (*h).buckets;
        (*h).buckets = (*(*h).buckets).next as *mut fcgi_hash_buckets;
        free(q as *mut ::core::ffi::c_void);
    }
    (*(*h).buckets).idx = 0 as ::core::ffi::c_uint;
    while !(*(*h).data).next.is_null() {
        let mut q_0: *mut fcgi_data_seg = (*h).data;
        (*h).data = (*(*h).data).next as *mut fcgi_data_seg;
        free(q_0 as *mut ::core::ffi::c_void);
    }
    (*(*h).data).pos = &raw mut (*(*h).data).data as *mut ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn fcgi_hash_strndup(
    mut h: *mut fcgi_hash,
    mut str: *mut ::core::ffi::c_char,
    mut str_len: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if ((*(*h).data)
        .pos
        .offset(str_len as isize)
        .offset(1 as ::core::ffi::c_int as isize) >= (*(*h).data).end)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        let mut seg_size: ::core::ffi::c_uint = if str_len
            .wrapping_add(1 as ::core::ffi::c_uint)
            > FCGI_HASH_SEG_SIZE as ::core::ffi::c_uint
        {
            str_len.wrapping_add(1 as ::core::ffi::c_uint)
        } else {
            FCGI_HASH_SEG_SIZE as ::core::ffi::c_uint
        };
        let mut p: *mut fcgi_data_seg = malloc(
            (::core::mem::size_of::<fcgi_data_seg>() as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_add(seg_size as size_t),
        ) as *mut fcgi_data_seg;
        (*p).pos = &raw mut (*p).data as *mut ::core::ffi::c_char;
        (*p).end = (*p).pos.offset(seg_size as isize);
        (*p).next = (*h).data as *mut _fcgi_data_seg;
        (*h).data = p;
    }
    ret = (*(*h).data).pos;
    memcpy(
        ret as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        str_len as size_t,
    );
    *ret.offset(str_len as isize) = 0 as ::core::ffi::c_char;
    (*(*h).data).pos = (*(*h).data)
        .pos
        .offset(str_len.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    return ret;
}
unsafe extern "C" fn fcgi_hash_set(
    mut h: *mut fcgi_hash,
    mut hash_value: ::core::ffi::c_uint,
    mut var: *mut ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_uint,
    mut val: *mut ::core::ffi::c_char,
    mut val_len: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_char {
    let mut idx: ::core::ffi::c_uint = hash_value
        & FCGI_HASH_TABLE_MASK as ::core::ffi::c_uint;
    let mut p: *mut fcgi_hash_bucket = (*h).hash_table[idx as usize];
    while php_zend_type_core::ptr_is_present(p.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if ((*p).hash_value == hash_value) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0 && (*p).var_len == var_len
            && memcmp(
                (*p).var as *const ::core::ffi::c_void,
                var as *const ::core::ffi::c_void,
                var_len as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            (*p).val_len = val_len;
            (*p).val = fcgi_hash_strndup(h, val, val_len);
            return (*p).val;
        }
        p = (*p).next as *mut fcgi_hash_bucket;
    }
    if ((*(*h).buckets).idx >= 128 as ::core::ffi::c_uint) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        let mut b: *mut fcgi_hash_buckets = malloc(
            ::core::mem::size_of::<fcgi_hash_buckets>() as size_t,
        ) as *mut fcgi_hash_buckets;
        (*b).idx = 0 as ::core::ffi::c_uint;
        (*b).next = (*h).buckets as *mut _fcgi_hash_buckets;
        (*h).buckets = b;
    }
    p = (&raw mut (*(*h).buckets).data as *mut _fcgi_hash_bucket)
        .offset((*(*h).buckets).idx as isize) as *mut fcgi_hash_bucket;
    (*(*h).buckets).idx = (*(*h).buckets).idx.wrapping_add(1);
    (*p).next = (*h).hash_table[idx as usize] as *mut _fcgi_hash_bucket;
    (*h).hash_table[idx as usize] = p;
    (*p).list_next = (*h).list as *mut _fcgi_hash_bucket;
    (*h).list = p;
    (*p).hash_value = hash_value;
    (*p).var_len = var_len;
    (*p).var = fcgi_hash_strndup(h, var, var_len);
    (*p).val_len = val_len;
    (*p).val = fcgi_hash_strndup(h, val, val_len);
    return (*p).val;
}
unsafe extern "C" fn fcgi_hash_del(
    mut h: *mut fcgi_hash,
    mut hash_value: ::core::ffi::c_uint,
    mut var: *mut ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_uint,
) {
    let mut idx: ::core::ffi::c_uint = hash_value
        & FCGI_HASH_TABLE_MASK as ::core::ffi::c_uint;
    let mut p: *mut *mut fcgi_hash_bucket = (&raw mut (*h).hash_table
        as *mut *mut fcgi_hash_bucket)
        .offset(idx as isize) as *mut *mut fcgi_hash_bucket;
    while php_zend_type_core::ptr_is_present((*p).is_null()) {
        if (**p).hash_value == hash_value && (**p).var_len == var_len
            && memcmp(
                (**p).var as *const ::core::ffi::c_void,
                var as *const ::core::ffi::c_void,
                var_len as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            (**p).val = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (**p).val_len = 0 as ::core::ffi::c_uint;
            *p = (**p).next as *mut fcgi_hash_bucket;
            return;
        }
        p = &raw mut (**p).next as *mut *mut fcgi_hash_bucket;
    }
}
unsafe extern "C" fn fcgi_hash_get(
    mut h: *mut fcgi_hash,
    mut hash_value: ::core::ffi::c_uint,
    mut var: *mut ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_uint,
    mut val_len: *mut ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_char {
    let mut idx: ::core::ffi::c_uint = hash_value
        & FCGI_HASH_TABLE_MASK as ::core::ffi::c_uint;
    let mut p: *mut fcgi_hash_bucket = (*h).hash_table[idx as usize];
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if (*p).hash_value == hash_value && (*p).var_len == var_len
            && memcmp(
                (*p).var as *const ::core::ffi::c_void,
                var as *const ::core::ffi::c_void,
                var_len as size_t,
            ) == 0 as ::core::ffi::c_int
        {
            *val_len = (*p).val_len;
            return (*p).val;
        }
        p = (*p).next as *mut fcgi_hash_bucket;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn fcgi_hash_apply(
    mut h: *mut fcgi_hash,
    mut func: fcgi_apply_func,
    mut arg: *mut ::core::ffi::c_void,
) {
    let mut p: *mut fcgi_hash_bucket = (*h).list;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if php_zend_type_core::ptr_is_present((*p).val.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            func
                .expect(
                    "non-null function pointer",
                )((*p).var, (*p).var_len, (*p).val, (*p).val_len, arg);
        }
        p = (*p).list_next as *mut fcgi_hash_bucket;
    }
}
unsafe extern "C" fn fcgi_signal_handler(mut signo: ::core::ffi::c_int) {
    if signo == SIGUSR1 || signo == SIGTERM {
        in_shutdown = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn fcgi_setup_signals() {
    let mut new_sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_25 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    let mut old_sa: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_25 {
            sa_handler: None,
        },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    sigemptyset(&raw mut new_sa.sa_mask);
    new_sa.sa_flags = 0 as ::core::ffi::c_int;
    new_sa.__sigaction_handler.sa_handler = Some(
        fcgi_signal_handler as unsafe extern "C" fn(::core::ffi::c_int) -> (),
    ) as __sighandler_t;
    sigaction(SIGUSR1, &raw mut new_sa, ::core::ptr::null_mut::<sigaction>());
    sigaction(SIGTERM, &raw mut new_sa, ::core::ptr::null_mut::<sigaction>());
    sigaction(SIGPIPE, ::core::ptr::null::<sigaction>(), &raw mut old_sa);
    if old_sa.__sigaction_handler.sa_handler.is_none() {
        sigaction(SIGPIPE, &raw mut new_sa, ::core::ptr::null_mut::<sigaction>());
    }
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_set_in_shutdown(mut new_value: ::core::ffi::c_int) {
    in_shutdown = new_value;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_in_shutdown() -> ::core::ffi::c_int {
    return in_shutdown;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_terminate() {
    in_shutdown = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_request_set_keep(
    mut req: *mut fcgi_request,
    mut new_value: ::core::ffi::c_int,
) {
    (*req).keep = new_value;
}
// Round 551: C fastcgi.c defines fcgi_log as a weak symbol
// (HAVE_ATTRIBUTE_WEAK) that sapi/fpm's strong definition
// overrides; Rust has no stable weak linkage, so the default
// implementation is fcgi_log_default with a weak alias named
// fcgi_log (global_asm below), and the internal call sites
// call through the extern fcgi_log symbol so the FPM
// override wins in the php-fpm bin exactly like C.
#[no_mangle]
pub unsafe extern "C" fn fcgi_log_default(
    mut type_0: ::core::ffi::c_int,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut ap: crate::zend_API::VaListImpl;
    ap = crate::zend_API::VaListImpl::from_va_list(args.clone());
    vfprintf(stderr, format, ap.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_init() -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_zero(is_initialized) {
        let mut sa: sa_t = _sa_t {
            sa: sockaddr {
                sa_family: 0,
                sa_data: [0; 14],
            },
        };
        let mut len: socklen_t = ::core::mem::size_of::<sa_t>() as socklen_t;
        _zend_hash_init(
            &raw mut fcgi_mgmt_vars,
            8 as uint32_t,
            Some(fcgi_free_mgmt_var_cb as unsafe extern "C" fn(*mut zval) -> ()),
            1 as ::core::ffi::c_int != 0,
        );
        fcgi_set_mgmt_var(
            b"FCGI_MPXS_CONNS\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        is_initialized = 1 as ::core::ffi::c_int;
        *__errno_location() = 0 as ::core::ffi::c_int;
        if getpeername(
            0 as ::core::ffi::c_int,
            __SOCKADDR_ARG {
                __sockaddr__: &raw mut sa as *mut sockaddr,
            },
            &raw mut len,
        ) != 0 as ::core::ffi::c_int && *__errno_location() == ENOTCONN
        {
            fcgi_setup_signals();
            is_fastcgi = 1 as ::core::ffi::c_int;
            return is_fastcgi;
        } else {
            is_fastcgi = 0 as ::core::ffi::c_int;
            return is_fastcgi;
        }
    }
    return is_fastcgi;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_is_fastcgi() -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_zero(is_initialized) { return fcgi_init() } else { return is_fastcgi };
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_shutdown() {
    if php_zend_type_core::value_is_nonzero(is_initialized) {
        zend_hash_destroy(&raw mut fcgi_mgmt_vars);
    }
    is_fastcgi = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_present(allowed_clients.is_null()) {
        free(allowed_clients as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn is_port_number(
    mut bindpath: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    while *bindpath != 0 {
        if (*bindpath as ::core::ffi::c_int) < '0' as i32
            || *bindpath as ::core::ffi::c_int > '9' as i32
        {
            return 0 as ::core::ffi::c_int;
        }
        bindpath = bindpath.offset(1);
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_listen(
    mut path: *const ::core::ffi::c_char,
    mut backlog: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut tcp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut host: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut port: ::core::ffi::c_short = 0 as ::core::ffi::c_short;
    let mut listen_socket: ::core::ffi::c_int = 0;
    let mut sa: sa_t = _sa_t {
        sa: sockaddr {
            sa_family: 0,
            sa_data: [0; 14],
        },
    };
    let mut sock_len: socklen_t = 0;
    let mut reuse: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    s = strchr(path, ':' as i32);
    if php_zend_type_core::ptr_is_present(s.is_null()) {
        port = atoi(s.offset(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_short;
        if php_zend_type_core::value_is_nonzero(port as ::core::ffi::c_int)
            && (s.offset_from(path) as ::core::ffi::c_long)
                < MAXPATHLEN as ::core::ffi::c_long
        {
            strncpy(
                &raw mut host as *mut ::core::ffi::c_char,
                path,
                s.offset_from(path) as ::core::ffi::c_long as size_t,
            );
            host[s.offset_from(path) as ::core::ffi::c_long as usize] = '\0' as i32
                as ::core::ffi::c_char;
            tcp = 1 as ::core::ffi::c_int;
        }
    } else if is_port_number(path) != 0 {
        port = atoi(path) as ::core::ffi::c_short;
        if php_zend_type_core::value_is_nonzero(port as ::core::ffi::c_int) {
            host[0 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            tcp = 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::value_is_nonzero(tcp) {
        memset(
            &raw mut sa.sa_inet as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sockaddr_in>() as size_t,
        );
        sa.sa_inet.sin_family = AF_INET as sa_family_t;
        sa.sa_inet.sin_port = __bswap_16(port as __uint16_t) as in_port_t;
        sock_len = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
        if *(&raw mut host as *mut ::core::ffi::c_char) == 0
            || strncmp(
                &raw mut host as *mut ::core::ffi::c_char,
                b"*\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                    .wrapping_sub(1 as size_t),
            ) == 0
        {
            sa.sa_inet.sin_addr.s_addr = __bswap_32(
                0 as ::core::ffi::c_int as __uint32_t,
            ) as in_addr_t;
        } else if inet_pton(
            AF_INET,
            &raw mut host as *mut ::core::ffi::c_char,
            &raw mut sa.sa_inet.sin_addr as *mut ::core::ffi::c_void,
        ) == 0
        {
            let mut hep: *mut hostent = ::core::ptr::null_mut::<hostent>();
            if strlen(&raw mut host as *mut ::core::ffi::c_char) > MAXFQDNLEN as size_t {
                hep = ::core::ptr::null_mut::<hostent>();
            } else {
                hep = php_network_gethostbyname(
                    &raw mut host as *mut ::core::ffi::c_char,
                );
            }
            if php_zend_type_core::ptr_is_absent(hep.is_null()) || (*hep).h_addrtype != AF_INET
                || (*(*hep).h_addr_list.offset(0 as ::core::ffi::c_int as isize))
                    .is_null()
            {
                fcgi_log_extern::fcgi_log(
                    FCGI_ERROR as ::core::ffi::c_int,
                    b"Cannot resolve host name '%s'!\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut host as *mut ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            } else if !(*(*hep).h_addr_list.offset(1 as ::core::ffi::c_int as isize))
                .is_null()
            {
                fcgi_log_extern::fcgi_log(
                    FCGI_ERROR as ::core::ffi::c_int,
                    b"Host '%s' has multiple addresses. You must choose one explicitly!\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    &raw mut host as *mut ::core::ffi::c_char,
                );
                return -(1 as ::core::ffi::c_int);
            }
            sa.sa_inet.sin_addr.s_addr = (*(*(*hep)
                .h_addr_list
                .offset(0 as ::core::ffi::c_int as isize) as *mut in_addr))
                .s_addr;
        }
    } else {
        let mut path_len: size_t = strlen(path);
        if path_len >= ::core::mem::size_of::<[::core::ffi::c_char; 108]>() as usize {
            fcgi_log_extern::fcgi_log(
                FCGI_ERROR as ::core::ffi::c_int,
                b"Listening socket's path name is too long.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        memset(
            &raw mut sa.sa_unix as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<sockaddr_un>() as size_t,
        );
        sa.sa_unix.sun_family = AF_UNIX as sa_family_t;
        memcpy(
            &raw mut sa.sa_unix.sun_path as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            path as *const ::core::ffi::c_void,
            path_len.wrapping_add(1 as size_t),
        );
        sock_len = (2 as size_t).wrapping_add(path_len) as socklen_t;
        unlink(path);
    }
    listen_socket = socket(
        sa.sa.sa_family as ::core::ffi::c_int,
        SOCK_STREAM as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if listen_socket < 0 as ::core::ffi::c_int
        || setsockopt(
            listen_socket,
            SOL_SOCKET,
            SO_REUSEADDR,
            &raw mut reuse as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
        ) < 0 as ::core::ffi::c_int
        || bind(
            listen_socket,
            __CONST_SOCKADDR_ARG {
                __sockaddr__: &raw mut sa as *mut sockaddr,
            },
            sock_len,
        ) < 0 as ::core::ffi::c_int
        || listen(listen_socket, backlog) < 0 as ::core::ffi::c_int
    {
        close(listen_socket);
        fcgi_log_extern::fcgi_log(
            FCGI_ERROR as ::core::ffi::c_int,
            b"Cannot bind/listen socket - [%d] %s.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *__errno_location(),
            strerror(*__errno_location()),
        );
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_zero(tcp) {
        chmod(path, 0o777 as __mode_t);
    } else {
        let mut ip: *mut ::core::ffi::c_char = getenv(
            b"FCGI_WEB_SERVER_ADDRS\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let mut cur: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        let mut n: ::core::ffi::c_int = 0;
        if php_zend_type_core::ptr_is_present(ip.is_null()) {
            ip = strdup(ip);
            cur = ip;
            n = 0 as ::core::ffi::c_int;
            while *cur != 0 {
                if *cur as ::core::ffi::c_int == ',' as i32 {
                    n += 1;
                }
                cur = cur.offset(1);
            }
            allowed_clients = malloc(
                (::core::mem::size_of::<sa_t>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut sa_t;
            n = 0 as ::core::ffi::c_int;
            cur = ip;
            while php_zend_type_core::ptr_is_present(cur.is_null()) {
                end = strchr(cur, ',' as i32);
                if php_zend_type_core::ptr_is_present(end.is_null()) {
                    *end = 0 as ::core::ffi::c_char;
                    end = end.offset(1);
                }
                if inet_pton(
                    AF_INET,
                    cur,
                    &raw mut (*allowed_clients.offset(n as isize)).sa_inet.sin_addr
                        as *mut ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    (*allowed_clients.offset(n as isize)).sa.sa_family = AF_INET
                        as sa_family_t;
                    n += 1;
                } else if inet_pton(
                    AF_INET6,
                    cur,
                    &raw mut (*allowed_clients.offset(n as isize)).sa_inet6.sin6_addr
                        as *mut ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    (*allowed_clients.offset(n as isize)).sa.sa_family = AF_INET6
                        as sa_family_t;
                    n += 1;
                } else {
                    fcgi_log_extern::fcgi_log(
                        FCGI_ERROR as ::core::ffi::c_int,
                        b"Wrong IP address '%s' in listen.allowed_clients\0" as *const u8
                            as *const ::core::ffi::c_char,
                        cur,
                    );
                }
                cur = end;
            }
            (*allowed_clients.offset(n as isize)).sa.sa_family = 0 as sa_family_t;
            free(ip as *mut ::core::ffi::c_void);
            if php_zend_type_core::value_is_zero(n) {
                fcgi_log_extern::fcgi_log(
                    FCGI_ERROR as ::core::ffi::c_int,
                    b"There are no allowed addresses\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    if php_zend_type_core::value_is_zero(is_initialized) {
        fcgi_init();
    }
    is_fastcgi = 1 as ::core::ffi::c_int;
    fcgi_setup_signals();
    return listen_socket;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_set_allowed_clients(mut ip: *mut ::core::ffi::c_char) {
    let mut cur: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_present(ip.is_null()) {
        ip = strdup(ip);
        cur = ip;
        n = 0 as ::core::ffi::c_int;
        while *cur != 0 {
            if *cur as ::core::ffi::c_int == ',' as i32 {
                n += 1;
            }
            cur = cur.offset(1);
        }
        if php_zend_type_core::ptr_is_present(allowed_clients.is_null()) {
            free(allowed_clients as *mut ::core::ffi::c_void);
        }
        allowed_clients = malloc(
            (::core::mem::size_of::<sa_t>() as size_t)
                .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
        ) as *mut sa_t;
        n = 0 as ::core::ffi::c_int;
        cur = ip;
        while php_zend_type_core::ptr_is_present(cur.is_null()) {
            end = strchr(cur, ',' as i32);
            if php_zend_type_core::ptr_is_present(end.is_null()) {
                *end = 0 as ::core::ffi::c_char;
                end = end.offset(1);
            }
            if inet_pton(
                AF_INET,
                cur,
                &raw mut (*allowed_clients.offset(n as isize)).sa_inet.sin_addr
                    as *mut ::core::ffi::c_void,
            ) > 0 as ::core::ffi::c_int
            {
                (*allowed_clients.offset(n as isize)).sa.sa_family = AF_INET
                    as sa_family_t;
                n += 1;
            } else if inet_pton(
                AF_INET6,
                cur,
                &raw mut (*allowed_clients.offset(n as isize)).sa_inet6.sin6_addr
                    as *mut ::core::ffi::c_void,
            ) > 0 as ::core::ffi::c_int
            {
                (*allowed_clients.offset(n as isize)).sa.sa_family = AF_INET6
                    as sa_family_t;
                n += 1;
            } else {
                fcgi_log_extern::fcgi_log(
                    FCGI_ERROR as ::core::ffi::c_int,
                    b"Wrong IP address '%s' in listen.allowed_clients\0" as *const u8
                        as *const ::core::ffi::c_char,
                    cur,
                );
            }
            cur = end;
        }
        (*allowed_clients.offset(n as isize)).sa.sa_family = 0 as sa_family_t;
        free(ip as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_zero(n) {
            fcgi_log_extern::fcgi_log(
                FCGI_ERROR as ::core::ffi::c_int,
                b"There are no allowed addresses\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
}
unsafe extern "C" fn fcgi_hook_dummy() {}
#[no_mangle]
pub unsafe extern "C" fn fcgi_init_request(
    mut listen_socket: ::core::ffi::c_int,
    mut on_accept: Option<unsafe extern "C" fn() -> ()>,
    mut on_read: Option<unsafe extern "C" fn() -> ()>,
    mut on_close: Option<unsafe extern "C" fn() -> ()>,
) -> *mut fcgi_request {
    let mut req: *mut fcgi_request = calloc(
        1 as size_t,
        ::core::mem::size_of::<fcgi_request>() as size_t,
    ) as *mut fcgi_request;
    (*req).listen_socket = listen_socket;
    (*req).fd = -(1 as ::core::ffi::c_int);
    (*req).id = -(1 as ::core::ffi::c_int);
    (*req).out_pos = &raw mut (*req).out_buf as *mut ::core::ffi::c_uchar;
    (*req).hook.on_accept = (if on_accept.is_some() {
        on_accept as Option<unsafe extern "C" fn() -> ()>
    } else {
        Some(fcgi_hook_dummy as unsafe extern "C" fn() -> ())
    }) as Option<unsafe extern "C" fn() -> ()>;
    (*req).hook.on_read = (if on_read.is_some() {
        on_read as Option<unsafe extern "C" fn() -> ()>
    } else {
        Some(fcgi_hook_dummy as unsafe extern "C" fn() -> ())
    }) as Option<unsafe extern "C" fn() -> ()>;
    (*req).hook.on_close = (if on_close.is_some() {
        on_close as Option<unsafe extern "C" fn() -> ()>
    } else {
        Some(fcgi_hook_dummy as unsafe extern "C" fn() -> ())
    }) as Option<unsafe extern "C" fn() -> ()>;
    fcgi_hash_init(&raw mut (*req).env);
    return req;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_destroy_request(mut req: *mut fcgi_request) {
    fcgi_hash_destroy(&raw mut (*req).env);
    free(req as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn safe_write(
    mut req: *mut fcgi_request,
    mut buf: *const ::core::ffi::c_void,
    mut count: size_t,
) -> ssize_t {
    let mut ret: ::core::ffi::c_int = 0;
    let mut n: size_t = 0 as size_t;
    loop {
        *__errno_location() = 0 as ::core::ffi::c_int;
        ret = write(
            (*req).fd,
            (buf as *mut ::core::ffi::c_char).offset(n as isize)
                as *const ::core::ffi::c_void,
            count.wrapping_sub(n),
        ) as ::core::ffi::c_int;
        if ret > 0 as ::core::ffi::c_int {
            n = n.wrapping_add(ret as size_t);
        } else if ret <= 0 as ::core::ffi::c_int
            && *__errno_location() != 0 as ::core::ffi::c_int
            && *__errno_location() != EINTR
        {
            return ret as ssize_t
        }
        if !(n != count) {
            break;
        }
    }
    return n as ssize_t;
}
#[inline]
unsafe extern "C" fn safe_read(
    mut req: *mut fcgi_request,
    mut buf: *mut ::core::ffi::c_void,
    mut count: size_t,
) -> ssize_t {
    let mut ret: ::core::ffi::c_int = 0;
    let mut n: size_t = 0 as size_t;
    loop {
        *__errno_location() = 0 as ::core::ffi::c_int;
        ret = read(
            (*req).fd,
            (buf as *mut ::core::ffi::c_char).offset(n as isize)
                as *mut ::core::ffi::c_void,
            count.wrapping_sub(n),
        ) as ::core::ffi::c_int;
        if ret > 0 as ::core::ffi::c_int {
            n = n.wrapping_add(ret as size_t);
        } else if ret == 0 as ::core::ffi::c_int
            && *__errno_location() == 0 as ::core::ffi::c_int
        {
            return n as ssize_t
        } else if ret <= 0 as ::core::ffi::c_int
            && *__errno_location() != 0 as ::core::ffi::c_int
            && *__errno_location() != EINTR
        {
            return ret as ssize_t
        }
        if !(n != count) {
            break;
        }
    }
    return n as ssize_t;
}
#[inline]
unsafe extern "C" fn fcgi_make_header(
    mut hdr: *mut fcgi_header,
    mut type_0: fcgi_request_type,
    mut req_id: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut pad: ::core::ffi::c_int = (len + 7 as ::core::ffi::c_int
        & !(7 as ::core::ffi::c_int)) - len;
    (*hdr).contentLengthB0 = (len & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    (*hdr).contentLengthB1 = (len >> 8 as ::core::ffi::c_int
        & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    (*hdr).paddingLength = pad as ::core::ffi::c_uchar;
    (*hdr).requestIdB0 = (req_id & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    (*hdr).requestIdB1 = (req_id >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    (*hdr).reserved = 0 as ::core::ffi::c_uchar;
    (*hdr).type_0 = type_0 as ::core::ffi::c_uchar;
    (*hdr).version = FCGI_VERSION_1 as ::core::ffi::c_uchar;
    if php_zend_type_core::value_is_nonzero(pad) {
        memset(
            (hdr as *mut ::core::ffi::c_uchar)
                .offset(::core::mem::size_of::<fcgi_header>() as usize as isize)
                .offset(len as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            pad as size_t,
        );
    }
    return pad;
}
unsafe extern "C" fn fcgi_get_params(
    mut req: *mut fcgi_request,
    mut p: *mut ::core::ffi::c_uchar,
    mut end: *mut ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut name_len: ::core::ffi::c_uint = 0;
    let mut val_len: ::core::ffi::c_uint = 0;
    while p < end {
        let fresh10 = p;
        p = p.offset(1);
        name_len = *fresh10 as ::core::ffi::c_uint;
        if (name_len >= 128 as ::core::ffi::c_uint) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if (p.offset(3 as ::core::ffi::c_int as isize) >= end) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return 0 as ::core::ffi::c_int;
            }
            name_len = (name_len & 0x7f as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int;
            let fresh11 = p;
            p = p.offset(1);
            name_len
                |= ((*fresh11 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
            let fresh12 = p;
            p = p.offset(1);
            name_len
                |= ((*fresh12 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
            let fresh13 = p;
            p = p.offset(1);
            name_len |= *fresh13 as ::core::ffi::c_uint;
        }
        if (p >= end) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            return 0 as ::core::ffi::c_int;
        }
        let fresh14 = p;
        p = p.offset(1);
        val_len = *fresh14 as ::core::ffi::c_uint;
        if (val_len >= 128 as ::core::ffi::c_uint) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            if (p.offset(3 as ::core::ffi::c_int as isize) >= end) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                return 0 as ::core::ffi::c_int;
            }
            val_len = (val_len & 0x7f as ::core::ffi::c_uint)
                << 24 as ::core::ffi::c_int;
            let fresh15 = p;
            p = p.offset(1);
            val_len
                |= ((*fresh15 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
            let fresh16 = p;
            p = p.offset(1);
            val_len
                |= ((*fresh16 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
            let fresh17 = p;
            p = p.offset(1);
            val_len |= *fresh17 as ::core::ffi::c_uint;
        }
        if (name_len.wrapping_add(val_len)
            > end.offset_from(p) as ::core::ffi::c_long as ::core::ffi::c_uint)
            as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            return 0 as ::core::ffi::c_int;
        }
        fcgi_hash_set(
            &raw mut (*req).env,
            if (name_len < 4 as ::core::ffi::c_uint) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                name_len
            } else {
                ((*p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (*p
                            .offset(
                                name_len.wrapping_sub(2 as ::core::ffi::c_uint) as isize,
                            ) as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*p
                            .offset(
                                name_len.wrapping_sub(1 as ::core::ffi::c_uint) as isize,
                            ) as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int,
                    )
                    .wrapping_add(name_len)
            },
            p as *mut ::core::ffi::c_char,
            name_len,
            (p as *mut ::core::ffi::c_char).offset(name_len as isize),
            val_len,
        );
        p = p.offset(name_len.wrapping_add(val_len) as isize);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn fcgi_read_request(
    mut req: *mut fcgi_request,
) -> ::core::ffi::c_int {
    let mut hdr: fcgi_header = _fcgi_header {
        version: 0,
        type_0: 0,
        requestIdB1: 0,
        requestIdB0: 0,
        contentLengthB1: 0,
        contentLengthB0: 0,
        paddingLength: 0,
        reserved: 0,
    };
    let mut len: ::core::ffi::c_int = 0;
    let mut padding: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_uchar; 65543] = [0; 65543];
    if ((*req).in_len != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        return 0 as ::core::ffi::c_int;
    }
    (*req).keep = 0 as ::core::ffi::c_int;
    (*req).ended = 0 as ::core::ffi::c_int;
    (*req).in_len = 0 as ::core::ffi::c_int;
    (*req).out_hdr = ::core::ptr::null_mut::<fcgi_header>();
    (*req).out_pos = &raw mut (*req).out_buf as *mut ::core::ffi::c_uchar;
    if php_zend_type_core::value_is_nonzero((*req).has_env) {
        fcgi_hash_clean(&raw mut (*req).env);
    } else {
        (*req).has_env = 1 as ::core::ffi::c_int;
    }
    if safe_read(
        req,
        &raw mut hdr as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<fcgi_header>() as size_t,
    ) as usize != ::core::mem::size_of::<fcgi_header>() as usize
        || (hdr.version as ::core::ffi::c_int) < FCGI_VERSION_1
    {
        return 0 as ::core::ffi::c_int;
    }
    len = (hdr.contentLengthB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
        | hdr.contentLengthB0 as ::core::ffi::c_int;
    padding = hdr.paddingLength as ::core::ffi::c_int;
    while hdr.type_0 as ::core::ffi::c_int == FCGI_STDIN as ::core::ffi::c_int
        && len == 0 as ::core::ffi::c_int
    {
        if safe_read(
            req,
            &raw mut hdr as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fcgi_header>() as size_t,
        ) as usize != ::core::mem::size_of::<fcgi_header>() as usize
            || (hdr.version as ::core::ffi::c_int) < FCGI_VERSION_1
        {
            return 0 as ::core::ffi::c_int;
        }
        len = (hdr.contentLengthB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | hdr.contentLengthB0 as ::core::ffi::c_int;
        padding = hdr.paddingLength as ::core::ffi::c_int;
    }
    if len + padding > FCGI_MAX_LENGTH {
        return 0 as ::core::ffi::c_int;
    }
    (*req).id = ((hdr.requestIdB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        + hdr.requestIdB0 as ::core::ffi::c_int;
    if hdr.type_0 as ::core::ffi::c_int == FCGI_BEGIN_REQUEST as ::core::ffi::c_int
        && len as usize == ::core::mem::size_of::<fcgi_begin_request>() as usize
    {
        let mut b: *mut fcgi_begin_request = ::core::ptr::null_mut::<
            fcgi_begin_request,
        >();
        if safe_read(
            req,
            &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            (len + padding) as size_t,
        ) != (len + padding) as ssize_t
        {
            return 0 as ::core::ffi::c_int;
        }
        b = &raw mut buf as *mut ::core::ffi::c_uchar as *mut fcgi_begin_request;
        (*req).keep = (*b).flags as ::core::ffi::c_int & FCGI_KEEP_CONN;
        if php_zend_type_core::value_is_nonzero((*req).keep) && php_zend_type_core::value_is_nonzero((*req).tcp) && php_zend_type_core::value_is_zero((*req).nodelay) {
            let mut on: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            setsockopt(
                (*req).fd,
                IPPROTO_TCP as ::core::ffi::c_int,
                TCP_NODELAY,
                &raw mut on as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
            );
            (*req).nodelay = 1 as ::core::ffi::c_int;
        }
        match (((*b).roleB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            + (*b).roleB0 as ::core::ffi::c_int
        {
            1 => {
                fcgi_hash_set(
                    &raw mut (*req).env,
                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                            as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                    } else {
                        (((::core::mem::transmute::<
                            [u8; 10],
                            [::core::ffi::c_char; 10],
                        >(*b"FCGI_ROLE\0")[3 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                    << 4 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int,
                            ) as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                            )
                            .wrapping_sub(1 as usize)
                    }) as ::core::ffi::c_uint,
                    b"FCGI_ROLE\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                    b"RESPONDER\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                );
            }
            2 => {
                fcgi_hash_set(
                    &raw mut (*req).env,
                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                            as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                    } else {
                        (((::core::mem::transmute::<
                            [u8; 10],
                            [::core::ffi::c_char; 10],
                        >(*b"FCGI_ROLE\0")[3 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                    << 4 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int,
                            ) as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                            )
                            .wrapping_sub(1 as usize)
                    }) as ::core::ffi::c_uint,
                    b"FCGI_ROLE\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                    b"AUTHORIZER\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                );
            }
            3 => {
                fcgi_hash_set(
                    &raw mut (*req).env,
                    (if ((::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) < 4 as usize) as ::core::ffi::c_int
                        as ::core::ffi::c_long != 0
                    {
                        (::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                            as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint) as usize
                    } else {
                        (((::core::mem::transmute::<
                            [u8; 10],
                            [::core::ffi::c_char; 10],
                        >(*b"FCGI_ROLE\0")[3 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(2 as usize) as usize] as ::core::ffi::c_uint)
                                    << 4 as ::core::ffi::c_int,
                            )
                            .wrapping_add(
                                (::core::mem::transmute::<
                                    [u8; 10],
                                    [::core::ffi::c_char; 10],
                                >(
                                    *b"FCGI_ROLE\0",
                                )[(::core::mem::size_of::<[::core::ffi::c_char; 10]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                                    .wrapping_sub(1 as usize) as usize] as ::core::ffi::c_uint)
                                    << 2 as ::core::ffi::c_int,
                            ) as usize)
                            .wrapping_add(
                                ::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize,
                            )
                            .wrapping_sub(1 as usize)
                    }) as ::core::ffi::c_uint,
                    b"FCGI_ROLE\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                    b"FILTER\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                        .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
                );
            }
            _ => return 0 as ::core::ffi::c_int,
        }
        if safe_read(
            req,
            &raw mut hdr as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fcgi_header>() as size_t,
        ) as usize != ::core::mem::size_of::<fcgi_header>() as usize
            || (hdr.version as ::core::ffi::c_int) < FCGI_VERSION_1
        {
            return 0 as ::core::ffi::c_int;
        }
        len = (hdr.contentLengthB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
            | hdr.contentLengthB0 as ::core::ffi::c_int;
        padding = hdr.paddingLength as ::core::ffi::c_int;
        while hdr.type_0 as ::core::ffi::c_int == FCGI_PARAMS as ::core::ffi::c_int
            && len > 0 as ::core::ffi::c_int
        {
            if len + padding > FCGI_MAX_LENGTH {
                return 0 as ::core::ffi::c_int;
            }
            if safe_read(
                req,
                &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                (len + padding) as size_t,
            ) != (len + padding) as ssize_t
            {
                (*req).keep = 0 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            }
            if fcgi_get_params(
                req,
                &raw mut buf as *mut ::core::ffi::c_uchar,
                (&raw mut buf as *mut ::core::ffi::c_uchar).offset(len as isize),
            ) == 0
            {
                (*req).keep = 0 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            }
            if safe_read(
                req,
                &raw mut hdr as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<fcgi_header>() as size_t,
            ) as usize != ::core::mem::size_of::<fcgi_header>() as usize
                || (hdr.version as ::core::ffi::c_int) < FCGI_VERSION_1
            {
                (*req).keep = 0 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            }
            len = (hdr.contentLengthB1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                | hdr.contentLengthB0 as ::core::ffi::c_int;
            padding = hdr.paddingLength as ::core::ffi::c_int;
        }
    } else if hdr.type_0 as ::core::ffi::c_int == FCGI_GET_VALUES as ::core::ffi::c_int {
        let mut p: *mut ::core::ffi::c_uchar = (&raw mut buf
            as *mut ::core::ffi::c_uchar)
            .offset(::core::mem::size_of::<fcgi_header>() as usize as isize);
        let mut value: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut zlen: ::core::ffi::c_uint = 0;
        let mut q: *mut fcgi_hash_bucket = ::core::ptr::null_mut::<fcgi_hash_bucket>();
        if safe_read(
            req,
            &raw mut buf as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            (len + padding) as size_t,
        ) != (len + padding) as ssize_t
        {
            (*req).keep = 0 as ::core::ffi::c_int;
            return 0 as ::core::ffi::c_int;
        }
        if fcgi_get_params(
            req,
            &raw mut buf as *mut ::core::ffi::c_uchar,
            (&raw mut buf as *mut ::core::ffi::c_uchar).offset(len as isize),
        ) == 0
        {
            (*req).keep = 0 as ::core::ffi::c_int;
            return 0 as ::core::ffi::c_int;
        }
        q = (*req).env.list;
        while php_zend_type_core::ptr_is_present(q.is_null()) {
            value = zend_hash_str_find(
                &raw mut fcgi_mgmt_vars,
                (*q).var,
                (*q).var_len as size_t,
            ) as *mut zval;
            if php_zend_type_core::ptr_is_absent(value.is_null()) {
                q = (*q).list_next as *mut fcgi_hash_bucket;
            } else {
                zlen = (*(*value).value.str_0).len as ::core::ffi::c_uint;
                if p
                    .offset(4 as ::core::ffi::c_int as isize)
                    .offset(4 as ::core::ffi::c_int as isize)
                    .offset((*q).var_len as isize)
                    .offset(zlen as isize)
                    >= (&raw mut buf as *mut ::core::ffi::c_uchar)
                        .offset(
                            ::core::mem::size_of::<[::core::ffi::c_uchar; 65543]>()
                                as usize as isize,
                        )
                {
                    break;
                }
                if (*q).var_len < 0x80 as ::core::ffi::c_uint {
                    let fresh0 = p;
                    p = p.offset(1);
                    *fresh0 = (*q).var_len as ::core::ffi::c_uchar;
                } else {
                    let fresh1 = p;
                    p = p.offset(1);
                    *fresh1 = ((*q).var_len >> 24 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint | 0x80 as ::core::ffi::c_uint)
                        as ::core::ffi::c_uchar;
                    let fresh2 = p;
                    p = p.offset(1);
                    *fresh2 = ((*q).var_len >> 16 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
                    let fresh3 = p;
                    p = p.offset(1);
                    *fresh3 = ((*q).var_len >> 8 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
                    let fresh4 = p;
                    p = p.offset(1);
                    *fresh4 = ((*q).var_len & 0xff as ::core::ffi::c_uint)
                        as ::core::ffi::c_uchar;
                }
                if zlen < 0x80 as ::core::ffi::c_uint {
                    let fresh5 = p;
                    p = p.offset(1);
                    *fresh5 = zlen as ::core::ffi::c_uchar;
                } else {
                    let fresh6 = p;
                    p = p.offset(1);
                    *fresh6 = (zlen >> 24 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint | 0x80 as ::core::ffi::c_uint)
                        as ::core::ffi::c_uchar;
                    let fresh7 = p;
                    p = p.offset(1);
                    *fresh7 = (zlen >> 16 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
                    let fresh8 = p;
                    p = p.offset(1);
                    *fresh8 = (zlen >> 8 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_uint) as ::core::ffi::c_uchar;
                    let fresh9 = p;
                    p = p.offset(1);
                    *fresh9 = (zlen & 0xff as ::core::ffi::c_uint)
                        as ::core::ffi::c_uchar;
                }
                p = zend_mempcpy(
                    p as *mut ::core::ffi::c_void,
                    (*q).var as *const ::core::ffi::c_void,
                    (*q).var_len as size_t,
                ) as *mut ::core::ffi::c_uchar;
                p = zend_mempcpy(
                    p as *mut ::core::ffi::c_void,
                    &raw mut (*(*value).value.str_0).val as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    zlen as size_t,
                ) as *mut ::core::ffi::c_uchar;
                q = (*q).list_next as *mut fcgi_hash_bucket;
            }
        }
        len = (p.offset_from(&raw mut buf as *mut ::core::ffi::c_uchar)
            as ::core::ffi::c_long as usize)
            .wrapping_sub(::core::mem::size_of::<fcgi_header>() as usize)
            as ::core::ffi::c_int;
        len
            += fcgi_make_header(
                &raw mut buf as *mut ::core::ffi::c_uchar as *mut fcgi_header,
                FCGI_GET_VALUES_RESULT,
                0 as ::core::ffi::c_int,
                len,
            );
        if safe_write(
            req,
            &raw mut buf as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            (::core::mem::size_of::<fcgi_header>() as size_t).wrapping_add(len as size_t),
        ) != ::core::mem::size_of::<fcgi_header>() as ssize_t + len as ssize_t
        {
            (*req).keep = 0 as ::core::ffi::c_int;
            return 0 as ::core::ffi::c_int;
        }
        return 2 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_read(
    mut req: *mut fcgi_request,
    mut str: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut rest: ::core::ffi::c_int = 0;
    let mut hdr: fcgi_header = _fcgi_header {
        version: 0,
        type_0: 0,
        requestIdB1: 0,
        requestIdB0: 0,
        contentLengthB1: 0,
        contentLengthB0: 0,
        paddingLength: 0,
        reserved: 0,
    };
    let mut buf: [::core::ffi::c_uchar; 255] = [0; 255];
    n = 0 as ::core::ffi::c_int;
    rest = len;
    while rest > 0 as ::core::ffi::c_int {
        if (*req).in_len == 0 as ::core::ffi::c_int {
            if safe_read(
                req,
                &raw mut hdr as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<fcgi_header>() as size_t,
            ) as usize != ::core::mem::size_of::<fcgi_header>() as usize
                || (hdr.version as ::core::ffi::c_int) < FCGI_VERSION_1
                || hdr.type_0 as ::core::ffi::c_int != FCGI_STDIN as ::core::ffi::c_int
            {
                (*req).keep = 0 as ::core::ffi::c_int;
                return 0 as ::core::ffi::c_int;
            }
            (*req).in_len = (hdr.contentLengthB1 as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int | hdr.contentLengthB0 as ::core::ffi::c_int;
            (*req).in_pad = hdr.paddingLength as ::core::ffi::c_int;
            if (*req).in_len == 0 as ::core::ffi::c_int {
                return n;
            }
        }
        if (*req).in_len >= rest {
            ret = safe_read(req, str as *mut ::core::ffi::c_void, rest as size_t)
                as ::core::ffi::c_int;
        } else {
            ret = safe_read(
                req,
                str as *mut ::core::ffi::c_void,
                (*req).in_len as size_t,
            ) as ::core::ffi::c_int;
        }
        if ret < 0 as ::core::ffi::c_int {
            (*req).keep = 0 as ::core::ffi::c_int;
            return ret;
        } else if ret > 0 as ::core::ffi::c_int {
            (*req).in_len -= ret;
            rest -= ret;
            n += ret;
            str = str.offset(ret as isize);
            if (*req).in_len == 0 as ::core::ffi::c_int {
                if php_zend_type_core::value_is_nonzero((*req).in_pad) {
                    if safe_read(
                        req,
                        &raw mut buf as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_void,
                        (*req).in_pad as size_t,
                    ) != (*req).in_pad as ssize_t
                    {
                        (*req).keep = 0 as ::core::ffi::c_int;
                        return ret;
                    }
                }
            } else {
                return n
            }
        } else {
            return n
        }
    }
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_close(
    mut req: *mut fcgi_request,
    mut force: ::core::ffi::c_int,
    mut destroy: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_nonzero(destroy) && php_zend_type_core::value_is_nonzero((*req).has_env) {
        fcgi_hash_clean(&raw mut (*req).env);
        (*req).has_env = 0 as ::core::ffi::c_int;
    }
    if (php_zend_type_core::value_is_nonzero(force) || php_zend_type_core::value_is_zero((*req).keep)) && (*req).fd >= 0 as ::core::ffi::c_int {
        if php_zend_type_core::value_is_zero(force) {
            let mut buf: [::core::ffi::c_char; 8] = [0; 8];
            shutdown((*req).fd, SHUT_WR as ::core::ffi::c_int);
            while recv(
                (*req).fd,
                &raw mut buf as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t,
                0 as ::core::ffi::c_int,
            ) > 0 as ssize_t
            {}
        }
        close((*req).fd);
        (*req).nodelay = 0 as ::core::ffi::c_int;
        (*req).fd = -(1 as ::core::ffi::c_int);
        (*req).in_len = 0 as ::core::ffi::c_int;
        (*req).hook.on_close.expect("non-null function pointer")();
    }
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_is_closed(
    mut req: *mut fcgi_request,
) -> ::core::ffi::c_int {
    return ((*req).fd < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn fcgi_is_allowed() -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_UNIX {
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_absent(allowed_clients.is_null()) {
        return 1 as ::core::ffi::c_int;
    }
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_INET {
        i = 0 as ::core::ffi::c_int;
        while (*allowed_clients.offset(i as isize)).sa.sa_family != 0 {
            if (*allowed_clients.offset(i as isize)).sa.sa_family as ::core::ffi::c_int
                == AF_INET
                && memcmp(
                    &raw mut client_sa.sa_inet.sin_addr as *const ::core::ffi::c_void,
                    &raw mut (*allowed_clients.offset(i as isize)).sa_inet.sin_addr
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
            {
                return 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_INET6 {
        i = 0 as ::core::ffi::c_int;
        while (*allowed_clients.offset(i as isize)).sa.sa_family != 0 {
            if (*allowed_clients.offset(i as isize)).sa.sa_family as ::core::ffi::c_int
                == AF_INET6
                && memcmp(
                    &raw mut client_sa.sa_inet6.sin6_addr as *const ::core::ffi::c_void,
                    &raw mut (*allowed_clients.offset(i as isize)).sa_inet6.sin6_addr
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<in6_addr>() as size_t,
                ) == 0
            {
                return 1 as ::core::ffi::c_int;
            }
            if (*allowed_clients.offset(i as isize)).sa.sa_family as ::core::ffi::c_int
                == AF_INET
                && ({
                    let mut __a: *const in6_addr = &raw mut client_sa.sa_inet6.sin6_addr
                        as *const in6_addr;
                    ((*__a).__in6_u.__u6_addr32[0 as ::core::ffi::c_int as usize]
                        == 0 as uint32_t
                        && (*__a).__in6_u.__u6_addr32[1 as ::core::ffi::c_int as usize]
                            == 0 as uint32_t
                        && (*__a).__in6_u.__u6_addr32[2 as ::core::ffi::c_int as usize]
                            == __bswap_32(0xffff as __uint32_t)) as ::core::ffi::c_int
                }) != 0
                && memcmp(
                    (&raw mut client_sa.sa_inet6.sin6_addr as *mut ::core::ffi::c_char)
                        .offset(12 as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    &raw mut (*allowed_clients.offset(i as isize)).sa_inet.sin_addr
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                ) == 0
            {
                return 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_accept_request(
    mut req: *mut fcgi_request,
) -> ::core::ffi::c_int {
    loop {
        if (*req).fd < 0 as ::core::ffi::c_int {
            loop {
                if php_zend_type_core::value_is_nonzero(in_shutdown) {
                    return -(1 as ::core::ffi::c_int);
                }
                (*req).hook.on_accept.expect("non-null function pointer")();
                let mut listen_socket: ::core::ffi::c_int = (*req).listen_socket;
                let mut sa: sa_t = _sa_t {
                    sa: sockaddr {
                        sa_family: 0,
                        sa_data: [0; 14],
                    },
                };
                let mut len: socklen_t = ::core::mem::size_of::<sa_t>() as socklen_t;
                (*req).fd = accept(
                    listen_socket,
                    __SOCKADDR_ARG {
                        __sockaddr__: &raw mut sa as *mut sockaddr,
                    },
                    &raw mut len,
                );
                client_sa = sa;
                if (*req).fd >= 0 as ::core::ffi::c_int && fcgi_is_allowed() == 0 {
                    fcgi_log_extern::fcgi_log(
                        FCGI_ERROR as ::core::ffi::c_int,
                        b"Connection disallowed: IP address '%s' has been dropped.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fcgi_get_last_client_ip(),
                    );
                    close((*req).fd);
                    (*req).fd = -(1 as ::core::ffi::c_int);
                } else {
                    if (*req).fd < 0 as ::core::ffi::c_int
                        && (php_zend_type_core::value_is_nonzero(in_shutdown)
                            || *__errno_location() != EINTR
                                && *__errno_location() != ECONNABORTED)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    let mut fd_attrs: ::core::ffi::c_int = fcntl((*req).fd, F_GETFD);
                    if 0 as ::core::ffi::c_int > fd_attrs {
                        fcgi_log_extern::fcgi_log(
                            FCGI_WARNING as ::core::ffi::c_int,
                            b"failed to get attributes of the connection socket\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if 0 as ::core::ffi::c_int
                        > fcntl((*req).fd, F_SETFD, fd_attrs | FD_CLOEXEC)
                    {
                        fcgi_log_extern::fcgi_log(
                            FCGI_WARNING as ::core::ffi::c_int,
                            b"failed to change attribute of the connection socket\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if !((*req).fd >= 0 as ::core::ffi::c_int) {
                        continue;
                    }
                    let mut fds: pollfd = pollfd {
                        fd: 0,
                        events: 0,
                        revents: 0,
                    };
                    let mut ret: ::core::ffi::c_int = 0;
                    fds.fd = (*req).fd;
                    fds.events = POLLIN as ::core::ffi::c_short;
                    fds.revents = 0 as ::core::ffi::c_short;
                    loop {
                        *__errno_location() = 0 as ::core::ffi::c_int;
                        ret = poll(
                            &raw mut fds,
                            1 as nfds_t,
                            5000 as ::core::ffi::c_int,
                        );
                        if !(ret < 0 as ::core::ffi::c_int
                            && *__errno_location() == EINTR)
                        {
                            break;
                        }
                    }
                    if ret > 0 as ::core::ffi::c_int
                        && php_zend_type_core::flags_any_set(fds.revents as ::core::ffi::c_int, POLLIN)
                    {
                        break;
                    }
                    fcgi_close(req, 1 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
                }
            }
        } else if php_zend_type_core::value_is_nonzero(in_shutdown) {
            return -(1 as ::core::ffi::c_int)
        }
        (*req).hook.on_read.expect("non-null function pointer")();
        let mut read_result: ::core::ffi::c_int = fcgi_read_request(req);
        if read_result == 1 as ::core::ffi::c_int {
            return (*req).fd
        } else if read_result == 0 as ::core::ffi::c_int {
            fcgi_close(req, 1 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
        }
    };
}
#[inline]
unsafe extern "C" fn open_packet(
    mut req: *mut fcgi_request,
    mut type_0: fcgi_request_type,
) -> *mut fcgi_header {
    (*req).out_hdr = (*req).out_pos as *mut fcgi_header;
    (*(*req).out_hdr).type_0 = type_0 as ::core::ffi::c_uchar;
    (*req).out_pos = (*req)
        .out_pos
        .offset(::core::mem::size_of::<fcgi_header>() as usize as isize);
    return (*req).out_hdr;
}
#[inline]
unsafe extern "C" fn close_packet(mut req: *mut fcgi_request) {
    if php_zend_type_core::ptr_is_present((*req).out_hdr.is_null()) {
        let mut len: ::core::ffi::c_int = (*req)
            .out_pos
            .offset_from(
                ((*req).out_hdr as *mut ::core::ffi::c_uchar)
                    .offset(::core::mem::size_of::<fcgi_header>() as usize as isize),
            ) as ::core::ffi::c_long as ::core::ffi::c_int;
        (*req).out_pos = (*req)
            .out_pos
            .offset(
                fcgi_make_header(
                    (*req).out_hdr,
                    (*(*req).out_hdr).type_0 as fcgi_request_type,
                    (*req).id,
                    len,
                ) as isize,
            );
        (*req).out_hdr = ::core::ptr::null_mut::<fcgi_header>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_flush(
    mut req: *mut fcgi_request,
    mut end: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0;
    close_packet(req);
    len = (*req)
        .out_pos
        .offset_from(&raw mut (*req).out_buf as *mut ::core::ffi::c_uchar)
        as ::core::ffi::c_long as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(end) {
        let mut rec: *mut fcgi_end_request_rec = (*req).out_pos
            as *mut fcgi_end_request_rec;
        fcgi_make_header(
            &raw mut (*rec).hdr,
            FCGI_END_REQUEST,
            (*req).id,
            ::core::mem::size_of::<fcgi_end_request>() as ::core::ffi::c_int,
        );
        (*rec).body.appStatusB3 = 0 as ::core::ffi::c_uchar;
        (*rec).body.appStatusB2 = 0 as ::core::ffi::c_uchar;
        (*rec).body.appStatusB1 = 0 as ::core::ffi::c_uchar;
        (*rec).body.appStatusB0 = 0 as ::core::ffi::c_uchar;
        (*rec).body.protocolStatus = FCGI_REQUEST_COMPLETE as ::core::ffi::c_int
            as ::core::ffi::c_uchar;
        len = (len as ::core::ffi::c_ulong)
            .wrapping_add(
                ::core::mem::size_of::<fcgi_end_request_rec>() as usize
                    as ::core::ffi::c_ulong,
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
    }
    if safe_write(
        req,
        &raw mut (*req).out_buf as *mut ::core::ffi::c_uchar
            as *const ::core::ffi::c_void,
        len as size_t,
    ) != len as ssize_t
    {
        (*req).keep = 0 as ::core::ffi::c_int;
        (*req).out_pos = &raw mut (*req).out_buf as *mut ::core::ffi::c_uchar;
        return 0 as ::core::ffi::c_int;
    }
    (*req).out_pos = &raw mut (*req).out_buf as *mut ::core::ffi::c_uchar;
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_write(
    mut req: *mut fcgi_request,
    mut type_0: fcgi_request_type,
    mut str: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut limit: ::core::ffi::c_int = 0;
    let mut rest: ::core::ffi::c_int = 0;
    if len <= 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*req).out_hdr.is_null())
        && (*(*req).out_hdr).type_0 as ::core::ffi::c_uint
            != type_0 as ::core::ffi::c_uint
    {
        close_packet(req);
    }
    limit = (::core::mem::size_of::<[::core::ffi::c_uchar; 8192]>() as usize)
        .wrapping_sub(
            (*req)
                .out_pos
                .offset_from(&raw mut (*req).out_buf as *mut ::core::ffi::c_uchar)
                as ::core::ffi::c_long as usize,
        ) as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent((*req).out_hdr.is_null()) {
        limit = (limit as ::core::ffi::c_ulong)
            .wrapping_sub(
                ::core::mem::size_of::<fcgi_header>() as usize as ::core::ffi::c_ulong,
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if limit < 0 as ::core::ffi::c_int {
            limit = 0 as ::core::ffi::c_int;
        }
    }
    if len < limit {
        if php_zend_type_core::ptr_is_absent((*req).out_hdr.is_null()) {
            open_packet(req, type_0);
        }
        (*req).out_pos = zend_mempcpy(
            (*req).out_pos as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            len as size_t,
        ) as *mut ::core::ffi::c_uchar;
    } else if len - limit
        < (::core::mem::size_of::<[::core::ffi::c_uchar; 8192]>() as usize)
            .wrapping_sub(::core::mem::size_of::<fcgi_header>() as usize)
            as ::core::ffi::c_int
    {
        if limit > 0 as ::core::ffi::c_int {
            if php_zend_type_core::ptr_is_absent((*req).out_hdr.is_null()) {
                open_packet(req, type_0);
            }
            (*req).out_pos = zend_mempcpy(
                (*req).out_pos as *mut ::core::ffi::c_void,
                str as *const ::core::ffi::c_void,
                limit as size_t,
            ) as *mut ::core::ffi::c_uchar;
        }
        if fcgi_flush(req, 0 as ::core::ffi::c_int) == 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if len > limit {
            open_packet(req, type_0);
            (*req).out_pos = zend_mempcpy(
                (*req).out_pos as *mut ::core::ffi::c_void,
                str.offset(limit as isize) as *const ::core::ffi::c_void,
                (len - limit) as size_t,
            ) as *mut ::core::ffi::c_uchar;
        }
    } else {
        let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut pad: ::core::ffi::c_int = 0;
        close_packet(req);
        while len - pos > 0xffff as ::core::ffi::c_int {
            open_packet(req, type_0);
            fcgi_make_header(
                (*req).out_hdr,
                type_0,
                (*req).id,
                0xfff8 as ::core::ffi::c_int,
            );
            (*req).out_hdr = ::core::ptr::null_mut::<fcgi_header>();
            if fcgi_flush(req, 0 as ::core::ffi::c_int) == 0 {
                return -(1 as ::core::ffi::c_int);
            }
            if safe_write(
                req,
                str.offset(pos as isize) as *const ::core::ffi::c_void,
                0xfff8 as size_t,
            ) != 0xfff8 as ::core::ffi::c_int as ssize_t
            {
                (*req).keep = 0 as ::core::ffi::c_int;
                return -(1 as ::core::ffi::c_int);
            }
            pos += 0xfff8 as ::core::ffi::c_int;
        }
        pad = (len - pos + 7 as ::core::ffi::c_int & !(7 as ::core::ffi::c_int))
            - (len - pos);
        rest = if php_zend_type_core::value_is_nonzero(pad) {
            8 as ::core::ffi::c_int - pad
        } else {
            0 as ::core::ffi::c_int
        };
        open_packet(req, type_0);
        fcgi_make_header((*req).out_hdr, type_0, (*req).id, len - pos - rest);
        (*req).out_hdr = ::core::ptr::null_mut::<fcgi_header>();
        if fcgi_flush(req, 0 as ::core::ffi::c_int) == 0 {
            return -(1 as ::core::ffi::c_int);
        }
        if safe_write(
            req,
            str.offset(pos as isize) as *const ::core::ffi::c_void,
            (len - pos - rest) as size_t,
        ) != (len - pos - rest) as ssize_t
        {
            (*req).keep = 0 as ::core::ffi::c_int;
            return -(1 as ::core::ffi::c_int);
        }
        if php_zend_type_core::value_is_nonzero(pad) {
            open_packet(req, type_0);
            (*req).out_pos = zend_mempcpy(
                (*req).out_pos as *mut ::core::ffi::c_void,
                str.offset(len as isize).offset(-(rest as isize))
                    as *const ::core::ffi::c_void,
                rest as size_t,
            ) as *mut ::core::ffi::c_uchar;
        }
    }
    return len;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_end(mut req: *mut fcgi_request) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if php_zend_type_core::value_is_zero((*req).ended) {
        ret = fcgi_flush(req, 1 as ::core::ffi::c_int);
        (*req).ended = 1 as ::core::ffi::c_int;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_finish_request(
    mut req: *mut fcgi_request,
    mut force_close: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if (*req).fd >= 0 as ::core::ffi::c_int {
        ret = fcgi_end(req);
        fcgi_close(req, force_close, 1 as ::core::ffi::c_int);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_has_env(mut req: *mut fcgi_request) -> ::core::ffi::c_int {
    return (php_zend_type_core::ptr_is_present(req.is_null()) && php_zend_type_core::value_is_nonzero((*req).has_env)) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_getenv(
    mut req: *mut fcgi_request,
    mut var: *const ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut val_len: ::core::ffi::c_uint = 0;
    if php_zend_type_core::ptr_is_absent(req.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return fcgi_hash_get(
        &raw mut (*req).env,
        if (var_len < 4 as ::core::ffi::c_int) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            var_len as ::core::ffi::c_uint
        } else {
            ((*var.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                << 2 as ::core::ffi::c_int)
                .wrapping_add(
                    (*var.offset((var_len - 2 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int,
                )
                .wrapping_add(
                    (*var.offset((var_len - 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int,
                )
                .wrapping_add(var_len as ::core::ffi::c_uint)
        },
        var as *mut ::core::ffi::c_char,
        var_len as ::core::ffi::c_uint,
        &raw mut val_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_quick_getenv(
    mut req: *mut fcgi_request,
    mut var: *const ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_int,
    mut hash_value: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_char {
    let mut val_len: ::core::ffi::c_uint = 0;
    return fcgi_hash_get(
        &raw mut (*req).env,
        hash_value,
        var as *mut ::core::ffi::c_char,
        var_len as ::core::ffi::c_uint,
        &raw mut val_len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_putenv(
    mut req: *mut fcgi_request,
    mut var: *mut ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_int,
    mut val: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(req.is_null()) {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        fcgi_hash_del(
            &raw mut (*req).env,
            if (var_len < 4 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                var_len as ::core::ffi::c_uint
            } else {
                ((*var.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (*var.offset((var_len - 2 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*var.offset((var_len - 1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int,
                    )
                    .wrapping_add(var_len as ::core::ffi::c_uint)
            },
            var,
            var_len as ::core::ffi::c_uint,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else {
        return fcgi_hash_set(
            &raw mut (*req).env,
            if (var_len < 4 as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
            {
                var_len as ::core::ffi::c_uint
            } else {
                ((*var.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uint)
                    << 2 as ::core::ffi::c_int)
                    .wrapping_add(
                        (*var.offset((var_len - 2 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int,
                    )
                    .wrapping_add(
                        (*var.offset((var_len - 1 as ::core::ffi::c_int) as isize)
                            as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int,
                    )
                    .wrapping_add(var_len as ::core::ffi::c_uint)
            },
            var,
            var_len as ::core::ffi::c_uint,
            val,
            strlen(val) as ::core::ffi::c_uint,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_quick_putenv(
    mut req: *mut fcgi_request,
    mut var: *mut ::core::ffi::c_char,
    mut var_len: ::core::ffi::c_int,
    mut hash_value: ::core::ffi::c_uint,
    mut val: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if php_zend_type_core::ptr_is_absent(val.is_null()) {
        fcgi_hash_del(
            &raw mut (*req).env,
            hash_value,
            var,
            var_len as ::core::ffi::c_uint,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else {
        return fcgi_hash_set(
            &raw mut (*req).env,
            hash_value,
            var,
            var_len as ::core::ffi::c_uint,
            val,
            strlen(val) as ::core::ffi::c_uint,
        )
    };
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_loadenv(
    mut req: *mut fcgi_request,
    mut func: fcgi_apply_func,
    mut array: *mut zval,
) {
    fcgi_hash_apply(&raw mut (*req).env, func, array as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_set_mgmt_var(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
    mut value: *const ::core::ffi::c_char,
    mut value_len: size_t,
) {
    let mut zvalue: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut key: *mut zend_string = zend_string_init(
        name,
        name_len,
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    let mut __z: *mut zval = &raw mut zvalue;
    let mut __s: *mut zend_string = zend_string_init(
        value,
        value_len,
        1 as ::core::ffi::c_int != 0,
    ) as *mut zend_string;
    (*__z).value.str_0 = __s as *mut zend_string;
    (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    zend_hash_add(&raw mut fcgi_mgmt_vars, key as *mut zend_string, &raw mut zvalue);
    zend_string_release_ex(key as *mut zend_string, 1 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_free_mgmt_var_cb(mut zv: *mut zval) {
    if 1 as ::core::ffi::c_int != 0 {
        free((*zv).value.str_0 as *mut ::core::ffi::c_void);
    } else {
        _efree((*zv).value.str_0 as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn fcgi_get_last_client_ip() -> *const ::core::ffi::c_char {
    static mut str: [::core::ffi::c_char; 46] = [0; 46];
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_INET {
        return inet_ntop(
            client_sa.sa.sa_family as ::core::ffi::c_int,
            &raw mut client_sa.sa_inet.sin_addr as *const ::core::ffi::c_void,
            &raw mut str as *mut ::core::ffi::c_char,
            INET6_ADDRSTRLEN as socklen_t,
        );
    }
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_INET6
        && ({
            let mut __a: *const in6_addr = &raw mut client_sa.sa_inet6.sin6_addr
                as *const in6_addr;
            ((*__a).__in6_u.__u6_addr32[0 as ::core::ffi::c_int as usize]
                == 0 as uint32_t
                && (*__a).__in6_u.__u6_addr32[1 as ::core::ffi::c_int as usize]
                    == 0 as uint32_t
                && (*__a).__in6_u.__u6_addr32[2 as ::core::ffi::c_int as usize]
                    == __bswap_32(0xffff as __uint32_t)) as ::core::ffi::c_int
        }) != 0
    {
        return inet_ntop(
            AF_INET,
            (&raw mut client_sa.sa_inet6.sin6_addr as *mut ::core::ffi::c_char)
                .offset(12 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
            &raw mut str as *mut ::core::ffi::c_char,
            INET6_ADDRSTRLEN as socklen_t,
        );
    }
    if client_sa.sa.sa_family as ::core::ffi::c_int == AF_INET6 {
        return inet_ntop(
            client_sa.sa.sa_family as ::core::ffi::c_int,
            &raw mut client_sa.sa_inet6.sin6_addr as *const ::core::ffi::c_void,
            &raw mut str as *mut ::core::ffi::c_char,
            INET6_ADDRSTRLEN as socklen_t,
        );
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TCP_NODELAY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const SIG_DFL: __sighandler_t = None;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGPIPE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const MAXFQDNLEN: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const SIGUSR1: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const ECONNABORTED: ::core::ffi::c_int = 103 as ::core::ffi::c_int;
pub const ENOTCONN: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MAXPATHLEN: ::core::ffi::c_int = PATH_MAX;

// Round 551: weak fcgi_log alias + extern declaration for the
// internal call sites (see fcgi_log_default above).
mod fcgi_log_extern {
    extern "C" {
        pub fn fcgi_log(
            type_0: ::core::ffi::c_int,
            format: *const ::core::ffi::c_char,
            ...
        );
    }
}
::core::arch::global_asm!(".weak fcgi_log\n.set fcgi_log, fcgi_log_default");
