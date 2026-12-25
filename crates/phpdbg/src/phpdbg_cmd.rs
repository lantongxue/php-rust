// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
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
pub struct _zend_mm_heap {
    _private: [u8; 0],
}
extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn asprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(
        ptr: *mut ::core::ffi::c_void,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn zend_hash_func(str: *const ::core::ffi::c_char, len: size_t) -> zend_ulong;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn phpdbg_print(
        severity: ::core::ffi::c_int,
        fd: ::core::ffi::c_int,
        strfmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_out_internal(
        fd: ::core::ffi::c_int,
        fmt: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn phpdbg_free_err_buf();
    fn phpdbg_activate_err_buf(active: bool);
    static mut phpdbg_globals: zend_phpdbg_globals;
    fn phpdbg_get_prompt() -> *const ::core::ffi::c_char;
    fn phpdbg_consume_stdin_line(buf: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn phpdbg_do_run(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_ev(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    fn phpdbg_do_sh(param: *const phpdbg_param_t) -> ::core::ffi::c_int;
    static phpdbg_prompt_commands: [phpdbg_command_t; 0];
}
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
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type size_t = usize;
pub type ssize_t = isize;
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
pub type pthread_t = ::core::ffi::c_ulong;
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
pub type zend_mm_heap = _zend_mm_heap;
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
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
    pub handle: C2RustUnnamed_15,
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
pub union C2RustUnnamed_15 {
    pub fp: *mut FILE,
    pub stream: zend_stream,
}
pub type zend_file_handle = _zend_file_handle;
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_16 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_25,
    pub _timer: C2RustUnnamed_24,
    pub _rt: C2RustUnnamed_23,
    pub _sigchld: C2RustUnnamed_22,
    pub _sigfault: C2RustUnnamed_19,
    pub _sigpoll: C2RustUnnamed_18,
    pub _sigsys: C2RustUnnamed_17,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_20,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_20 {
    pub _addr_bnd: C2RustUnnamed_21,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_25 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_26,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_26 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(
            ::core::ffi::c_int,
            *mut siginfo_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
}
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type _zend_compile_position = ::core::ffi::c_uint;
pub const ZEND_COMPILE_POSITION_AFTER_OPEN_TAG: _zend_compile_position = 2;
pub const ZEND_COMPILE_POSITION_AT_OPEN_TAG: _zend_compile_position = 1;
pub const ZEND_COMPILE_POSITION_AT_SHEBANG: _zend_compile_position = 0;
pub type zend_compile_position = _zend_compile_position;
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_27 = 8;
pub const _ISpunct: C2RustUnnamed_27 = 4;
pub const _IScntrl: C2RustUnnamed_27 = 2;
pub const _ISblank: C2RustUnnamed_27 = 1;
pub const _ISgraph: C2RustUnnamed_27 = 32768;
pub const _ISprint: C2RustUnnamed_27 = 16384;
pub const _ISspace: C2RustUnnamed_27 = 8192;
pub const _ISxdigit: C2RustUnnamed_27 = 4096;
pub const _ISdigit: C2RustUnnamed_27 = 2048;
pub const _ISalpha: C2RustUnnamed_27 = 1024;
pub const _ISlower: C2RustUnnamed_27 = 512;
pub const _ISupper: C2RustUnnamed_27 = 256;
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
pub struct phpdbg_signal_safe_mem {
    pub mem: *mut ::core::ffi::c_char,
    pub allocated: bool,
    pub heap: *mut zend_mm_heap,
    pub old_heap: *mut zend_mm_heap,
}
pub type C2RustUnnamed_28 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_28 = 7;
pub const P_STDERR: C2RustUnnamed_28 = 6;
pub const P_STDOUT: C2RustUnnamed_28 = 5;
pub const P_WRITE: C2RustUnnamed_28 = 4;
pub const P_WRITELN: C2RustUnnamed_28 = 3;
pub const P_NOTICE: C2RustUnnamed_28 = 2;
pub const P_ERROR: C2RustUnnamed_28 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_30,
    pub ptr: C2RustUnnamed_29,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_29 {
    pub leaf: *mut zend_generator,
    pub root: *mut zend_generator,
}
pub type zend_generator = _zend_generator;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator {
    pub std: zend_object,
    pub execute_data: *mut zend_execute_data,
    pub frozen_call_stack: *mut zend_execute_data,
    pub value: zval,
    pub key: zval,
    pub retval: zval,
    pub send_target: *mut zval,
    pub largest_used_integer_key: zend_long,
    pub values: zval,
    pub node: zend_generator_node,
    pub execute_fake: zend_execute_data,
    pub func: *mut zend_function,
    pub flags: uint8_t,
}
pub type zend_generator_node = _zend_generator_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_30 {
    pub ht: *mut HashTable,
    pub single: *mut zend_generator,
}
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_32,
    pub method: C2RustUnnamed_31,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_command_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub tip: *const ::core::ffi::c_char,
    pub tip_len: size_t,
    pub alias: ::core::ffi::c_char,
    pub handler: phpdbg_command_handler_t,
    pub subs: *const phpdbg_command_t,
    pub args: *mut ::core::ffi::c_char,
    pub parent: *const phpdbg_command_t,
    pub flags: bool,
}
pub type phpdbg_command_t = _phpdbg_command_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_frame_t {
    pub num: ::core::ffi::c_int,
    pub generator: *mut zend_generator,
    pub execute_data: *mut zend_execute_data,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_phpdbg_globals {
    pub bp: [HashTable; 11],
    pub registered: HashTable,
    pub seek: HashTable,
    pub seek_ex: *mut zend_execute_data,
    pub handled_exception: *mut zend_object,
    pub frame: phpdbg_frame_t,
    pub last_line: uint32_t,
    pub cur_command: *mut ::core::ffi::c_char,
    pub lexer: phpdbg_lexer_data,
    pub parser_stack: *mut phpdbg_param_t,
    pub old_sigsegv_signal: sigaction,
    pub watch_userfaultfd: ::core::ffi::c_int,
    pub watch_userfault_thread: pthread_t,
    pub watchpoint_tree: phpdbg_btree,
    pub watch_HashTables: phpdbg_btree,
    pub watch_elements: HashTable,
    pub watch_collisions: HashTable,
    pub watch_recreation: HashTable,
    pub watch_free: HashTable,
    pub watchlist_mem: *mut HashTable,
    pub original_watchlist_mem: *mut HashTable,
    pub watchlist_mem_backup: *mut HashTable,
    pub watchpoint_hit: bool,
    pub original_free_function: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
    >,
    pub watch_tmp: *mut phpdbg_watch_element,
    pub exec: *mut ::core::ffi::c_char,
    pub exec_len: size_t,
    pub ops: *mut zend_op_array,
    pub retval: zval,
    pub bp_count: ::core::ffi::c_int,
    pub vmret: ::core::ffi::c_int,
    pub in_execution: bool,
    pub unclean_eval: bool,
    pub compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub init_compile_file: Option<
        unsafe extern "C" fn(
            *mut zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut zend_op_array,
    >,
    pub compile_string: Option<
        unsafe extern "C" fn(
            *mut zend_string,
            *const ::core::ffi::c_char,
            zend_compile_position,
        ) -> *mut zend_op_array,
    >,
    pub file_sources: HashTable,
    pub oplog_arena: *mut zend_arena,
    pub oplog_list: *mut phpdbg_oplog_list,
    pub oplog_cur: *mut phpdbg_oplog_entry,
    pub io: [C2RustUnnamed_34; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_33,
    pub req_id: zend_ulong,
    pub prompt: [*mut ::core::ffi::c_char; 2],
    pub colors: [*const phpdbg_color_t; 3],
    pub buffer: *mut ::core::ffi::c_char,
    pub last_was_newline: bool,
    pub stdin_file: *mut FILE,
    pub orig_url_wrap_php: *const php_stream_wrapper,
    pub input_buffer: [::core::ffi::c_char; 500],
    pub input_buflen: ::core::ffi::c_int,
    pub sigsafe_mem: phpdbg_signal_safe_mem,
    pub sigsegv_bailout: *mut sigjmp_buf,
    pub flags: uint64_t,
    pub sapi_name_ptr: *mut ::core::ffi::c_char,
    pub lines: zend_ulong,
}
pub type phpdbg_color_t = _phpdbg_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_33 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_34 {
    pub fd: ::core::ffi::c_int,
}
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_entry {
    pub next: *mut phpdbg_oplog_entry,
    pub function_name: *mut zend_string,
    pub scope: *mut zend_class_entry,
    pub filename: *mut zend_string,
    pub opcodes: *mut zend_op,
    pub op: *mut zend_op,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_element {
    pub id: uint32_t,
    pub watch: *mut phpdbg_watchpoint_t,
    pub flags: ::core::ffi::c_char,
    pub child: *mut _phpdbg_watch_element,
    pub parent: *mut _phpdbg_watch_element,
    pub child_container: HashTable,
    pub parent_container: *mut HashTable,
    pub name_in_parent: *mut zend_string,
    pub str_0: *mut zend_string,
    pub backup: C2RustUnnamed_35,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_35 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_37,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_36,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_36 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchtype = ::core::ffi::c_uint;
pub const WATCH_ON_BUCKET: phpdbg_watchtype = 5;
pub const WATCH_ON_HASHDATA: phpdbg_watchtype = 4;
pub const WATCH_ON_STR: phpdbg_watchtype = 3;
pub const WATCH_ON_REFCOUNTED: phpdbg_watchtype = 2;
pub const WATCH_ON_HASHTABLE: phpdbg_watchtype = 1;
pub const WATCH_ON_ZVAL: phpdbg_watchtype = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_37 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_lexer_data {
    pub len: ::core::ffi::c_uint,
    pub text: *mut ::core::ffi::c_uchar,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub marker: *mut ::core::ffi::c_uchar,
    pub ctxmarker: *mut ::core::ffi::c_uchar,
    pub state: ::core::ffi::c_int,
}
#[inline]
unsafe extern "C" fn phpdbg_command_name(
    mut command: *const phpdbg_command_t,
    mut buffer: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut pos: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_present((*command).parent.is_null()) {
        memcpy(
            buffer.offset(pos as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            (*(*command).parent).name as *const ::core::ffi::c_void,
            (*(*command).parent).name_len,
        );
        pos = pos.wrapping_add((*(*command).parent).name_len);
        memcpy(
            buffer.offset(pos as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            b" \0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        pos = (pos as ::core::ffi::c_ulong)
            .wrapping_add(
                (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                    .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
            ) as size_t as size_t;
    }
    memcpy(
        buffer.offset(pos as isize) as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        (*command).name as *const ::core::ffi::c_void,
        (*command).name_len,
    );
    pos = pos.wrapping_add((*command).name_len);
    *buffer.offset(pos as isize) = 0 as ::core::ffi::c_char;
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_get_param_type(
    mut param: *const phpdbg_param_t,
) -> *const ::core::ffi::c_char {
    match (*param).type_0 as ::core::ffi::c_uint {
        9 => return b"stack\0" as *const u8 as *const ::core::ffi::c_char,
        0 => return b"empty\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"address\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"numeric\0" as *const u8 as *const ::core::ffi::c_char,
        4 => return b"method\0" as *const u8 as *const ::core::ffi::c_char,
        7 => return b"function opline\0" as *const u8 as *const ::core::ffi::c_char,
        8 => return b"method opline\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"file or file opline\0" as *const u8 as *const ::core::ffi::c_char,
        5 => return b"string\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_clear_param(mut param: *mut phpdbg_param_t) {
    if php_zend_type_core::ptr_is_present(param.is_null()) {
        match (*param).type_0 as ::core::ffi::c_uint {
            2 => {
                _efree((*param).file.name as *mut ::core::ffi::c_void);
            }
            4 => {
                _efree((*param).method.class as *mut ::core::ffi::c_void);
                _efree((*param).method.name as *mut ::core::ffi::c_void);
            }
            5 => {
                _efree((*param).str_0 as *mut ::core::ffi::c_void);
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_param_tostring(
    mut param: *const phpdbg_param_t,
    mut pointer: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    match (*param).type_0 as ::core::ffi::c_uint {
        5 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).str_0,
                ) as ::core::ffi::c_int;
            });
        }
        1 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).addr,
                ) as ::core::ffi::c_int;
            });
        }
        6 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).num,
                ) as ::core::ffi::c_int;
            });
        }
        4 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).method.class,
                    (*param).method.name,
                ) as ::core::ffi::c_int;
            });
        }
        2 => {
            if php_zend_type_core::value_is_nonzero((*param).num) {
                ({
                    let mut __x: ::core::ffi::c_int = asprintf(
                        pointer,
                        b"%s:%lu#%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        (*param).file.name,
                        (*param).file.line,
                        (*param).num,
                    ) as ::core::ffi::c_int;
                });
            } else {
                ({
                    let mut __x: ::core::ffi::c_int = asprintf(
                        pointer,
                        b"%s:%lu\0" as *const u8 as *const ::core::ffi::c_char,
                        (*param).file.name,
                        (*param).file.line,
                    ) as ::core::ffi::c_int;
                });
            }
        }
        7 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%s#%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).str_0,
                    (*param).num,
                ) as ::core::ffi::c_int;
            });
        }
        8 => {
            ({
                let mut __x: ::core::ffi::c_int = asprintf(
                    pointer,
                    b"%s::%s#%lu\0" as *const u8 as *const ::core::ffi::c_char,
                    (*param).method.class,
                    (*param).method.name,
                    (*param).num,
                ) as ::core::ffi::c_int;
            });
        }
        _ => {
            *pointer = strdup(b"unknown\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    return *pointer;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_copy_param(
    mut src: *const phpdbg_param_t,
    mut dest: *mut phpdbg_param_t,
) {
    (*dest).type_0 = (*src).type_0;
    match (*dest).type_0 as ::core::ffi::c_uint {
        5 => {
            (*dest).str_0 = _estrndup((*src).str_0, (*src).len);
            (*dest).len = (*src).len;
        }
        13 => {
            (*dest).str_0 = _estrndup((*src).str_0, (*src).len);
            (*dest).len = (*src).len;
        }
        1 => {
            (*dest).addr = (*src).addr;
        }
        6 => {
            (*dest).num = (*src).num;
        }
        4 => {
            (*dest).method.class = _estrdup((*src).method.class);
            (*dest).method.name = _estrdup((*src).method.name);
        }
        3 | 2 => {
            (*dest).file.name = _estrdup((*src).file.name);
            (*dest).file.line = (*src).file.line;
            if php_zend_type_core::value_is_nonzero((*src).num) {
                (*dest).num = (*src).num;
            }
        }
        7 => {
            (*dest).str_0 = _estrndup((*src).str_0, (*src).len);
            (*dest).num = (*src).num;
            (*dest).len = (*src).len;
        }
        8 => {
            (*dest).method.class = _estrdup((*src).method.class);
            (*dest).method.name = _estrdup((*src).method.name);
            (*dest).num = (*src).num;
        }
        9 | 0 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_hash_param(
    mut param: *const phpdbg_param_t,
) -> zend_ulong {
    let mut hash: zend_ulong = (*param).type_0 as zend_ulong;
    match (*param).type_0 as ::core::ffi::c_uint {
        5 => {
            hash = hash.wrapping_add(zend_hash_func((*param).str_0, (*param).len));
        }
        4 => {
            hash = hash
                .wrapping_add(
                    zend_hash_func((*param).method.class, strlen((*param).method.class)),
                );
            hash = hash
                .wrapping_add(
                    zend_hash_func((*param).method.name, strlen((*param).method.name)),
                );
        }
        2 => {
            hash = hash
                .wrapping_add(
                    zend_hash_func((*param).file.name, strlen((*param).file.name)),
                );
            hash = hash.wrapping_add((*param).file.line);
            if php_zend_type_core::value_is_nonzero((*param).num) {
                hash = hash.wrapping_add((*param).num as zend_ulong);
            }
        }
        1 => {
            hash = hash.wrapping_add((*param).addr);
        }
        6 => {
            hash = hash.wrapping_add((*param).num as zend_ulong);
        }
        7 => {
            hash = hash.wrapping_add(zend_hash_func((*param).str_0, (*param).len));
            hash = hash.wrapping_add((*param).num as zend_ulong);
        }
        8 => {
            hash = hash
                .wrapping_add(
                    zend_hash_func((*param).method.class, strlen((*param).method.class)),
                );
            hash = hash
                .wrapping_add(
                    zend_hash_func((*param).method.name, strlen((*param).method.name)),
                );
            if php_zend_type_core::value_is_nonzero((*param).num) {
                hash = hash.wrapping_add((*param).num as zend_ulong);
            }
        }
        9 | 0 | _ => {}
    }
    return hash;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_match_param(
    mut l: *const phpdbg_param_t,
    mut r: *const phpdbg_param_t,
) -> bool {
    if php_zend_type_core::ptr_is_present(l.is_null()) && php_zend_type_core::ptr_is_present(r.is_null()) {
        if (*l).type_0 as ::core::ffi::c_uint == (*r).type_0 as ::core::ffi::c_uint {
            let mut current_block_25: u64;
            match (*l).type_0 as ::core::ffi::c_uint {
                9 => return 1 as ::core::ffi::c_int != 0,
                7 => {
                    if (*l).num != (*r).num {
                        current_block_25 = 16924917904204750491;
                    } else {
                        current_block_25 = 7066518873679274022;
                    }
                }
                5 => {
                    current_block_25 = 7066518873679274022;
                }
                6 => return (*l).num == (*r).num,
                1 => return (*l).addr == (*r).addr,
                2 => {
                    if (*l).file.line == (*r).file.line {
                        let mut lengths: [size_t; 2] = [
                            strlen((*l).file.name),
                            strlen((*r).file.name),
                        ];
                        if lengths[0 as ::core::ffi::c_int as usize]
                            == lengths[1 as ::core::ffi::c_int as usize]
                        {
                            if php_zend_type_core::value_is_zero((*l).num) && php_zend_type_core::value_is_zero((*r).num) || (*l).num == (*r).num {
                                return memcmp(
                                    (*l).file.name as *const ::core::ffi::c_void,
                                    (*r).file.name as *const ::core::ffi::c_void,
                                    lengths[0 as ::core::ffi::c_int as usize],
                                ) == SUCCESS as ::core::ffi::c_int;
                            }
                        }
                    }
                    current_block_25 = 16924917904204750491;
                }
                8 => {
                    if (*l).num != (*r).num {
                        current_block_25 = 16924917904204750491;
                    } else {
                        current_block_25 = 3771478441772017746;
                    }
                }
                4 => {
                    current_block_25 = 3771478441772017746;
                }
                0 => return 1 as ::core::ffi::c_int != 0,
                _ => {
                    current_block_25 = 16924917904204750491;
                }
            }
            match current_block_25 {
                7066518873679274022 => {
                    return (*l).len == (*r).len
                        && memcmp(
                            (*l).str_0 as *const ::core::ffi::c_void,
                            (*r).str_0 as *const ::core::ffi::c_void,
                            (*l).len,
                        ) == SUCCESS as ::core::ffi::c_int;
                }
                3771478441772017746 => {
                    let mut lengths_0: [size_t; 2] = [
                        strlen((*l).method.class),
                        strlen((*r).method.class),
                    ];
                    if lengths_0[0 as ::core::ffi::c_int as usize]
                        == lengths_0[1 as ::core::ffi::c_int as usize]
                    {
                        if memcmp(
                            (*l).method.class as *const ::core::ffi::c_void,
                            (*r).method.class as *const ::core::ffi::c_void,
                            lengths_0[0 as ::core::ffi::c_int as usize],
                        ) == SUCCESS as ::core::ffi::c_int
                        {
                            lengths_0[0 as ::core::ffi::c_int as usize] = strlen(
                                (*l).method.name,
                            );
                            lengths_0[1 as ::core::ffi::c_int as usize] = strlen(
                                (*r).method.name,
                            );
                            if lengths_0[0 as ::core::ffi::c_int as usize]
                                == lengths_0[1 as ::core::ffi::c_int as usize]
                            {
                                return memcmp(
                                    (*l).method.name as *const ::core::ffi::c_void,
                                    (*r).method.name as *const ::core::ffi::c_void,
                                    lengths_0[0 as ::core::ffi::c_int as usize],
                                ) == SUCCESS as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_param_debug(
    mut param: *const phpdbg_param_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(param.is_null()) && php_zend_type_core::value_is_nonzero((*param).type_0 as ::core::ffi::c_uint) {
        match (*param).type_0 as ::core::ffi::c_uint {
            5 => {
                fprintf(
                    stderr,
                    b"%s STR_PARAM(%s=%zu)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).str_0,
                    (*param).len,
                );
            }
            1 => {
                fprintf(
                    stderr,
                    b"%s ADDR_PARAM(%lu)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    msg,
                    (*param).addr,
                );
            }
            3 => {
                fprintf(
                    stderr,
                    b"%s NUMERIC_FILE_PARAM(%s:#%lu)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).file.name,
                    (*param).file.line,
                );
            }
            2 => {
                fprintf(
                    stderr,
                    b"%s FILE_PARAM(%s:%lu)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).file.name,
                    (*param).file.line,
                );
            }
            4 => {
                fprintf(
                    stderr,
                    b"%s METHOD_PARAM(%s::%s)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).method.class,
                    (*param).method.name,
                );
            }
            8 => {
                fprintf(
                    stderr,
                    b"%s NUMERIC_METHOD_PARAM(%s::%s)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).method.class,
                    (*param).method.name,
                );
            }
            7 => {
                fprintf(
                    stderr,
                    b"%s NUMERIC_FUNCTION_PARAM(%s::%ld)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).str_0,
                    (*param).num,
                );
            }
            6 => {
                fprintf(
                    stderr,
                    b"%s NUMERIC_PARAM(%ld)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).num,
                );
            }
            12 => {
                fprintf(
                    stderr,
                    b"%s COND_PARAM(%s=%zu)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).str_0,
                    (*param).len,
                );
            }
            13 => {
                fprintf(
                    stderr,
                    b"%s OP_PARAM(%s=%zu)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    msg,
                    (*param).str_0,
                    (*param).len,
                );
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_free(mut stack: *mut phpdbg_param_t) {
    if php_zend_type_core::ptr_is_present((*stack).next.is_null()) {
        let mut remove: *mut phpdbg_param_t = (*stack).next;
        while php_zend_type_core::ptr_is_present(remove.is_null()) {
            let mut next: *mut phpdbg_param_t = ::core::ptr::null_mut::<
                phpdbg_param_t,
            >();
            if php_zend_type_core::ptr_is_present((*remove).next.is_null()) {
                next = (*remove).next;
            }
            match (*remove).type_0 as ::core::ffi::c_uint {
                8 | 4 => {
                    if php_zend_type_core::ptr_is_present((*remove).method.class.is_null()) {
                        _efree((*remove).method.class as *mut ::core::ffi::c_void);
                    }
                    if php_zend_type_core::ptr_is_present((*remove).method.name.is_null()) {
                        _efree((*remove).method.name as *mut ::core::ffi::c_void);
                    }
                }
                7 | 5 | 13 | 10 | 11 | 12 | 15 => {
                    if php_zend_type_core::ptr_is_present((*remove).str_0.is_null()) {
                        _efree((*remove).str_0 as *mut ::core::ffi::c_void);
                    }
                }
                3 | 2 => {
                    if php_zend_type_core::ptr_is_present((*remove).file.name.is_null()) {
                        _efree((*remove).file.name as *mut ::core::ffi::c_void);
                    }
                }
                _ => {}
            }
            free(remove as *mut ::core::ffi::c_void);
            remove = ::core::ptr::null_mut::<phpdbg_param_t>();
            if php_zend_type_core::ptr_is_absent(next.is_null()) {
                break;
            }
            remove = next;
        }
        (*stack).next = ::core::ptr::null_mut::<phpdbg_param_t>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_push(
    mut stack: *mut phpdbg_param_t,
    mut param: *mut phpdbg_param_t,
) {
    let mut next: *mut phpdbg_param_t = calloc(
        1 as size_t,
        ::core::mem::size_of::<phpdbg_param_t>() as size_t,
    ) as *mut phpdbg_param_t;
    if php_zend_type_core::ptr_is_absent(next.is_null()) {
        return;
    }
    *next = *param;
    (*next).next = ::core::ptr::null_mut::<phpdbg_param_t>();
    if php_zend_type_core::ptr_is_absent((*stack).top.is_null()) {
        (*stack).top = next;
        (*next).top = ::core::ptr::null_mut::<phpdbg_param_t>();
        (*stack).next = next;
    } else {
        (*(*stack).top).next = next;
        (*next).top = (*stack).top;
        (*stack).top = next;
    }
    (*stack).len = (*stack).len.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_separate(mut param: *mut phpdbg_param_t) {
    let mut stack: *mut phpdbg_param_t = calloc(
        1 as size_t,
        ::core::mem::size_of::<phpdbg_param_t>() as size_t,
    ) as *mut phpdbg_param_t;
    (*stack).type_0 = STACK_PARAM;
    (*stack).next = (*param).next;
    (*param).next = stack;
    (*stack).top = (*param).top;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_verify(
    mut command: *const phpdbg_command_t,
    mut stack: *mut *mut phpdbg_param_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present(command.is_null()) {
        let mut buffer: [::core::ffi::c_char; 128] = [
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
        ];
        let mut top: *const phpdbg_param_t = if php_zend_type_core::ptr_is_present(stack.is_null()) {
            *stack
        } else {
            ::core::ptr::null_mut::<phpdbg_param_t>()
        };
        let mut arg: *const ::core::ffi::c_char = (*command).args;
        let mut least: zend_ulong = 0 as zend_ulong;
        let mut received: zend_ulong = 0 as zend_ulong;
        let mut current: zend_ulong = 0 as zend_ulong;
        let mut optional: bool = 0 as ::core::ffi::c_int != 0;
        if php_zend_type_core::ptr_is_absent(arg.is_null()) || *arg == 0 {
            if php_zend_type_core::ptr_is_absent(top.is_null())
                || (*top).type_0 as ::core::ffi::c_uint
                    == STACK_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return SUCCESS as ::core::ffi::c_int;
            }
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"The command \"%s\" expected no arguments\0" as *const u8
                    as *const ::core::ffi::c_char,
                phpdbg_command_name(command, &raw mut buffer as *mut ::core::ffi::c_char),
            );
            return FAILURE as ::core::ffi::c_int;
        }
        least = 0 as zend_ulong;
        while php_zend_type_core::ptr_is_present(arg.is_null()) && php_zend_type_core::value_is_nonzero(*arg as ::core::ffi::c_int) {
            if *arg.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '|' as i32
            {
                break;
            }
            least = least.wrapping_add(1);
            arg = arg.offset(1);
        }
        arg = (*command).args;
        while php_zend_type_core::ptr_is_present(arg.is_null()) && php_zend_type_core::value_is_nonzero(*arg as ::core::ffi::c_int) {
            if php_zend_type_core::ptr_is_present(top.is_null())
                && (*top).type_0 as ::core::ffi::c_uint
                    == STACK_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                break;
            }
            current = current.wrapping_add(1);
            match *arg as ::core::ffi::c_int {
                124 => {
                    current = current.wrapping_sub(1);
                    optional = 1 as ::core::ffi::c_int != 0;
                    arg = arg.offset(1);
                    continue;
                }
                105 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"raw input\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"raw input\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                115 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"string\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"string\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                110 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"number\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != NUMERIC_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"number\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                109 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"method\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != METHOD_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"method\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                97 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"address\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != ADDR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"address\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                102 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"file:line\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != FILE_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"file:line\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                99 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"condition\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != COND_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"condition\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                111 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"opcode\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != OP_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"opcode\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                98 => {
                    if php_zend_type_core::ptr_is_absent(top.is_null()) {
                        if !optional {
                            phpdbg_print(
                                P_ERROR as ::core::ffi::c_int,
                                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                                b"The command \"%s\" expected %s and got nothing at parameter %lu\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                phpdbg_command_name(
                                    command,
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                ),
                                b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
                                current,
                            );
                            return FAILURE as ::core::ffi::c_int;
                        }
                    } else if (*top).type_0 as ::core::ffi::c_uint
                        != NUMERIC_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        phpdbg_print(
                            P_ERROR as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b"The command \"%s\" expected %s and got %s at parameter %lu\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_command_name(
                                command,
                                &raw mut buffer as *mut ::core::ffi::c_char,
                            ),
                            b"boolean\0" as *const u8 as *const ::core::ffi::c_char,
                            phpdbg_get_param_type(top),
                            current,
                        );
                        return FAILURE as ::core::ffi::c_int;
                    }
                }
                42 | _ => {}
            }
            if php_zend_type_core::ptr_is_absent(top.is_null()) {
                break;
            }
            top = (*top).next;
            received = received.wrapping_add(1);
            arg = arg.offset(1);
        }
        if received < least {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"The command \"%s\" expected at least %lu arguments (%s) and received %lu\0"
                    as *const u8 as *const ::core::ffi::c_char,
                phpdbg_command_name(
                    command,
                    &raw mut buffer as *mut ::core::ffi::c_char,
                ),
                least,
                (*command).args,
                received,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_resolve(
    mut commands: *const phpdbg_command_t,
    mut parent: *const phpdbg_command_t,
    mut top: *mut *mut phpdbg_param_t,
) -> *const phpdbg_command_t {
    let mut command: *const phpdbg_command_t = commands;
    let mut name: *mut phpdbg_param_t = *top;
    let mut matched: [*const phpdbg_command_t; 3] = [
        ::core::ptr::null::<phpdbg_command_t>(),
        ::core::ptr::null::<phpdbg_command_t>(),
        ::core::ptr::null::<phpdbg_command_t>(),
    ];
    let mut matches: zend_ulong = 0 as zend_ulong;
    while php_zend_type_core::ptr_is_present(command.is_null()) && php_zend_type_core::ptr_is_present((*command).name.is_null())
        && (*command).handler.is_some()
    {
        if php_zend_type_core::value_is_one((*name).len) || (*command).name_len >= (*name).len {
            if php_zend_type_core::value_is_nonzero((*command).alias as ::core::ffi::c_int) && php_zend_type_core::value_is_one((*name).len)
            {
                if (*command).alias as ::core::ffi::c_int
                    == *(*name).str_0 as ::core::ffi::c_int
                {
                    matched[matches as usize] = command;
                    matches = matches.wrapping_add(1);
                }
            } else if strncasecmp((*command).name, (*name).str_0, (*name).len)
                == SUCCESS as ::core::ffi::c_int
            {
                if !(matches < 3 as zend_ulong) {
                    break;
                }
                if (*name).len != (*command).name_len
                    && php_zend_type_core::value_is_nonzero((*command).alias as ::core::ffi::c_int)
                    || (*name).len == (*command).name_len
                {
                    matched[matches as usize] = command;
                    matches = matches.wrapping_add(1);
                }
                if (*name).len == (*command).name_len {
                    break;
                }
            }
        }
        command = command.offset(1);
    }
    match matches {
        0 => {
            if php_zend_type_core::ptr_is_present(parent.is_null()) {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"The command \"%s %s\" could not be found\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*parent).name,
                    (*name).str_0,
                );
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"The command \"%s\" could not be found\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*name).str_0,
                );
            }
            return parent;
        }
        1 => {
            *top = (**top).next;
            command = matched[0 as ::core::ffi::c_int as usize];
        }
        _ => {
            let mut list: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut it: uint32_t = 0 as uint32_t;
            let mut pos: size_t = 0 as size_t;
            while (it as zend_ulong) < matches {
                if php_zend_type_core::ptr_is_absent(list.is_null()) {
                    list = (if 0 != 0 {
                        if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 8 as size_t
                        {
                            _emalloc_8()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 16 as size_t
                        {
                            _emalloc_16()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 24 as size_t
                        {
                            _emalloc_24()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 32 as size_t
                        {
                            _emalloc_32()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 40 as size_t
                        {
                            _emalloc_40()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 48 as size_t
                        {
                            _emalloc_48()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 56 as size_t
                        {
                            _emalloc_56()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 64 as size_t
                        {
                            _emalloc_64()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 80 as size_t
                        {
                            _emalloc_80()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 96 as size_t
                        {
                            _emalloc_96()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 112 as size_t
                        {
                            _emalloc_112()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 128 as size_t
                        {
                            _emalloc_128()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 160 as size_t
                        {
                            _emalloc_160()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 192 as size_t
                        {
                            _emalloc_192()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 224 as size_t
                        {
                            _emalloc_224()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 256 as size_t
                        {
                            _emalloc_256()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 320 as size_t
                        {
                            _emalloc_320()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 384 as size_t
                        {
                            _emalloc_384()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 448 as size_t
                        {
                            _emalloc_448()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 512 as size_t
                        {
                            _emalloc_512()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 640 as size_t
                        {
                            _emalloc_640()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 768 as size_t
                        {
                            _emalloc_768()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 896 as size_t
                        {
                            _emalloc_896()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 1024 as size_t
                        {
                            _emalloc_1024()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 1280 as size_t
                        {
                            _emalloc_1280()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 1536 as size_t
                        {
                            _emalloc_1536()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 1792 as size_t
                        {
                            _emalloc_1792()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 2048 as size_t
                        {
                            _emalloc_2048()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 2560 as size_t
                        {
                            _emalloc_2560()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= 3072 as size_t
                        {
                            _emalloc_3072()
                        } else if (*matched[it as usize])
                            .name_len
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ) <= ZEND_MM_MAX_LARGE_SIZE
                        {
                            _emalloc_large(
                                (*matched[it as usize])
                                    .name_len
                                    .wrapping_add(1 as size_t)
                                    .wrapping_add(
                                        (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                        {
                                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t)
                                        } else {
                                            0 as size_t
                                        }),
                                    ),
                            )
                        } else {
                            _emalloc_huge(
                                (*matched[it as usize])
                                    .name_len
                                    .wrapping_add(1 as size_t)
                                    .wrapping_add(
                                        (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                        {
                                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                                as size_t)
                                                .wrapping_sub(1 as size_t)
                                        } else {
                                            0 as size_t
                                        }),
                                    ),
                            )
                        }
                    } else {
                        _emalloc(
                            (*matched[it as usize])
                                .name_len
                                .wrapping_add(1 as size_t)
                                .wrapping_add(
                                    (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                    {
                                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t)
                                    } else {
                                        0 as size_t
                                    }),
                                ),
                        )
                    }) as *mut ::core::ffi::c_char;
                } else {
                    list = _erealloc(
                        list as *mut ::core::ffi::c_void,
                        pos
                            .wrapping_add((*matched[it as usize]).name_len)
                            .wrapping_add(1 as size_t)
                            .wrapping_add(
                                (if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches
                                {
                                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                        as size_t)
                                        .wrapping_sub(1 as size_t)
                                } else {
                                    0 as size_t
                                }),
                            ),
                    ) as *mut ::core::ffi::c_char;
                }
                memcpy(
                    list.offset(pos as isize) as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                    (*matched[it as usize]).name as *const ::core::ffi::c_void,
                    (*matched[it as usize]).name_len,
                );
                pos = pos.wrapping_add((*matched[it as usize]).name_len);
                if (it.wrapping_add(1 as uint32_t) as zend_ulong) < matches {
                    memcpy(
                        list.offset(pos as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        b", \0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    pos = (pos as ::core::ffi::c_ulong)
                        .wrapping_add(
                            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                                .wrapping_sub(1 as usize) as ::core::ffi::c_ulong,
                        ) as size_t as size_t;
                }
                *list.offset(pos as isize) = 0 as ::core::ffi::c_char;
                it = it.wrapping_add(1);
            }
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"The command \"%s\" is ambiguous, matching %lu commands (%s)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*name).str_0,
                matches,
                list,
            );
            _efree(list as *mut ::core::ffi::c_void);
            return ::core::ptr::null::<phpdbg_command_t>();
        }
    }
    if php_zend_type_core::ptr_is_present((*command).subs.is_null()) && php_zend_type_core::ptr_is_present((*top).is_null())
        && (**top).type_0 as ::core::ffi::c_uint
            == STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return phpdbg_stack_resolve((*command).subs, command, top)
    } else {
        return command
    };
}
unsafe extern "C" fn phpdbg_internal_stack_execute(
    mut stack: *mut phpdbg_param_t,
    mut allow_async_unsafe: bool,
) -> ::core::ffi::c_int {
    let mut handler: *const phpdbg_command_t = ::core::ptr::null::<phpdbg_command_t>();
    let mut top: *mut phpdbg_param_t = (*stack).next;
    match (*top).type_0 as ::core::ffi::c_uint {
        10 => {
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
            return phpdbg_do_ev(top);
        }
        15 => {
            if !allow_async_unsafe {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"run command is disallowed during hard interrupt\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
            return phpdbg_do_run(top);
        }
        11 => {
            if !allow_async_unsafe {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"sh command is disallowed during hard interrupt\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                return FAILURE as ::core::ffi::c_int;
            }
            phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
            phpdbg_free_err_buf();
            return phpdbg_do_sh(top);
        }
        5 => {
            handler = phpdbg_stack_resolve(
                &raw const phpdbg_prompt_commands as *const phpdbg_command_t,
                ::core::ptr::null::<phpdbg_command_t>(),
                &raw mut top,
            );
            if php_zend_type_core::ptr_is_present(handler.is_null()) {
                if !allow_async_unsafe
                    && php_zend_type_core::flags_are_clear((*handler).flags as ::core::ffi::c_int, PHPDBG_ASYNC_SAFE)
                {
                    phpdbg_print(
                        P_ERROR as ::core::ffi::c_int,
                        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                        b"%s command is disallowed during hard interrupt\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*handler).name,
                    );
                    return FAILURE as ::core::ffi::c_int;
                }
                if phpdbg_stack_verify(handler, &raw mut top)
                    == SUCCESS as ::core::ffi::c_int
                {
                    phpdbg_activate_err_buf(0 as ::core::ffi::c_int != 0);
                    phpdbg_free_err_buf();
                    return (*handler).handler.expect("non-null function pointer")(top);
                }
            }
            return FAILURE as ::core::ffi::c_int;
        }
        _ => {
            phpdbg_print(
                P_ERROR as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"The first parameter makes no sense !\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return FAILURE as ::core::ffi::c_int;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_stack_execute(
    mut stack: *mut phpdbg_param_t,
    mut allow_async_unsafe: bool,
) -> ::core::ffi::c_int {
    let mut top: *mut phpdbg_param_t = stack;
    if (*stack).type_0 as ::core::ffi::c_uint
        != STACK_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"The passed argument was not a stack !\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    if php_zend_type_core::value_is_zero((*stack).len) {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"The stack contains nothing !\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return FAILURE as ::core::ffi::c_int;
    }
    loop {
        if (*top).type_0 as ::core::ffi::c_uint
            == STACK_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut result: ::core::ffi::c_int = 0;
            result = phpdbg_internal_stack_execute(top, allow_async_unsafe);
            if result != SUCCESS as ::core::ffi::c_int {
                return result;
            }
        }
        top = (*top).next;
        if php_zend_type_core::ptr_is_absent(top.is_null()) {
            break;
        }
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_read_input(
    mut buffered: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if phpdbg_globals.flags as ::core::ffi::c_ulonglong
        & (PHPDBG_IS_STOPPING | PHPDBG_IS_RUNNING) != PHPDBG_IS_STOPPING
    {
        if php_zend_type_core::ptr_is_absent(buffered.is_null()) {
            let mut buf: [::core::ffi::c_char; 500] = [0; 500];
            phpdbg_print(
                P_WRITE as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                phpdbg_get_prompt(),
            );
            phpdbg_consume_stdin_line(&raw mut buf as *mut ::core::ffi::c_char);
            buffer = _estrdup(&raw mut buf as *mut ::core::ffi::c_char);
        } else {
            buffer = _estrdup(buffered);
        }
    }
    if php_zend_type_core::ptr_is_present(buffer.is_null())
        && *(*__ctype_b_loc())
            .offset(*buffer as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        let mut trimmed: *mut ::core::ffi::c_char = buffer;
        while *(*__ctype_b_loc())
            .offset(*trimmed as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            trimmed = trimmed.offset(1);
        }
        trimmed = _estrdup(trimmed);
        _efree(buffer as *mut ::core::ffi::c_void);
        buffer = trimmed;
    }
    if php_zend_type_core::ptr_is_present(buffer.is_null()) && strlen(buffer) != 0 {
        if php_zend_type_core::ptr_is_present(phpdbg_globals.buffer.is_null()) {
            free(phpdbg_globals.buffer as *mut ::core::ffi::c_void);
        }
        phpdbg_globals.buffer = strdup(buffer);
    } else if php_zend_type_core::ptr_is_present(phpdbg_globals.buffer.is_null()) {
        if php_zend_type_core::ptr_is_present(buffer.is_null()) {
            _efree(buffer as *mut ::core::ffi::c_void);
        }
        buffer = _estrdup(phpdbg_globals.buffer);
    }
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_destroy_input(mut input: *mut *mut ::core::ffi::c_char) {
    _efree(*input as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_ask_user_permission(
    mut question: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 500] = [0; 500];
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        question,
    );
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b" (type y or n): \0" as *const u8 as *const ::core::ffi::c_char,
    );
    loop {
        phpdbg_consume_stdin_line(&raw mut buf as *mut ::core::ffi::c_char);
        if (buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\n' as i32
            || buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\r' as i32
                && buf[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == '\n' as i32)
            && (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'y' as i32
                || buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    == 'n' as i32)
        {
            if buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'y' as i32
            {
                return SUCCESS as ::core::ffi::c_int;
            }
            return FAILURE as ::core::ffi::c_int;
        }
        phpdbg_out_internal(
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Please enter either y (yes) or n (no): \0" as *const u8
                as *const ::core::ffi::c_char,
        );
    };
}
pub const PHPDBG_ASYNC_SAFE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_IS_QUITTING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 16 as ::core::ffi::c_int;
pub const PHPDBG_IS_CLEANING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 18 as ::core::ffi::c_int;
pub const PHPDBG_IS_RUNNING: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 19 as ::core::ffi::c_int;
pub const PHPDBG_IS_STOPPING: ::core::ffi::c_ulonglong = PHPDBG_IS_QUITTING
    | PHPDBG_IS_CLEANING;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
