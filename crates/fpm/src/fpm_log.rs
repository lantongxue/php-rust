// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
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
pub struct fpm_child_s {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _fcgi_request {
    _private: [u8; 0],
}
extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zend_llist_get_first_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn zend_llist_get_next_ex(
        l: *mut zend_llist,
        pos: *mut zend_llist_position,
    ) -> *mut ::core::ffi::c_void;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dup2(__fd: ::core::ffi::c_int, __fd2: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getpid() -> __pid_t;
    fn getppid() -> __pid_t;
    static mut sapi_globals: sapi_globals_struct;
    fn fcntl(
        __fd: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
    fn localtime(__timer: *const time_t) -> *mut tm;
    static mut fpm_worker_all_pools: *mut fpm_worker_pool_s;
    fn fpm_scoreboard_get() -> *mut fpm_scoreboard_s;
    fn fpm_scoreboard_proc_acquire(
        scoreboard: *mut fpm_scoreboard_s,
        child_index: ::core::ffi::c_int,
        nohang: ::core::ffi::c_int,
    ) -> *mut fpm_scoreboard_proc_s;
    fn fpm_scoreboard_proc_release(proc_0: *mut fpm_scoreboard_proc_s);
    fn fpm_scoreboard_get_tick() -> ::core::ffi::c_float;
    fn fpm_pctl_kill_all(signo: ::core::ffi::c_int);
    fn fcgi_get_last_client_ip() -> *const ::core::ffi::c_char;
    fn fcgi_getenv(
        req: *mut fcgi_request,
        var: *const ::core::ffi::c_char,
        var_len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn zlog_stream_init_ex(
        stream: *mut zlog_stream,
        flags: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
    );
    fn zlog_stream_set_wrapping(stream: *mut zlog_stream, wrap: zlog_bool);
    fn zlog_stream_start(stream: *mut zlog_stream);
    fn zlog_stream_format(
        stream: *mut zlog_stream,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ssize_t;
    fn zlog_stream_str(
        stream: *mut zlog_stream,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    ) -> ssize_t;
    fn zlog_stream_char(stream: *mut zlog_stream, c: ::core::ffi::c_char) -> ssize_t;
    fn zlog_stream_finish(stream: *mut zlog_stream) -> zlog_bool;
    fn zlog_stream_is_over_limit(stream: *mut zlog_stream) -> zlog_bool;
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
pub type __clock_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type gid_t = __gid_t;
pub type uid_t = __uid_t;
pub type pid_t = __pid_t;
pub type ssize_t = isize;
pub type clock_t = __clock_t;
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
pub struct _zend_fcall_info_cache {
    pub function_handler: *mut zend_function,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut zend_object,
    pub closure: *mut zend_object,
}
pub type zend_fcall_info_cache = _zend_fcall_info_cache;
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
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_post_entry {
    pub content_type: *mut ::core::ffi::c_char,
    pub content_type_len: uint32_t,
    pub post_reader: Option<unsafe extern "C" fn() -> ()>,
    pub post_handler: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut ::core::ffi::c_void) -> (),
    >,
}
pub type sapi_post_entry = _sapi_post_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_info {
    pub request_method: *const ::core::ffi::c_char,
    pub query_string: *mut ::core::ffi::c_char,
    pub cookie_data: *mut ::core::ffi::c_char,
    pub content_length: zend_long,
    pub path_translated: *mut ::core::ffi::c_char,
    pub request_uri: *mut ::core::ffi::c_char,
    pub request_body: *mut _php_stream,
    pub content_type: *const ::core::ffi::c_char,
    pub headers_only: bool,
    pub no_headers: bool,
    pub headers_read: bool,
    pub post_entry: *mut sapi_post_entry,
    pub content_type_dup: *mut ::core::ffi::c_char,
    pub auth_user: *mut ::core::ffi::c_char,
    pub auth_password: *mut ::core::ffi::c_char,
    pub auth_digest: *mut ::core::ffi::c_char,
    pub argv0: *mut ::core::ffi::c_char,
    pub current_user: *mut ::core::ffi::c_char,
    pub current_user_length: ::core::ffi::c_int,
    pub argc: ::core::ffi::c_int,
    pub argv: *mut *mut ::core::ffi::c_char,
    pub proto_num: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sapi_request_parse_body_context {
    pub throw_exceptions: bool,
    pub options_cache: [C2RustUnnamed_15; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub set: bool,
    pub value: zend_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _sapi_globals_struct {
    pub server_context: *mut ::core::ffi::c_void,
    pub request_info: sapi_request_info,
    pub sapi_headers: sapi_headers_struct,
    pub read_post_bytes: int64_t,
    pub post_read: ::core::ffi::c_uchar,
    pub headers_sent: ::core::ffi::c_uchar,
    pub global_stat: zend_stat_t,
    pub default_mimetype: *mut ::core::ffi::c_char,
    pub default_charset: *mut ::core::ffi::c_char,
    pub rfc1867_uploaded_files: *mut HashTable,
    pub post_max_size: zend_long,
    pub options: ::core::ffi::c_int,
    pub sapi_started: bool,
    pub global_request_time: ::core::ffi::c_double,
    pub known_post_content_types: HashTable,
    pub callback_func: zval,
    pub fci_cache: zend_fcall_info_cache,
    pub request_parse_body_context: sapi_request_parse_body_context,
}
pub type sapi_globals_struct = _sapi_globals_struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tms {
    pub tms_utime: clock_t,
    pub tms_stime: clock_t,
    pub tms_cutime: clock_t,
    pub tms_cstime: clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct key_value_s {
    pub next: *mut key_value_s,
    pub key: *mut ::core::ffi::c_char,
    pub value: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_worker_pool_config_s {
    pub name: *mut ::core::ffi::c_char,
    pub prefix: *mut ::core::ffi::c_char,
    pub user: *mut ::core::ffi::c_char,
    pub group: *mut ::core::ffi::c_char,
    pub listen_address: *mut ::core::ffi::c_char,
    pub listen_backlog: ::core::ffi::c_int,
    pub listen_owner: *mut ::core::ffi::c_char,
    pub listen_group: *mut ::core::ffi::c_char,
    pub listen_mode: *mut ::core::ffi::c_char,
    pub listen_allowed_clients: *mut ::core::ffi::c_char,
    pub process_priority: ::core::ffi::c_int,
    pub process_dumpable: ::core::ffi::c_int,
    pub pm: ::core::ffi::c_int,
    pub pm_max_children: ::core::ffi::c_int,
    pub pm_start_servers: ::core::ffi::c_int,
    pub pm_min_spare_servers: ::core::ffi::c_int,
    pub pm_max_spare_servers: ::core::ffi::c_int,
    pub pm_max_spawn_rate: ::core::ffi::c_int,
    pub pm_process_idle_timeout: ::core::ffi::c_int,
    pub pm_max_requests: ::core::ffi::c_int,
    pub pm_status_path: *mut ::core::ffi::c_char,
    pub pm_status_listen: *mut ::core::ffi::c_char,
    pub ping_path: *mut ::core::ffi::c_char,
    pub ping_response: *mut ::core::ffi::c_char,
    pub access_log: *mut ::core::ffi::c_char,
    pub access_format: *mut ::core::ffi::c_char,
    pub access_suppress_paths: *mut key_value_s,
    pub slowlog: *mut ::core::ffi::c_char,
    pub request_slowlog_timeout: ::core::ffi::c_int,
    pub request_slowlog_trace_depth: ::core::ffi::c_int,
    pub request_terminate_timeout: ::core::ffi::c_int,
    pub request_terminate_timeout_track_finished: ::core::ffi::c_int,
    pub rlimit_files: ::core::ffi::c_int,
    pub rlimit_core: ::core::ffi::c_int,
    pub chroot: *mut ::core::ffi::c_char,
    pub chdir: *mut ::core::ffi::c_char,
    pub catch_workers_output: ::core::ffi::c_int,
    pub decorate_workers_output: ::core::ffi::c_int,
    pub clear_env: ::core::ffi::c_int,
    pub security_limit_extensions: *mut ::core::ffi::c_char,
    pub env: *mut key_value_s,
    pub php_admin_values: *mut key_value_s,
    pub php_values: *mut key_value_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_worker_pool_s {
    pub next: *mut fpm_worker_pool_s,
    pub shared: *mut fpm_worker_pool_s,
    pub config: *mut fpm_worker_pool_config_s,
    pub user: *mut ::core::ffi::c_char,
    pub home: *mut ::core::ffi::c_char,
    pub listen_address_domain: fpm_address_domain,
    pub listening_socket: ::core::ffi::c_int,
    pub set_uid: uid_t,
    pub set_gid: gid_t,
    pub set_user: *mut ::core::ffi::c_char,
    pub socket_uid: uid_t,
    pub socket_gid: gid_t,
    pub socket_mode: ::core::ffi::c_int,
    pub children: *mut fpm_child_s,
    pub running_children: ::core::ffi::c_int,
    pub idle_spawn_rate: ::core::ffi::c_int,
    pub warn_max_children: ::core::ffi::c_int,
    pub scoreboard: *mut fpm_scoreboard_s,
    pub log_fd: ::core::ffi::c_int,
    pub limit_extensions: *mut *mut ::core::ffi::c_char,
    pub ondemand_event: *mut fpm_event_s,
    pub socket_event_set: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_event_s {
    pub fd: ::core::ffi::c_int,
    pub timeout: timeval,
    pub frequency: timeval,
    pub callback: Option<
        unsafe extern "C" fn(
            *mut fpm_event_s,
            ::core::ffi::c_short,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    pub arg: *mut ::core::ffi::c_void,
    pub flags: ::core::ffi::c_int,
    pub index: ::core::ffi::c_int,
    pub which: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_scoreboard_s {
    pub c2rust_unnamed: C2RustUnnamed_17,
    pub writer_active: atomic_t,
    pub reader_count: ::core::ffi::c_uint,
    pub pool: [::core::ffi::c_char; 32],
    pub pm: ::core::ffi::c_int,
    pub start_epoch: time_t,
    pub idle: ::core::ffi::c_int,
    pub active: ::core::ffi::c_int,
    pub active_max: ::core::ffi::c_int,
    pub requests: ::core::ffi::c_ulong,
    pub max_children_reached: ::core::ffi::c_uint,
    pub lq: ::core::ffi::c_int,
    pub lq_max: ::core::ffi::c_int,
    pub lq_len: ::core::ffi::c_uint,
    pub nprocs: ::core::ffi::c_uint,
    pub free_proc: ::core::ffi::c_int,
    pub slow_rq: ::core::ffi::c_ulong,
    pub memory_peak: size_t,
    pub shared: *mut fpm_scoreboard_s,
    pub procs: [fpm_scoreboard_proc_s; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_scoreboard_proc_s {
    pub c2rust_unnamed: C2RustUnnamed_16,
    pub used: ::core::ffi::c_int,
    pub start_epoch: time_t,
    pub pid: pid_t,
    pub requests: ::core::ffi::c_ulong,
    pub request_stage: fpm_request_stage_e,
    pub accepted: timeval,
    pub duration: timeval,
    pub accepted_epoch: time_t,
    pub tv: timeval,
    pub request_uri: [::core::ffi::c_char; 512],
    pub query_string: [::core::ffi::c_char; 2048],
    pub request_method: [::core::ffi::c_char; 16],
    pub content_length: size_t,
    pub script_filename: [::core::ffi::c_char; 512],
    pub auth_user: [::core::ffi::c_char; 32],
    pub cpu_accepted: tms,
    pub cpu_duration: timeval,
    pub last_request_cpu: tms,
    pub last_request_cpu_duration: timeval,
    pub memory: size_t,
}
pub type fpm_request_stage_e = ::core::ffi::c_uint;
pub const FPM_REQUEST_FINISHED: fpm_request_stage_e = 6;
pub const FPM_REQUEST_END: fpm_request_stage_e = 5;
pub const FPM_REQUEST_EXECUTING: fpm_request_stage_e = 4;
pub const FPM_REQUEST_INFO: fpm_request_stage_e = 3;
pub const FPM_REQUEST_READING_HEADERS: fpm_request_stage_e = 2;
pub const FPM_REQUEST_ACCEPTING: fpm_request_stage_e = 1;
pub const FPM_REQUEST_CREATING: fpm_request_stage_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type atomic_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub type zlog_bool = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zlog_stream {
    pub flags: ::core::ffi::c_int,
    pub use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [u8; 2],
    pub c2rust_padding: [u8; 2],
    pub fd: ::core::ffi::c_int,
    pub line: ::core::ffi::c_int,
    pub child_pid: ::core::ffi::c_int,
    pub function: *const ::core::ffi::c_char,
    pub buf: zlog_stream_buffer,
    pub len: size_t,
    pub buf_init_size: size_t,
    pub prefix_len: size_t,
    pub msg_prefix: *mut ::core::ffi::c_char,
    pub msg_prefix_len: size_t,
    pub msg_suffix: *mut ::core::ffi::c_char,
    pub msg_suffix_len: size_t,
    pub msg_final_suffix: *mut ::core::ffi::c_char,
    pub msg_final_suffix_len: size_t,
}
// Hand-written bitfield accessors (round 549, after round 514): c2rust-bitfields derive dropped, layout mirrors C.
impl zlog_stream {
    pub fn use_syslog(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 0) & 1) as u32
    }
    pub fn set_use_syslog(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 0)) | ((value & 1) << 0);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_fd(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 1) & 1) as u32
    }
    pub fn set_use_fd(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 1)) | ((value & 1) << 1);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 2) & 1) as u32
    }
    pub fn set_use_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 2)) | ((value & 1) << 2);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_stderr(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 3) & 1) as u32
    }
    pub fn set_use_stderr(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 3)) | ((value & 1) << 3);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn prefix_buffer(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 4) & 1) as u32
    }
    pub fn set_prefix_buffer(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 4)) | ((value & 1) << 4);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn finished(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 5) & 1) as u32
    }
    pub fn set_finished(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 5)) | ((value & 1) << 5);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn full(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 6) & 1) as u32
    }
    pub fn set_full(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 6)) | ((value & 1) << 6);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn wrap(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 7) & 1) as u32
    }
    pub fn set_wrap(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 7)) | ((value & 1) << 7);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn msg_quote(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 8) & 1) as u32
    }
    pub fn set_msg_quote(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 8)) | ((value & 1) << 8);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn decorate(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 9) & 1) as u32
    }
    pub fn set_decorate(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 9)) | ((value & 1) << 9);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn is_stdout(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 10) & 1) as u32
    }
    pub fn set_is_stdout(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 10)) | ((value & 1) << 10);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn over_limit(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 11) & 1) as u32
    }
    pub fn set_over_limit(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 11)) | ((value & 1) << 11);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
    pub fn use_external_logger(&self) -> u32 {
        ((u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger) >> 12) & 1) as u32
    }
    pub fn set_use_external_logger(&mut self, value: u32) {
        let value = value as u16;
        let mut bits = u16::from_le_bytes(self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger);
        bits = (bits & !(1 << 12)) | ((value & 1) << 12);
        self.use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger = bits.to_le_bytes();
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zlog_stream_buffer {
    pub data: *mut ::core::ffi::c_char,
    pub size: size_t,
}
pub const ZLOG_ERROR: C2RustUnnamed_18 = 4;
pub const ZLOG_NOTICE: C2RustUnnamed_18 = 2;
pub const ZLOG_WARNING: C2RustUnnamed_18 = 3;
pub type fcgi_request = _fcgi_request;
pub const ZLOG_DEBUG: C2RustUnnamed_18 = 1;
pub type C2RustUnnamed_18 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_18 = 5;
pub const O_WRONLY: ::core::ffi::c_int = 0o1 as ::core::ffi::c_int;
pub const O_CREAT: ::core::ffi::c_int = 0o100 as ::core::ffi::c_int;
pub const O_APPEND: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const S_IRUSR: ::core::ffi::c_int = __S_IREAD;
pub const S_IWUSR: ::core::ffi::c_int = __S_IWRITE;
static mut fpm_log_format: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut fpm_log_fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut fpm_access_suppress_paths: *mut key_value_s = ::core::ptr::null::<
    key_value_s,
>() as *mut key_value_s;
static mut fpm_log_stream: zlog_stream = zlog_stream {
    flags: 0,
    use_syslog_use_fd_use_buffer_use_stderr_prefix_buffer_finished_full_wrap_msg_quote_decorate_is_stdout_over_limit_use_external_logger: [0; 2],
    c2rust_padding: [0; 2],
    fd: 0,
    line: 0,
    child_pid: 0,
    function: ::core::ptr::null::<::core::ffi::c_char>(),
    buf: zlog_stream_buffer {
        data: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        size: 0,
    },
    len: 0,
    buf_init_size: 0,
    prefix_len: 0,
    msg_prefix: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    msg_prefix_len: 0,
    msg_suffix: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    msg_suffix_len: 0,
    msg_final_suffix: ::core::ptr::null::<::core::ffi::c_char>()
        as *mut ::core::ffi::c_char,
    msg_final_suffix_len: 0,
};
#[no_mangle]
pub unsafe extern "C" fn fpm_log_open(
    mut reopen: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut wp: *mut fpm_worker_pool_s = ::core::ptr::null_mut::<fpm_worker_pool_s>();
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut fd: ::core::ffi::c_int = 0;
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if !(*(*wp).config).access_log.is_null() {
            ret = 0 as ::core::ffi::c_int;
            fd = open(
                (*(*wp).config).access_log,
                O_WRONLY | O_APPEND | O_CREAT,
                S_IRUSR | S_IWUSR,
            );
            if 0 as ::core::ffi::c_int > fd {
                zlog_ex(
                    b"fpm_log_open\0" as *const u8 as *const ::core::ffi::c_char,
                    43 as ::core::ffi::c_int,
                    ZLOG_ERROR as ::core::ffi::c_int | 0x100 as ::core::ffi::c_int,
                    b"failed to open access log (%s)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*(*wp).config).access_log,
                );
                return -(1 as ::core::ffi::c_int);
            } else {
                zlog_ex(
                    b"fpm_log_open\0" as *const u8 as *const ::core::ffi::c_char,
                    46 as ::core::ffi::c_int,
                    ZLOG_DEBUG as ::core::ffi::c_int,
                    b"open access log (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*wp).config).access_log,
                );
            }
            if php_zend_type_core::value_is_nonzero(reopen) {
                dup2(fd, (*wp).log_fd);
                close(fd);
                fd = (*wp).log_fd;
                fpm_pctl_kill_all(SIGQUIT);
            } else {
                (*wp).log_fd = fd;
            }
            if 0 as ::core::ffi::c_int
                > fcntl(fd, F_SETFD, fcntl(fd, F_GETFD) | FD_CLOEXEC)
            {
                zlog_ex(
                    b"fpm_log_open\0" as *const u8 as *const ::core::ffi::c_char,
                    59 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"failed to change attribute of access_log\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        wp = (*wp).next;
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_log_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(wp.is_null()) || php_zend_type_core::ptr_is_absent((*wp).config.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    if !(*(*wp).config).access_log.is_null()
        && *(*(*wp).config).access_log as ::core::ffi::c_int != 0
    {
        if !(*(*wp).config).access_format.is_null() {
            fpm_log_format = strdup((*(*wp).config).access_format);
        }
    }
    let mut kv: *mut key_value_s = (*(*wp).config).access_suppress_paths;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        let mut kvcopy: *mut key_value_s = calloc(
            1 as size_t,
            ::core::mem::size_of::<key_value_s>() as size_t,
        ) as *mut key_value_s;
        if php_zend_type_core::ptr_is_absent(kvcopy.is_null()) {
            zlog_ex(
                b"fpm_log_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                83 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"unable to allocate memory while opening the access log\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        (*kvcopy).value = strdup((*kv).value);
        (*kvcopy).next = fpm_access_suppress_paths;
        fpm_access_suppress_paths = kvcopy;
        kv = (*kv).next;
    }
    if fpm_log_fd == -(1 as ::core::ffi::c_int) {
        fpm_log_fd = (*wp).log_fd;
    }
    zlog_stream_init_ex(&raw mut fpm_log_stream, ZLOG_ACCESS_LOG, fpm_log_fd);
    zlog_stream_set_wrapping(&raw mut fpm_log_stream, 0 as zlog_bool);
    wp = fpm_worker_all_pools;
    while php_zend_type_core::ptr_is_present(wp.is_null()) {
        if (*wp).log_fd > -(1 as ::core::ffi::c_int) && (*wp).log_fd != fpm_log_fd {
            close((*wp).log_fd);
            (*wp).log_fd = -(1 as ::core::ffi::c_int);
        }
        wp = (*wp).next;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_log_write(
    mut log_format: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut test: bool = false;
    let mut token: bool = false_0 != 0;
    let mut proc_0: fpm_scoreboard_proc_s = fpm_scoreboard_proc_s {
        c2rust_unnamed: C2RustUnnamed_16 { lock: 0 },
        used: 0,
        start_epoch: 0,
        pid: 0,
        requests: 0,
        request_stage: FPM_REQUEST_CREATING,
        accepted: timeval { tv_sec: 0, tv_usec: 0 },
        duration: timeval { tv_sec: 0, tv_usec: 0 },
        accepted_epoch: 0,
        tv: timeval { tv_sec: 0, tv_usec: 0 },
        request_uri: [0; 512],
        query_string: [0; 2048],
        request_method: [0; 16],
        content_length: 0,
        script_filename: [0; 512],
        auth_user: [0; 32],
        cpu_accepted: tms {
            tms_utime: 0,
            tms_stime: 0,
            tms_cutime: 0,
            tms_cstime: 0,
        },
        cpu_duration: timeval { tv_sec: 0, tv_usec: 0 },
        last_request_cpu: tms {
            tms_utime: 0,
            tms_stime: 0,
            tms_cutime: 0,
            tms_cstime: 0,
        },
        last_request_cpu_duration: timeval { tv_sec: 0, tv_usec: 0 },
        memory: 0,
    };
    let mut proc_p: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut scoreboard: *mut fpm_scoreboard_s = ::core::ptr::null_mut::<
        fpm_scoreboard_s,
    >();
    let mut stream: *mut zlog_stream = ::core::ptr::null_mut::<zlog_stream>();
    let mut tmp: [::core::ffi::c_char; 129] = [0; 129];
    let mut format: [::core::ffi::c_char; 129] = [0; 129];
    let mut now_epoch: time_t = 0;
    let mut tms_total: clock_t = 0;
    if php_zend_type_core::ptr_is_absent(log_format.is_null())
        && (php_zend_type_core::ptr_is_absent(fpm_log_format.is_null()) || fpm_log_fd == -(1 as ::core::ffi::c_int))
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::ptr_is_absent(log_format.is_null()) {
        log_format = fpm_log_format;
        test = false_0 != 0;
    } else {
        test = true_0 != 0;
    }
    now_epoch = time(::core::ptr::null_mut::<time_t>());
    if !test {
        scoreboard = fpm_scoreboard_get();
        if php_zend_type_core::ptr_is_absent(scoreboard.is_null()) {
            zlog_ex(
                b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                138 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"unable to get scoreboard while preparing the access log\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        proc_p = fpm_scoreboard_proc_acquire(
            ::core::ptr::null_mut::<fpm_scoreboard_s>(),
            -(1 as ::core::ffi::c_int),
            0 as ::core::ffi::c_int,
        );
        if php_zend_type_core::ptr_is_absent(proc_p.is_null()) {
            zlog_ex(
                b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                143 as ::core::ffi::c_int,
                ZLOG_WARNING as ::core::ffi::c_int,
                b"[pool %s] Unable to acquire shm slot while preparing the access log\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*scoreboard).pool as *mut ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        proc_0 = *proc_p;
        fpm_scoreboard_proc_release(proc_p);
        if (fpm_access_log_suppress(&raw mut proc_0) != 0) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    s = log_format;
    stream = &raw mut fpm_log_stream;
    zlog_stream_start(stream);
    while *s as ::core::ffi::c_int != '\0' as i32 {
        if !token && *s as ::core::ffi::c_int == '%' as i32 {
            token = true_0 != 0;
            memset(
                &raw mut format as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                '\0' as i32,
                ::core::mem::size_of::<[::core::ffi::c_char; 129]>() as size_t,
            );
            s = s.offset(1);
        } else if token {
            token = false_0 != 0;
            match *s as ::core::ffi::c_int {
                37 => {
                    zlog_stream_char(stream, '%' as i32 as ::core::ffi::c_char);
                }
                67 => {
                    if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"total\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            tms_total = proc_0.last_request_cpu.tms_utime
                                + proc_0.last_request_cpu.tms_stime
                                + proc_0.last_request_cpu.tms_cutime
                                + proc_0.last_request_cpu.tms_cstime;
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"user\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        if !test {
                            tms_total = proc_0.last_request_cpu.tms_utime
                                + proc_0.last_request_cpu.tms_cutime;
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"system\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        if !test {
                            tms_total = proc_0.last_request_cpu.tms_stime
                                + proc_0.last_request_cpu.tms_cstime;
                        }
                    } else {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            190 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"only 'total', 'user' or 'system' are allowed as a modifier for %%%c ('%s')\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *s as ::core::ffi::c_int,
                            &raw mut format as *mut ::core::ffi::c_char,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                    if !test {
                        zlog_stream_format(
                            stream,
                            b"%.2f\0" as *const u8 as *const ::core::ffi::c_char,
                            (tms_total as ::core::ffi::c_float
                                / fpm_scoreboard_get_tick()) as ::core::ffi::c_double
                                / (proc_0.cpu_duration.tv_sec as ::core::ffi::c_double
                                    + proc_0.cpu_duration.tv_usec as ::core::ffi::c_double
                                        / 1000000.0f64) * 100.0f64,
                        );
                    }
                }
                100 => {
                    if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"seconds\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%.3f\0" as *const u8 as *const ::core::ffi::c_char,
                                proc_0.duration.tv_sec as ::core::ffi::c_double
                                    + proc_0.duration.tv_usec as ::core::ffi::c_double
                                        / 1000000.0f64,
                            );
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"milliseconds\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"milli\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"miliseconds\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"mili\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%.3f\0" as *const u8 as *const ::core::ffi::c_char,
                                proc_0.duration.tv_sec as ::core::ffi::c_double * 1000.0f64
                                    + proc_0.duration.tv_usec as ::core::ffi::c_double
                                        / 1000.0f64,
                            );
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"microseconds\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"micro\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                                (proc_0.duration.tv_sec as ::core::ffi::c_ulong)
                                    .wrapping_mul(1000000 as ::core::ffi::c_ulong)
                                    .wrapping_add(
                                        proc_0.duration.tv_usec as ::core::ffi::c_ulong,
                                    ),
                            );
                        }
                    } else {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            224 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"only 'seconds', 'milli', 'milliseconds', 'micro' or 'microseconds' are allowed as a modifier for %%%c ('%s')\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *s as ::core::ffi::c_int,
                            &raw mut format as *mut ::core::ffi::c_char,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                }
                101 => {
                    if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                    {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            232 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"the name of the environment variable must be set between embraces for %%%c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *s as ::core::ffi::c_int,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    if !test {
                        let mut env: *mut ::core::ffi::c_char = fcgi_getenv(
                            sapi_globals.server_context as *mut fcgi_request,
                            &raw mut format as *mut ::core::ffi::c_char,
                            strlen(&raw mut format as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_int,
                        );
                        zlog_stream_cstr(
                            stream,
                            if php_zend_type_core::ptr_is_present(env.is_null()) {
                                env as *const ::core::ffi::c_char
                            } else {
                                b"-\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                }
                102 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            if *(&raw mut proc_0.script_filename
                                as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
                            {
                                &raw mut proc_0.script_filename as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_char
                            } else {
                                b"-\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                108 => {
                    if !test {
                        zlog_stream_format(
                            stream,
                            b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                            proc_0.content_length,
                        );
                    }
                }
                109 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            if *(&raw mut proc_0.request_method
                                as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
                            {
                                &raw mut proc_0.request_method as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_char
                            } else {
                                b"-\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                77 => {
                    if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"bytes\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                                proc_0.memory,
                            );
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"kilobytes\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"kilo\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                                proc_0.memory.wrapping_div(1024 as size_t),
                            );
                        }
                    } else if strcasecmp(
                        &raw mut format as *mut ::core::ffi::c_char,
                        b"megabytes\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                        || strcasecmp(
                            &raw mut format as *mut ::core::ffi::c_char,
                            b"mega\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                    {
                        if !test {
                            zlog_stream_format(
                                stream,
                                b"%zu\0" as *const u8 as *const ::core::ffi::c_char,
                                proc_0
                                    .memory
                                    .wrapping_div(1024 as size_t)
                                    .wrapping_div(1024 as size_t),
                            );
                        }
                    } else {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            281 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"only 'bytes', 'kilo', 'kilobytes', 'mega' or 'megabytes' are allowed as a modifier for %%%c ('%s')\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *s as ::core::ffi::c_int,
                            &raw mut format as *mut ::core::ffi::c_char,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                }
                110 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            if (*scoreboard).pool[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int != 0
                            {
                                &raw mut (*scoreboard).pool as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_char
                            } else {
                                b"-\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                111 => {
                    if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        == '\0' as i32
                    {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            295 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"the name of the header must be set between embraces for %%%c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            *s as ::core::ffi::c_int,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                    if !test {
                        let mut h: *mut sapi_header_struct = ::core::ptr::null_mut::<
                            sapi_header_struct,
                        >();
                        let mut pos: zend_llist_position = ::core::ptr::null_mut::<
                            zend_llist_element,
                        >();
                        let mut sapi_headers: *mut sapi_headers_struct = &raw mut sapi_globals
                            .sapi_headers;
                        let mut format_len: size_t = strlen(
                            &raw mut format as *mut ::core::ffi::c_char,
                        );
                        let mut written: ssize_t = 0 as ssize_t;
                        h = zend_llist_get_first_ex(
                            &raw mut (*sapi_headers).headers,
                            &raw mut pos,
                        ) as *mut sapi_header_struct;
                        while php_zend_type_core::ptr_is_present(h.is_null()) {
                            let mut header: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            if php_zend_type_core::value_is_zero((*h).header_len) {
                                h = zend_llist_get_next_ex(
                                    &raw mut (*sapi_headers).headers,
                                    &raw mut pos,
                                ) as *mut sapi_header_struct;
                            } else if strstr(
                                    (*h).header,
                                    &raw mut format as *mut ::core::ffi::c_char,
                                )
                                .is_null()
                            {
                                h = zend_llist_get_next_ex(
                                    &raw mut (*sapi_headers).headers,
                                    &raw mut pos,
                                ) as *mut sapi_header_struct;
                            } else if (*h).header_len
                                <= format_len.wrapping_add(2 as size_t)
                            {
                                h = zend_llist_get_next_ex(
                                    &raw mut (*sapi_headers).headers,
                                    &raw mut pos,
                                ) as *mut sapi_header_struct;
                            } else if *(*h).header.offset(format_len as isize)
                                as ::core::ffi::c_int != ':' as i32
                                || *(*h)
                                    .header
                                    .offset(format_len.wrapping_add(1 as size_t) as isize)
                                    as ::core::ffi::c_int != ' ' as i32
                            {
                                h = zend_llist_get_next_ex(
                                    &raw mut (*sapi_headers).headers,
                                    &raw mut pos,
                                ) as *mut sapi_header_struct;
                            } else {
                                header = (*h)
                                    .header
                                    .offset(format_len as isize)
                                    .offset(2 as ::core::ffi::c_int as isize);
                                written
                                    += zlog_stream_cstr(
                                        stream,
                                        if php_zend_type_core::ptr_is_present(header.is_null()) && php_zend_type_core::value_is_nonzero(*header as ::core::ffi::c_int) {
                                            header as *const ::core::ffi::c_char
                                        } else {
                                            b"-\0" as *const u8 as *const ::core::ffi::c_char
                                        },
                                    );
                                break;
                            }
                        }
                        if php_zend_type_core::value_is_zero(written) {
                            zlog_stream_char(stream, '-' as i32 as ::core::ffi::c_char);
                        }
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                }
                112 => {
                    if !test {
                        zlog_stream_format(
                            stream,
                            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                            getpid() as ::core::ffi::c_long,
                        );
                    }
                }
                80 => {
                    if !test {
                        zlog_stream_format(
                            stream,
                            b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                            getppid() as ::core::ffi::c_long,
                        );
                    }
                }
                113 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            &raw mut proc_0.query_string as *mut ::core::ffi::c_char,
                        );
                    }
                }
                81 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            if *(&raw mut proc_0.query_string
                                as *mut ::core::ffi::c_char) as ::core::ffi::c_int != 0
                            {
                                b"?\0" as *const u8 as *const ::core::ffi::c_char
                            } else {
                                b"\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                114 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            &raw mut proc_0.request_uri as *mut ::core::ffi::c_char,
                        );
                    }
                }
                82 => {
                    if !test {
                        let mut tmp_0: *const ::core::ffi::c_char = fcgi_get_last_client_ip();
                        zlog_stream_cstr(
                            stream,
                            if php_zend_type_core::ptr_is_present(tmp_0.is_null()) {
                                tmp_0
                            } else {
                                b"-\0" as *const u8 as *const ::core::ffi::c_char
                            },
                        );
                    }
                }
                115 => {
                    if !test {
                        zlog_stream_format(
                            stream,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            sapi_globals.sapi_headers.http_response_code,
                        );
                    }
                }
                84 | 116 => {
                    if !test {
                        let mut t: *mut time_t = ::core::ptr::null_mut::<time_t>();
                        if *s as ::core::ffi::c_int == 't' as i32 {
                            t = &raw mut proc_0.accepted_epoch;
                        } else {
                            t = &raw mut now_epoch;
                        }
                        if format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            == '\0' as i32
                        {
                            strftime(
                                &raw mut tmp as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 129]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                                b"%d/%b/%Y:%H:%M:%S %z\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                localtime(t),
                            );
                        } else {
                            strftime(
                                &raw mut tmp as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<[::core::ffi::c_char; 129]>()
                                    as size_t)
                                    .wrapping_sub(1 as size_t),
                                &raw mut format as *mut ::core::ffi::c_char,
                                localtime(t),
                            );
                        }
                        zlog_stream_cstr(
                            stream,
                            &raw mut tmp as *mut ::core::ffi::c_char,
                        );
                    }
                    format[0 as ::core::ffi::c_int as usize] = '\0' as i32
                        as ::core::ffi::c_char;
                }
                117 => {
                    if !test {
                        zlog_stream_cstr(
                            stream,
                            &raw mut proc_0.auth_user as *mut ::core::ffi::c_char,
                        );
                    }
                }
                123 => {
                    token = 1 as ::core::ffi::c_int != 0;
                    let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    let mut l: size_t = 0;
                    s = s.offset(1);
                    start = s;
                    while *s as ::core::ffi::c_int != '\0' as i32 {
                        if *s as ::core::ffi::c_int == '}' as i32 {
                            l = s.offset_from(start) as ::core::ffi::c_long as size_t;
                            if l
                                >= (::core::mem::size_of::<[::core::ffi::c_char; 129]>()
                                    as usize)
                                    .wrapping_sub(1 as usize)
                            {
                                l = (::core::mem::size_of::<[::core::ffi::c_char; 129]>()
                                    as usize)
                                    .wrapping_sub(1 as usize) as size_t;
                            }
                            memcpy(
                                &raw mut format as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                start as *const ::core::ffi::c_void,
                                l,
                            );
                            format[l as usize] = '\0' as i32 as ::core::ffi::c_char;
                            break;
                        } else {
                            s = s.offset(1);
                        }
                    }
                    if *s.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == '\0' as i32
                    {
                        zlog_ex(
                            b"fpm_log_write\0" as *const u8
                                as *const ::core::ffi::c_char,
                            432 as ::core::ffi::c_int,
                            ZLOG_WARNING as ::core::ffi::c_int,
                            b"missing closing embrace in the access.format\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                _ => {
                    zlog_ex(
                        b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                        439 as ::core::ffi::c_int,
                        ZLOG_WARNING as ::core::ffi::c_int,
                        b"Invalid token in the access.format (%%%c)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *s as ::core::ffi::c_int,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
            if *s as ::core::ffi::c_int != '}' as i32
                && format[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    != '\0' as i32
            {
                zlog_ex(
                    b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                    444 as ::core::ffi::c_int,
                    ZLOG_WARNING as ::core::ffi::c_int,
                    b"embrace is not allowed for modifier %%%c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *s as ::core::ffi::c_int,
                );
                return -(1 as ::core::ffi::c_int);
            }
            s = s.offset(1);
            if !(zlog_stream_is_over_limit(stream) != 0) {
                continue;
            }
            zlog_ex(
                b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                450 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"the log buffer is over the configured limit. The access log request has been truncated.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            break;
        } else if zlog_stream_is_over_limit(stream) != 0 {
            zlog_ex(
                b"fpm_log_write\0" as *const u8 as *const ::core::ffi::c_char,
                457 as ::core::ffi::c_int,
                ZLOG_NOTICE as ::core::ffi::c_int,
                b"the log buffer is over the configured limit. The access log request has been truncated.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            break;
        } else {
            if !test {
                zlog_stream_char(stream, *s);
            }
            s = s.offset(1);
        }
    }
    if !test {
        zlog_stream_finish(stream);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_access_log_suppress(
    mut proc_0: *mut fpm_scoreboard_proc_s,
) -> ::core::ffi::c_int {
    if (*proc_0).query_string[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        != '\0' as i32
    {
        return 0 as ::core::ffi::c_int;
    }
    if strcmp(
        &raw mut (*proc_0).request_method as *mut ::core::ffi::c_char,
        b"GET\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int
        && strcmp(
            &raw mut (*proc_0).request_method as *mut ::core::ffi::c_char,
            b"HEAD\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if sapi_globals.sapi_headers.http_response_code < 200 as ::core::ffi::c_int
        || sapi_globals.sapi_headers.http_response_code > 299 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_positive(sapi_globals.request_info.content_length) {
        return 0 as ::core::ffi::c_int;
    }
    let mut kv: *mut key_value_s = fpm_access_suppress_paths;
    while php_zend_type_core::ptr_is_present(kv.is_null()) {
        if php_zend_type_core::ptr_is_present((*kv).value.is_null())
            && strcmp(
                (*kv).value,
                &raw mut (*proc_0).request_uri as *mut ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            return 1 as ::core::ffi::c_int;
        }
        kv = (*kv).next;
    }
    return 0 as ::core::ffi::c_int;
}
pub const ZLOG_ACCESS_LOG: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn zlog_stream_cstr(
    mut stream: *mut zlog_stream,
    mut cstr: *const ::core::ffi::c_char,
) -> ssize_t {
    return zlog_stream_str(stream, cstr, strlen(cstr));
}
pub const __S_IREAD: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const __S_IWRITE: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const SIGQUIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
