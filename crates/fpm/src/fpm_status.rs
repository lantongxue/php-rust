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
pub struct fpm_event_s {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        n: zend_long,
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
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        value: *mut zval,
    );
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
    static mut sapi_globals: sapi_globals_struct;
    fn sapi_add_header_ex(
        header_line: *const ::core::ffi::c_char,
        header_line_len: size_t,
        duplicate: bool,
        replace: bool,
    ) -> ::core::ffi::c_int;
    fn fpm_request_executing();
    fn fpm_request_get_stage_name(
        stage: ::core::ffi::c_int,
    ) -> *const ::core::ffi::c_char;
    fn fpm_scoreboard_get() -> *mut fpm_scoreboard_s;
    fn fpm_scoreboard_copy(
        scoreboard: *mut fpm_scoreboard_s,
        copy_procs: ::core::ffi::c_int,
    ) -> *mut fpm_scoreboard_s;
    fn fpm_scoreboard_free_copy(scoreboard: *mut fpm_scoreboard_s);
    fn fpm_scoreboard_get_tick() -> ::core::ffi::c_float;
    fn time(__timer: *mut time_t) -> time_t;
    fn strftime(
        __s: *mut ::core::ffi::c_char,
        __maxsize: size_t,
        __format: *const ::core::ffi::c_char,
        __tp: *const tm,
    ) -> size_t;
    fn localtime(__timer: *const time_t) -> *mut tm;
    fn fpm_clock_get(tv: *mut timeval) -> ::core::ffi::c_int;
    fn zlog_ex(
        function: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn fpm_php_is_key_in_table(
        table: *mut zend_string,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    ) -> bool;
    fn php_escape_html_entities_ex(
        old: *const ::core::ffi::c_uchar,
        oldlen: size_t,
        all: ::core::ffi::c_int,
        flags: ::core::ffi::c_int,
        hint_charset: *const ::core::ffi::c_char,
        double_encode: bool,
        quiet: bool,
    ) -> *mut zend_string;
    fn php_json_encode_string(
        s: *const ::core::ffi::c_char,
        len: size_t,
        options: ::core::ffi::c_int,
    ) -> *mut zend_string;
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
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const PM_STYLE_ONDEMAND: C2RustUnnamed_16 = 3;
pub const PM_STYLE_DYNAMIC: C2RustUnnamed_16 = 2;
pub const PM_STYLE_STATIC: C2RustUnnamed_16 = 1;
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
pub struct fpm_scoreboard_s {
    pub c2rust_unnamed: C2RustUnnamed_18,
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
    pub c2rust_unnamed: C2RustUnnamed_17,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_17 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type atomic_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_18 {
    pub lock: atomic_t,
    pub dummy: [::core::ffi::c_char; 16],
}
pub type fpm_address_domain = ::core::ffi::c_uint;
pub const FPM_AF_INET: fpm_address_domain = 2;
pub const FPM_AF_UNIX: fpm_address_domain = 1;
pub const ZLOG_ERROR: C2RustUnnamed_19 = 4;
pub type C2RustUnnamed_19 = ::core::ffi::c_uint;
pub const ZLOG_ALERT: C2RustUnnamed_19 = 5;
pub const ZLOG_WARNING: C2RustUnnamed_19 = 3;
pub const ZLOG_NOTICE: C2RustUnnamed_19 = 2;
pub const ZLOG_DEBUG: C2RustUnnamed_19 = 1;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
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
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn add_assoc_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    add_assoc_long_ex(arg, key, strlen(key), n);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    add_assoc_double_ex(arg, key, strlen(key), d);
}
#[inline(always)]
unsafe extern "C" fn add_assoc_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    add_assoc_string_ex(arg, key, strlen(key), str);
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
static mut fpm_status_uri: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut fpm_status_ping_uri: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut fpm_status_ping_response: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub unsafe extern "C" fn fpm_status_init_child(
    mut wp: *mut fpm_worker_pool_s,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(wp.is_null()) || php_zend_type_core::ptr_is_absent((*wp).config.is_null()) {
        zlog_ex(
            b"fpm_status_init_child\0" as *const u8 as *const ::core::ffi::c_char,
            27 as ::core::ffi::c_int,
            ZLOG_ERROR as ::core::ffi::c_int,
            b"unable to init fpm_status because conf structure is NULL\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if !(*(*wp).config).pm_status_path.is_null() {
        fpm_status_uri = strdup((*(*wp).config).pm_status_path);
    }
    if !(*(*wp).config).ping_path.is_null() {
        if (*(*wp).config).ping_response.is_null() {
            zlog_ex(
                b"fpm_status_init_child\0" as *const u8 as *const ::core::ffi::c_char,
                37 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] ping is set (%s) but ping.response is not set.\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*(*wp).config).name,
                (*(*wp).config).ping_path,
            );
            return -(1 as ::core::ffi::c_int);
        }
        fpm_status_ping_uri = strdup((*(*wp).config).ping_path);
        fpm_status_ping_response = strdup((*(*wp).config).ping_response);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn fpm_status_escape(
    mut str: *const ::core::ffi::c_char,
    mut encode_html: bool,
    mut encode_json: bool,
    mut tmp: *mut *mut zend_string,
) -> *mut ::core::ffi::c_char {
    let mut escaped: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    *tmp = ::core::ptr::null_mut::<zend_string>();
    if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if encode_html {
        *tmp = php_escape_html_entities_ex(
            str as *const ::core::ffi::c_uchar,
            strlen(str),
            1 as ::core::ffi::c_int,
            ENT_DISALLOWED | ENT_HTML_DOC_XML1 | ENT_COMPAT,
            ::core::ptr::null::<::core::ffi::c_char>(),
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
        );
        return &raw mut (**tmp).val as *mut ::core::ffi::c_char;
    }
    if encode_json {
        *tmp = php_json_encode_string(str, strlen(str), PHP_JSON_INVALID_UTF8_IGNORE);
        escaped = &raw mut (**tmp).val as *mut ::core::ffi::c_char;
        if (**tmp).len >= 2 as size_t {
            *escaped.offset((**tmp).len.wrapping_sub(1 as size_t) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            escaped = escaped.offset(1);
        }
        return escaped;
    }
    return str as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_status_export_to_zval(
    mut status: *mut zval,
) -> ::core::ffi::c_int {
    let mut scoreboard_p: *mut fpm_scoreboard_s = ::core::ptr::null_mut::<
        fpm_scoreboard_s,
    >();
    let mut proc_p: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut fpm_proc_stats: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut fpm_proc_stat: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut now_epoch: time_t = 0;
    let mut duration: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
    let mut cpu: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    scoreboard_p = fpm_scoreboard_copy(
        ::core::ptr::null_mut::<fpm_scoreboard_s>(),
        1 as ::core::ffi::c_int,
    );
    if php_zend_type_core::ptr_is_absent(scoreboard_p.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    now_epoch = time(::core::ptr::null_mut::<time_t>());
    fpm_clock_get(&raw mut now);
    let mut __arr: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z: *mut zval = status;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    add_assoc_string(
        status,
        b"pool\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*scoreboard_p).pool as *mut ::core::ffi::c_char,
    );
    add_assoc_string(
        status,
        b"process-manager\0" as *const u8 as *const ::core::ffi::c_char,
        if (*scoreboard_p).pm == PM_STYLE_STATIC as ::core::ffi::c_int {
            b"static\0" as *const u8 as *const ::core::ffi::c_char
        } else if (*scoreboard_p).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
            b"dynamic\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"ondemand\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    add_assoc_long(
        status,
        b"start-time\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).start_epoch as zend_long,
    );
    add_assoc_long(
        status,
        b"start-since\0" as *const u8 as *const ::core::ffi::c_char,
        now_epoch as zend_long - (*scoreboard_p).start_epoch as zend_long,
    );
    add_assoc_long(
        status,
        b"accepted-conn\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).requests as zend_long,
    );
    add_assoc_long(
        status,
        b"listen-queue\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).lq as zend_long,
    );
    add_assoc_long(
        status,
        b"max-listen-queue\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).lq_max as zend_long,
    );
    add_assoc_long(
        status,
        b"listen-queue-len\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).lq_len as zend_long,
    );
    add_assoc_long(
        status,
        b"idle-processes\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).idle as zend_long,
    );
    add_assoc_long(
        status,
        b"active-processes\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).active as zend_long,
    );
    add_assoc_long(
        status,
        b"total-processes\0" as *const u8 as *const ::core::ffi::c_char,
        ((*scoreboard_p).idle + (*scoreboard_p).active) as zend_long,
    );
    add_assoc_long(
        status,
        b"max-active-processes\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).active_max as zend_long,
    );
    add_assoc_long(
        status,
        b"max-children-reached\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).max_children_reached as zend_long,
    );
    add_assoc_long(
        status,
        b"slow-requests\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).slow_rq as zend_long,
    );
    add_assoc_long(
        status,
        b"memory-peak\0" as *const u8 as *const ::core::ffi::c_char,
        (*scoreboard_p).memory_peak as zend_long,
    );
    let mut __arr_0: *mut zend_array = if 0 != 0 {
        if 0 as ::core::ffi::c_int as uint32_t <= 8 as uint32_t {
            _zend_new_array_0() as *mut zend_array
        } else {
            _zend_new_array(0 as uint32_t) as *mut zend_array
        }
    } else {
        _zend_new_array(0 as uint32_t) as *mut zend_array
    };
    let mut __z_0: *mut zval = &raw mut fpm_proc_stats;
    (*__z_0).value.arr = __arr_0 as *mut zend_array;
    (*__z_0).u1.type_info = IS_ARRAY_EX as uint32_t;
    i = 0 as ::core::ffi::c_int;
    while (i as ::core::ffi::c_uint) < (*scoreboard_p).nprocs {
        proc_p = (&raw mut (*scoreboard_p).procs as *mut fpm_scoreboard_proc_s)
            .offset(i as isize) as *mut fpm_scoreboard_proc_s;
        if !(php_zend_type_core::value_is_zero((*proc_p).used)) {
            if php_zend_type_core::value_is_zero((*proc_p).cpu_duration.tv_sec)
                && php_zend_type_core::value_is_zero((*proc_p).cpu_duration.tv_usec)
            {
                cpu = 0.0f64;
            } else {
                cpu = (((*proc_p).last_request_cpu.tms_utime
                    + (*proc_p).last_request_cpu.tms_stime
                    + (*proc_p).last_request_cpu.tms_cutime
                    + (*proc_p).last_request_cpu.tms_cstime) as ::core::ffi::c_float
                    / fpm_scoreboard_get_tick()) as ::core::ffi::c_double
                    / ((*proc_p).cpu_duration.tv_sec as ::core::ffi::c_double
                        + (*proc_p).cpu_duration.tv_usec as ::core::ffi::c_double
                            / 1000000.0f64) * 100.0f64;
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
            let mut __z_1: *mut zval = &raw mut fpm_proc_stat;
            (*__z_1).value.arr = __arr_1 as *mut zend_array;
            (*__z_1).u1.type_info = IS_ARRAY_EX as uint32_t;
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"pid\0" as *const u8 as *const ::core::ffi::c_char,
                (*proc_p).pid as zend_long,
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"state\0" as *const u8 as *const ::core::ffi::c_char,
                fpm_request_get_stage_name((*proc_p).request_stage as ::core::ffi::c_int),
            );
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"start-time\0" as *const u8 as *const ::core::ffi::c_char,
                (*proc_p).start_epoch as zend_long,
            );
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"start-since\0" as *const u8 as *const ::core::ffi::c_char,
                now_epoch as zend_long - (*proc_p).start_epoch as zend_long,
            );
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"requests\0" as *const u8 as *const ::core::ffi::c_char,
                (*proc_p).requests as zend_long,
            );
            if (*proc_p).request_stage as ::core::ffi::c_uint
                == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                duration = (*proc_p).duration;
            } else {
                duration.tv_sec = now.tv_sec - (*proc_p).accepted.tv_sec;
                duration.tv_usec = now.tv_usec - (*proc_p).accepted.tv_usec;
                if php_zend_type_core::value_is_negative(duration.tv_usec) {
                    duration.tv_sec -= 1;
                    duration.tv_usec += 1000000 as __suseconds_t;
                }
            }
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"request-duration\0" as *const u8 as *const ::core::ffi::c_char,
                (duration.tv_sec as ::core::ffi::c_ulong)
                    .wrapping_mul(1000000 as ::core::ffi::c_ulong)
                    .wrapping_add(duration.tv_usec as ::core::ffi::c_ulong) as zend_long,
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"request-method\0" as *const u8 as *const ::core::ffi::c_char,
                if (*proc_p).request_method[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int != '\0' as i32
                {
                    &raw mut (*proc_p).request_method as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"-\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"request-uri\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*proc_p).request_uri as *mut ::core::ffi::c_char,
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"query-string\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*proc_p).query_string as *mut ::core::ffi::c_char,
            );
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"request-length\0" as *const u8 as *const ::core::ffi::c_char,
                (*proc_p).content_length as zend_long,
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"user\0" as *const u8 as *const ::core::ffi::c_char,
                if (*proc_p).auth_user[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int != '\0' as i32
                {
                    &raw mut (*proc_p).auth_user as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"-\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            add_assoc_string(
                &raw mut fpm_proc_stat,
                b"script\0" as *const u8 as *const ::core::ffi::c_char,
                if (*proc_p).script_filename[0 as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int != '\0' as i32
                {
                    &raw mut (*proc_p).script_filename as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_char
                } else {
                    b"-\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
            add_assoc_double(
                &raw mut fpm_proc_stat,
                b"last-request-cpu\0" as *const u8 as *const ::core::ffi::c_char,
                if (*proc_p).request_stage as ::core::ffi::c_uint
                    == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    cpu
                } else {
                    0.0f64
                },
            );
            add_assoc_long(
                &raw mut fpm_proc_stat,
                b"last-request-memory\0" as *const u8 as *const ::core::ffi::c_char,
                (if (*proc_p).request_stage as ::core::ffi::c_uint
                    == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*proc_p).memory
                } else {
                    0 as size_t
                }) as zend_long,
            );
            add_next_index_zval(&raw mut fpm_proc_stats, &raw mut fpm_proc_stat);
        }
        i += 1;
    }
    add_assoc_zval(
        status,
        b"procs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fpm_proc_stats,
    );
    fpm_scoreboard_free_copy(scoreboard_p);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_status_handle_request() -> ::core::ffi::c_int {
    let mut scoreboard_p: *mut fpm_scoreboard_s = ::core::ptr::null_mut::<
        fpm_scoreboard_s,
    >();
    let mut proc_0: *mut fpm_scoreboard_proc_s = ::core::ptr::null_mut::<
        fpm_scoreboard_proc_s,
    >();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut time_format: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut time_buffer: [::core::ffi::c_char; 64] = [0; 64];
    let mut now_epoch: time_t = 0;
    let mut full: ::core::ffi::c_int = 0;
    let mut has_start_time: ::core::ffi::c_int = 0;
    let mut encode_html: bool = false;
    let mut encode_json: bool = false;
    let mut short_syntax: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut short_post: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut full_pre: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut full_syntax: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut full_post: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut full_separator: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(sapi_globals.request_info.request_uri.is_null()) {
        return 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(fpm_status_ping_uri.is_null()) && php_zend_type_core::ptr_is_present(fpm_status_ping_response.is_null())
        && strcmp(fpm_status_ping_uri, sapi_globals.request_info.request_uri) == 0
    {
        fpm_request_executing();
        sapi_add_header_ex(
            b"Content-Type: text/plain\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        sapi_add_header_ex(
            b"Expires: Thu, 01 Jan 1970 00:00:00 GMT\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        sapi_add_header_ex(
            b"Cache-Control: no-cache, no-store, must-revalidate, max-age=0\0"
                as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        sapi_globals.sapi_headers.http_response_code = 200 as ::core::ffi::c_int;
        if sapi_globals.request_info.headers_only {
            return 1 as ::core::ffi::c_int;
        }
        let mut __str: *const ::core::ffi::c_char = fpm_status_ping_response;
        php_output_write(__str, strlen(__str));
        return 1 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(fpm_status_uri.is_null())
        && strcmp(fpm_status_uri, sapi_globals.request_info.request_uri) == 0
    {
        let mut _GET_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        fpm_request_executing();
        _GET_str = zend_string_init(
            b"_GET\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"_GET\0" as *const u8 as *const ::core::ffi::c_char),
            0 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        full = fpm_php_is_key_in_table(
            _GET_str,
            b"full\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int;
        short_post = ::core::ptr::null_mut::<::core::ffi::c_char>();
        short_syntax = short_post;
        full_post = ::core::ptr::null_mut::<::core::ffi::c_char>();
        full_syntax = full_post;
        full_pre = full_syntax;
        full_separator = full_pre;
        encode_html = false_0 != 0;
        encode_json = false_0 != 0;
        has_start_time = 1 as ::core::ffi::c_int;
        scoreboard_p = fpm_scoreboard_get();
        if php_zend_type_core::ptr_is_present(scoreboard_p.is_null()) {
            scoreboard_p = fpm_scoreboard_copy(
                if php_zend_type_core::ptr_is_present((*scoreboard_p).shared.is_null()) {
                    (*scoreboard_p).shared
                } else {
                    scoreboard_p
                },
                full,
            );
        }
        if php_zend_type_core::ptr_is_absent(scoreboard_p.is_null()) {
            zlog_ex(
                b"fpm_status_handle_request\0" as *const u8
                    as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"status: unable to find or access status shared memory\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            sapi_globals.sapi_headers.http_response_code = 500 as ::core::ffi::c_int;
            sapi_add_header_ex(
                b"Content-Type: text/plain\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            sapi_add_header_ex(
                b"Expires: Thu, 01 Jan 1970 00:00:00 GMT\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            sapi_add_header_ex(
                b"Cache-Control: no-cache, no-store, must-revalidate, max-age=0\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            let mut __str_0: *const ::core::ffi::c_char = b"Internal error. Please review log file for errors.\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_0, strlen(__str_0));
            zend_string_release_ex(
                _GET_str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            return 1 as ::core::ffi::c_int;
        }
        if (*scoreboard_p).idle < 0 as ::core::ffi::c_int
            || (*scoreboard_p).active < 0 as ::core::ffi::c_int
        {
            zlog_ex(
                b"fpm_status_handle_request\0" as *const u8
                    as *const ::core::ffi::c_char,
                217 as ::core::ffi::c_int,
                ZLOG_ERROR as ::core::ffi::c_int,
                b"[pool %s] invalid status values\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*scoreboard_p).pool as *mut ::core::ffi::c_char,
            );
            sapi_globals.sapi_headers.http_response_code = 500 as ::core::ffi::c_int;
            sapi_add_header_ex(
                b"Content-Type: text/plain\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            sapi_add_header_ex(
                b"Expires: Thu, 01 Jan 1970 00:00:00 GMT\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            sapi_add_header_ex(
                b"Cache-Control: no-cache, no-store, must-revalidate, max-age=0\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            let mut __str_1: *const ::core::ffi::c_char = b"Internal error. Please review log file for errors.\0"
                as *const u8 as *const ::core::ffi::c_char;
            php_output_write(__str_1, strlen(__str_1));
            zend_string_release_ex(
                _GET_str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            fpm_scoreboard_free_copy(scoreboard_p);
            return 1 as ::core::ffi::c_int;
        }
        sapi_add_header_ex(
            b"Expires: Thu, 01 Jan 1970 00:00:00 GMT\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        sapi_add_header_ex(
            b"Cache-Control: no-cache, no-store, must-revalidate, max-age=0\0"
                as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as size_t)
                .wrapping_sub(1 as size_t),
            1 as ::core::ffi::c_int != 0,
            1 as ::core::ffi::c_int != 0,
        );
        sapi_globals.sapi_headers.http_response_code = 200 as ::core::ffi::c_int;
        if sapi_globals.request_info.headers_only {
            zend_string_release_ex(
                _GET_str as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            fpm_scoreboard_free_copy(scoreboard_p);
            return 1 as ::core::ffi::c_int;
        }
        if fpm_php_is_key_in_table(
            _GET_str,
            b"html\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            sapi_add_header_ex(
                b"Content-Type: text/html\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            time_format = b"%d/%b/%Y:%H:%M:%S %z\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            encode_html = true_0 != 0;
            short_syntax = b"<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Strict//EN\" \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd\">\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"en\" lang=\"en\">\n<head><title>PHP-FPM Status Page</title></head>\n<body>\n<table>\n<tr><th>pool</th><td>%s</td></tr>\n<tr><th>process manager</th><td>%s</td></tr>\n<tr><th>start time</th><td>%s</td></tr>\n<tr><th>start since</th><td>%lu</td></tr>\n<tr><th>accepted conn</th><td>%lu</td></tr>\n<tr><th>listen queue</th><td>%d</td></tr>\n<tr><th>max listen queue</th><td>%d</td></tr>\n<tr><th>listen queue len</th><td>%u</td></tr>\n<tr><th>idle processes</th><td>%d</td></tr>\n<tr><th>active processes</th><td>%d</td></tr>\n<tr><th>total processes</th><td>%d</td></tr>\n<tr><th>max active processes</th><td>%d</td></tr>\n<tr><th>max children reached</th><td>%u</td></tr>\n<tr><th>slow requests</th><td>%lu</td></tr>\n<tr><th>memory peak</th><td>%zu</td></tr>\n</table>\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_zero(full) {
                short_post = b"</body></html>\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            } else {
                full_pre = b"<table border=\"1\">\n<tr><th>pid</th><th>state</th><th>start time</th><th>start since</th><th>requests</th><th>request duration</th><th>request method</th><th>request uri</th><th>content length</th><th>user</th><th>script</th><th>last request cpu</th><th>last request memory</th></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_syntax = b"<tr><td>%d</td><td>%s</td><td>%s</td><td>%lu</td><td>%lu</td><td>%lu</td><td>%s</td><td>%s%s%s</td><td>%zu</td><td>%s</td><td>%s</td><td>%.2f</td><td>%zu</td></tr>\n\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_post = b"</table></body></html>\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            }
        } else if fpm_php_is_key_in_table(
            _GET_str,
            b"xml\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            sapi_add_header_ex(
                b"Content-Type: text/xml\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            time_format = b"%s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            encode_html = true_0 != 0;
            short_syntax = b"<?xml version=\"1.0\" ?>\n<status>\n<pool>%s</pool>\n<process-manager>%s</process-manager>\n<start-time>%s</start-time>\n<start-since>%lu</start-since>\n<accepted-conn>%lu</accepted-conn>\n<listen-queue>%d</listen-queue>\n<max-listen-queue>%d</max-listen-queue>\n<listen-queue-len>%u</listen-queue-len>\n<idle-processes>%d</idle-processes>\n<active-processes>%d</active-processes>\n<total-processes>%d</total-processes>\n<max-active-processes>%d</max-active-processes>\n<max-children-reached>%u</max-children-reached>\n<slow-requests>%lu</slow-requests>\n<memory-peak>%zu</memory-peak>\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_zero(full) {
                short_post = b"</status>\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                full_pre = b"<processes>\n\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_syntax = b"<process><pid>%d</pid><state>%s</state><start-time>%s</start-time><start-since>%lu</start-since><requests>%lu</requests><request-duration>%lu</request-duration><request-method>%s</request-method><request-uri>%s%s%s</request-uri><content-length>%zu</content-length><user>%s</user><script>%s</script><last-request-cpu>%.2f</last-request-cpu><last-request-memory>%zu</last-request-memory></process>\n\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_post = b"</processes>\n</status>\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            }
        } else if fpm_php_is_key_in_table(
            _GET_str,
            b"json\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            sapi_add_header_ex(
                b"Content-Type: application/json\0" as *const u8
                    as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            time_format = b"%s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            encode_json = true_0 != 0;
            short_syntax = b"{\"pool\":\"%s\",\"process manager\":\"%s\",\"start time\":%s,\"start since\":%lu,\"accepted conn\":%lu,\"listen queue\":%d,\"max listen queue\":%d,\"listen queue len\":%u,\"idle processes\":%d,\"active processes\":%d,\"total processes\":%d,\"max active processes\":%d,\"max children reached\":%u,\"slow requests\":%lu,\"memory peak\":%zu\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_zero(full) {
                short_post = b"}\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                full_separator = b",\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_pre = b", \"processes\":[\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
                full_syntax = b"{\"pid\":%d,\"state\":\"%s\",\"start time\":%s,\"start since\":%lu,\"requests\":%lu,\"request duration\":%lu,\"request method\":\"%s\",\"request uri\":\"%s%s%s\",\"content length\":%zu,\"user\":\"%s\",\"script\":\"%s\",\"last request cpu\":%.2f,\"last request memory\":%zu}\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_post = b"]}\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if fpm_php_is_key_in_table(
            _GET_str,
            b"openmetrics\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) {
            sapi_add_header_ex(
                b"Content-Type: application/openmetrics-text; version=1.0.0; charset=utf-8\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 73]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            time_format = b"%s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            short_syntax = b"# HELP phpfpm_up Could pool %s using a %s PM on PHP-FPM be reached?\n# TYPE phpfpm_up gauge\nphpfpm_up 1\n# HELP phpfpm_start_since The number of seconds since FPM has started.\n# TYPE phpfpm_start_since counter\nphpfpm_start_since %lu\n# HELP phpfpm_accepted_connections The number of requests accepted by the pool.\n# TYPE phpfpm_accepted_connections counter\nphpfpm_accepted_connections %lu\n# HELP phpfpm_listen_queue The number of requests in the queue of pending connections.\n# TYPE phpfpm_listen_queue gauge\nphpfpm_listen_queue %d\n# HELP phpfpm_max_listen_queue The maximum number of requests in the queue of pending connections since FPM has started.\n# TYPE phpfpm_max_listen_queue counter\nphpfpm_max_listen_queue %d\n# TYPE phpfpm_listen_queue_length gauge\n# HELP phpfpm_listen_queue_length The size of the socket queue of pending connections.\nphpfpm_listen_queue_length %u\n# HELP phpfpm_idle_processes The number of idle processes.\n# TYPE phpfpm_idle_processes gauge\nphpfpm_idle_processes %d\n# HELP phpfpm_active_processes The number of active processes.\n# TYPE phpfpm_active_processes gauge\nphpfpm_active_processes %d\n# HELP phpfpm_total_processes The number of idle + active processes.\n# TYPE phpfpm_total_processes gauge\nphpfpm_total_processes %d\n# HELP phpfpm_max_active_processes The maximum number of active processes since FPM has started.\n# TYPE phpfpm_max_active_processes counter\nphpfpm_max_active_processes %d\n# HELP phpfpm_max_children_reached The number of times, the process limit has been reached, when pm tries to start more children (works only for pm 'dynamic' and 'ondemand').\n# TYPE phpfpm_max_children_reached counter\nphpfpm_max_children_reached %u\n# HELP phpfpm_slow_requests The number of requests that exceeded your 'request_slowlog_timeout' value.\n# TYPE phpfpm_slow_requests counter\nphpfpm_slow_requests %lu\n# HELP phpfpm_memory_peak The memory usage peak since FPM has started.\n# TYPE phpfpm_memory_peak gauge\nphpfpm_memory_peak %zu\n# EOF\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            has_start_time = 0 as ::core::ffi::c_int;
            if php_zend_type_core::value_is_zero(full) {
                short_post = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                full_separator = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_pre = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_syntax = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                full_post = b"\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else {
            sapi_add_header_ex(
                b"Content-Type: text/plain\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                    .wrapping_sub(1 as size_t),
                1 as ::core::ffi::c_int != 0,
                1 as ::core::ffi::c_int != 0,
            );
            time_format = b"%d/%b/%Y:%H:%M:%S %z\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            short_syntax = b"pool:                 %s\nprocess manager:      %s\nstart time:           %s\nstart since:          %lu\naccepted conn:        %lu\nlisten queue:         %d\nmax listen queue:     %d\nlisten queue len:     %u\nidle processes:       %d\nactive processes:     %d\ntotal processes:      %d\nmax active processes: %d\nmax children reached: %u\nslow requests:        %lu\nmemory peak:          %zu\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            if php_zend_type_core::value_is_nonzero(full) {
                full_syntax = b"\n************************\npid:                  %d\nstate:                %s\nstart time:           %s\nstart since:          %lu\nrequests:             %lu\nrequest duration:     %lu\nrequest method:       %s\nrequest URI:          %s%s%s\ncontent length:       %zu\nuser:                 %s\nscript:               %s\nlast request cpu:     %.2f\nlast request memory:  %zu\n\0"
                    as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
        now_epoch = time(::core::ptr::null_mut::<time_t>());
        if php_zend_type_core::value_is_nonzero(has_start_time) {
            strftime(
                &raw mut time_buffer as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t)
                    .wrapping_sub(1 as size_t),
                time_format,
                localtime(&raw mut (*scoreboard_p).start_epoch),
            );
            zend_spprintf(
                &raw mut buffer,
                0 as size_t,
                short_syntax,
                &raw mut (*scoreboard_p).pool as *mut ::core::ffi::c_char,
                if (*scoreboard_p).pm == PM_STYLE_STATIC as ::core::ffi::c_int {
                    b"static\0" as *const u8 as *const ::core::ffi::c_char
                } else if (*scoreboard_p).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
                    b"dynamic\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"ondemand\0" as *const u8 as *const ::core::ffi::c_char
                },
                &raw mut time_buffer as *mut ::core::ffi::c_char,
                (now_epoch - (*scoreboard_p).start_epoch) as ::core::ffi::c_ulong,
                (*scoreboard_p).requests,
                (*scoreboard_p).lq,
                (*scoreboard_p).lq_max,
                (*scoreboard_p).lq_len,
                (*scoreboard_p).idle,
                (*scoreboard_p).active,
                (*scoreboard_p).idle + (*scoreboard_p).active,
                (*scoreboard_p).active_max,
                (*scoreboard_p).max_children_reached,
                (*scoreboard_p).slow_rq,
                (*scoreboard_p).memory_peak,
            );
        } else {
            zend_spprintf(
                &raw mut buffer,
                0 as size_t,
                short_syntax,
                &raw mut (*scoreboard_p).pool as *mut ::core::ffi::c_char,
                if (*scoreboard_p).pm == PM_STYLE_STATIC as ::core::ffi::c_int {
                    b"static\0" as *const u8 as *const ::core::ffi::c_char
                } else if (*scoreboard_p).pm == PM_STYLE_DYNAMIC as ::core::ffi::c_int {
                    b"dynamic\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"ondemand\0" as *const u8 as *const ::core::ffi::c_char
                },
                (now_epoch - (*scoreboard_p).start_epoch) as ::core::ffi::c_ulong,
                (*scoreboard_p).requests,
                (*scoreboard_p).lq,
                (*scoreboard_p).lq_max,
                (*scoreboard_p).lq_len,
                (*scoreboard_p).idle,
                (*scoreboard_p).active,
                (*scoreboard_p).idle + (*scoreboard_p).active,
                (*scoreboard_p).active_max,
                (*scoreboard_p).max_children_reached,
                (*scoreboard_p).slow_rq,
                (*scoreboard_p).memory_peak,
            );
        }
        let mut __str_2: *const ::core::ffi::c_char = buffer;
        php_output_write(__str_2, strlen(__str_2));
        _efree(buffer as *mut ::core::ffi::c_void);
        zend_string_release_ex(
            _GET_str as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        if php_zend_type_core::ptr_is_present(short_post.is_null()) {
            let mut __str_3: *const ::core::ffi::c_char = short_post;
            php_output_write(__str_3, strlen(__str_3));
        }
        if php_zend_type_core::ptr_is_present(full_syntax.is_null()) {
            let mut i: ::core::ffi::c_uint = 0;
            let mut first: ::core::ffi::c_int = 0;
            let mut tmp_request_method_string: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut tmp_request_uri_string: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut tmp_query_string: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut tmp_auth_user_string: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut tmp_script_filename_string: *mut zend_string = ::core::ptr::null_mut::<
                zend_string,
            >();
            let mut request_method_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut request_uri_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut query_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut auth_user_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut script_filename_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut duration: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut now: timeval = timeval { tv_sec: 0, tv_usec: 0 };
            let mut cpu: ::core::ffi::c_float = 0.;
            fpm_clock_get(&raw mut now);
            if php_zend_type_core::ptr_is_present(full_pre.is_null()) {
                let mut __str_4: *const ::core::ffi::c_char = full_pre;
                php_output_write(__str_4, strlen(__str_4));
            }
            first = 1 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_uint;
            while i < (*scoreboard_p).nprocs {
                if !((*(&raw mut (*scoreboard_p).procs as *mut fpm_scoreboard_proc_s)
                    .offset(i as isize))
                    .used == 0)
                {
                    proc_0 = (&raw mut (*scoreboard_p).procs
                        as *mut fpm_scoreboard_proc_s)
                        .offset(i as isize) as *mut fpm_scoreboard_proc_s;
                    if php_zend_type_core::value_is_nonzero(first) {
                        first = 0 as ::core::ffi::c_int;
                    } else if php_zend_type_core::ptr_is_present(full_separator.is_null()) {
                        let mut __str_5: *const ::core::ffi::c_char = full_separator;
                        php_output_write(__str_5, strlen(__str_5));
                    }
                    request_method_string = fpm_status_escape(
                        &raw mut (*proc_0).request_method as *mut ::core::ffi::c_char,
                        encode_html,
                        encode_json,
                        &raw mut tmp_request_method_string,
                    );
                    request_uri_string = fpm_status_escape(
                        &raw mut (*proc_0).request_uri as *mut ::core::ffi::c_char,
                        encode_html,
                        encode_json,
                        &raw mut tmp_request_uri_string,
                    );
                    query_string = fpm_status_escape(
                        &raw mut (*proc_0).query_string as *mut ::core::ffi::c_char,
                        encode_html,
                        encode_json,
                        &raw mut tmp_query_string,
                    );
                    auth_user_string = fpm_status_escape(
                        &raw mut (*proc_0).auth_user as *mut ::core::ffi::c_char,
                        encode_html,
                        encode_json,
                        &raw mut tmp_auth_user_string,
                    );
                    script_filename_string = fpm_status_escape(
                        &raw mut (*proc_0).script_filename as *mut ::core::ffi::c_char,
                        encode_html,
                        encode_json,
                        &raw mut tmp_script_filename_string,
                    );
                    if php_zend_type_core::value_is_zero((*proc_0).cpu_duration.tv_sec)
                        && php_zend_type_core::value_is_zero((*proc_0).cpu_duration.tv_usec)
                    {
                        cpu = 0.0f32;
                    } else {
                        cpu = ((((*proc_0).last_request_cpu.tms_utime
                            + (*proc_0).last_request_cpu.tms_stime
                            + (*proc_0).last_request_cpu.tms_cutime
                            + (*proc_0).last_request_cpu.tms_cstime)
                            as ::core::ffi::c_float / fpm_scoreboard_get_tick())
                            as ::core::ffi::c_double
                            / ((*proc_0).cpu_duration.tv_sec as ::core::ffi::c_double
                                + (*proc_0).cpu_duration.tv_usec as ::core::ffi::c_double
                                    / 1000000.0f64) * 100.0f64) as ::core::ffi::c_float;
                    }
                    if (*proc_0).request_stage as ::core::ffi::c_uint
                        == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int
                            as ::core::ffi::c_uint
                    {
                        duration = (*proc_0).duration;
                    } else {
                        duration.tv_sec = now.tv_sec - (*proc_0).accepted.tv_sec;
                        duration.tv_usec = now.tv_usec - (*proc_0).accepted.tv_usec;
                        if php_zend_type_core::value_is_negative(duration.tv_usec) {
                            duration.tv_sec -= 1;
                            duration.tv_usec += 1000000 as __suseconds_t;
                        }
                    }
                    strftime(
                        &raw mut time_buffer as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 64]>() as size_t)
                            .wrapping_sub(1 as size_t),
                        time_format,
                        localtime(&raw mut (*proc_0).start_epoch),
                    );
                    zend_spprintf(
                        &raw mut buffer,
                        0 as size_t,
                        full_syntax,
                        (*proc_0).pid,
                        fpm_request_get_stage_name(
                            (*proc_0).request_stage as ::core::ffi::c_int,
                        ),
                        &raw mut time_buffer as *mut ::core::ffi::c_char,
                        (now_epoch - (*proc_0).start_epoch) as ::core::ffi::c_ulong,
                        (*proc_0).requests,
                        (duration.tv_sec as ::core::ffi::c_ulong)
                            .wrapping_mul(1000000 as ::core::ffi::c_ulong)
                            .wrapping_add(duration.tv_usec as ::core::ffi::c_ulong),
                        if php_zend_type_core::ptr_is_present(request_method_string.is_null()) {
                            request_method_string as *const ::core::ffi::c_char
                        } else {
                            b"-\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(request_uri_string.is_null()) {
                            request_uri_string as *const ::core::ffi::c_char
                        } else {
                            b"-\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(query_string.is_null()) {
                            b"?\0" as *const u8 as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(query_string.is_null()) {
                            query_string as *const ::core::ffi::c_char
                        } else {
                            b"\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        (*proc_0).content_length,
                        if php_zend_type_core::ptr_is_present(auth_user_string.is_null()) {
                            auth_user_string as *const ::core::ffi::c_char
                        } else {
                            b"-\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if php_zend_type_core::ptr_is_present(script_filename_string.is_null()) {
                            script_filename_string as *const ::core::ffi::c_char
                        } else {
                            b"-\0" as *const u8 as *const ::core::ffi::c_char
                        },
                        if (*proc_0).request_stage as ::core::ffi::c_uint
                            == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            cpu as ::core::ffi::c_double
                        } else {
                            0.0f64
                        },
                        if (*proc_0).request_stage as ::core::ffi::c_uint
                            == FPM_REQUEST_ACCEPTING as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            (*proc_0).memory
                        } else {
                            0 as size_t
                        },
                    );
                    let mut __str_6: *const ::core::ffi::c_char = buffer;
                    php_output_write(__str_6, strlen(__str_6));
                    _efree(buffer as *mut ::core::ffi::c_void);
                    if php_zend_type_core::ptr_is_present(tmp_request_method_string.is_null()) {
                        zend_string_free(tmp_request_method_string as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(tmp_request_uri_string.is_null()) {
                        zend_string_free(tmp_request_uri_string as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(tmp_query_string.is_null()) {
                        zend_string_free(tmp_query_string as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(tmp_auth_user_string.is_null()) {
                        zend_string_free(tmp_auth_user_string as *mut zend_string);
                    }
                    if php_zend_type_core::ptr_is_present(tmp_script_filename_string.is_null()) {
                        zend_string_free(tmp_script_filename_string as *mut zend_string);
                    }
                }
                i = i.wrapping_add(1);
            }
            if php_zend_type_core::ptr_is_present(full_post.is_null()) {
                let mut __str_7: *const ::core::ffi::c_char = full_post;
                php_output_write(__str_7, strlen(__str_7));
            }
        }
        fpm_scoreboard_free_copy(scoreboard_p);
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
pub const ENT_HTML_QUOTE_DOUBLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ENT_HTML_DOC_XML1: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ENT_COMPAT: ::core::ffi::c_int = ENT_HTML_QUOTE_DOUBLE;
pub const ENT_DISALLOWED: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const PHP_JSON_INVALID_UTF8_IGNORE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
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
