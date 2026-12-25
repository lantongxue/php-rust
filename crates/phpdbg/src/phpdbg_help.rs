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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_spprintf(
        message: *mut *mut ::core::ffi::c_char,
        max_len: size_t,
        format: *const ::core::ffi::c_char,
        ...
    ) -> size_t;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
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
    fn phpdbg_get_prompt() -> *const ::core::ffi::c_char;
    fn phpdbg_get_terminal_width() -> uint32_t;
    static mut phpdbg_globals: zend_phpdbg_globals;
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
pub type C2RustUnnamed_27 = ::core::ffi::c_uint;
pub const P_LOG: C2RustUnnamed_27 = 7;
pub const P_STDERR: C2RustUnnamed_27 = 6;
pub const P_STDOUT: C2RustUnnamed_27 = 5;
pub const P_WRITE: C2RustUnnamed_27 = 4;
pub const P_WRITELN: C2RustUnnamed_27 = 3;
pub const P_NOTICE: C2RustUnnamed_27 = 2;
pub const P_ERROR: C2RustUnnamed_27 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_29,
    pub ptr: C2RustUnnamed_28,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_28 {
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
pub union C2RustUnnamed_29 {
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
    pub file: C2RustUnnamed_31,
    pub method: C2RustUnnamed_30,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_30 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_color_t {
    pub name: *mut ::core::ffi::c_char,
    pub name_length: size_t,
    pub code: [::core::ffi::c_char; 12],
}
pub type phpdbg_color_t = _phpdbg_color_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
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
pub struct _phpdbg_watch_collision {
    pub ref_0: phpdbg_watchpoint_t,
    pub reference: phpdbg_watchpoint_t,
    pub parents: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_33,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_32 {
    pub zv: zval,
    pub bucket: Bucket,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
    pub str_0: *mut zend_string,
}
pub type phpdbg_watch_collision = _phpdbg_watch_collision;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub zv: *mut zval,
    pub ref_0: *mut zend_refcounted,
    pub bucket: *mut Bucket,
    pub ptr: *mut ::core::ffi::c_void,
}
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
    pub backup: C2RustUnnamed_34,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_34 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watch_element = _phpdbg_watch_element;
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
pub type phpdbg_oplog_entry = _phpdbg_oplog_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_oplog_list {
    pub prev: *mut phpdbg_oplog_list,
    pub start: phpdbg_oplog_entry,
}
pub type phpdbg_oplog_list = _phpdbg_oplog_list;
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
    pub io: [C2RustUnnamed_36; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_35,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_35 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_36 {
    pub fd: ::core::ffi::c_int,
}
pub type zend_phpdbg_globals = _zend_phpdbg_globals;
pub type phpdbg_help_text_t = _phpdbg_help_text_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_help_text_t {
    pub key: *mut ::core::ffi::c_char,
    pub text: *mut ::core::ffi::c_char,
}
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
pub const PHPDBG_IS_COLOURED: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 17 as ::core::ffi::c_int;
pub const PHPDBG_STDOUT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut phpdbg_help_commands: [phpdbg_command_t; 6] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 6];
unsafe extern "C" fn pretty_print(mut text: *const ::core::ffi::c_char) {
    let mut new: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut prompt_escape: *const ::core::ffi::c_char = phpdbg_get_prompt();
    let mut prompt_escape_len: size_t = strlen(prompt_escape);
    let mut prompt_len: size_t = strlen(
        phpdbg_globals.prompt[0 as ::core::ffi::c_int as usize],
    );
    let mut bold_on_escape: *const ::core::ffi::c_char = if phpdbg_globals.flags
        as ::core::ffi::c_ulonglong & PHPDBG_IS_COLOURED != 0
    {
        b"\x1B[1m\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut bold_off_escape: *const ::core::ffi::c_char = if phpdbg_globals.flags
        as ::core::ffi::c_ulonglong & PHPDBG_IS_COLOURED != 0
    {
        b"\x1B[0m\0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut bold_escape_len: size_t = strlen(bold_on_escape);
    let mut term_width: uint32_t = phpdbg_get_terminal_width();
    let mut size: uint32_t = 0 as uint32_t;
    let mut in_bold: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut last_new_blank: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut last_blank_count: uint32_t = 0 as uint32_t;
    let mut line_count: uint32_t = 0 as uint32_t;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    p = text;
    while *p != 0 {
        if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '*' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '*' as i32
        {
            size = (size as size_t)
                .wrapping_add(bold_escape_len.wrapping_sub(2 as size_t)) as uint32_t
                as uint32_t;
            p = p.offset(1);
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '$' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'P' as i32
        {
            size = (size as size_t)
                .wrapping_add(prompt_escape_len.wrapping_sub(2 as size_t)) as uint32_t
                as uint32_t;
            p = p.offset(1);
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            p = p.offset(1);
        }
        p = p.offset(1);
    }
    size = (size as ::core::ffi::c_long
        + (p.offset_from(text) as ::core::ffi::c_long + 1 as ::core::ffi::c_long))
        as uint32_t;
    new = (if 0 != 0 {
        if size <= 8 as uint32_t {
            _emalloc_8()
        } else if size <= 16 as uint32_t {
            _emalloc_16()
        } else if size <= 24 as uint32_t {
            _emalloc_24()
        } else if size <= 32 as uint32_t {
            _emalloc_32()
        } else if size <= 40 as uint32_t {
            _emalloc_40()
        } else if size <= 48 as uint32_t {
            _emalloc_48()
        } else if size <= 56 as uint32_t {
            _emalloc_56()
        } else if size <= 64 as uint32_t {
            _emalloc_64()
        } else if size <= 80 as uint32_t {
            _emalloc_80()
        } else if size <= 96 as uint32_t {
            _emalloc_96()
        } else if size <= 112 as uint32_t {
            _emalloc_112()
        } else if size <= 128 as uint32_t {
            _emalloc_128()
        } else if size <= 160 as uint32_t {
            _emalloc_160()
        } else if size <= 192 as uint32_t {
            _emalloc_192()
        } else if size <= 224 as uint32_t {
            _emalloc_224()
        } else if size <= 256 as uint32_t {
            _emalloc_256()
        } else if size <= 320 as uint32_t {
            _emalloc_320()
        } else if size <= 384 as uint32_t {
            _emalloc_384()
        } else if size <= 448 as uint32_t {
            _emalloc_448()
        } else if size <= 512 as uint32_t {
            _emalloc_512()
        } else if size <= 640 as uint32_t {
            _emalloc_640()
        } else if size <= 768 as uint32_t {
            _emalloc_768()
        } else if size <= 896 as uint32_t {
            _emalloc_896()
        } else if size <= 1024 as uint32_t {
            _emalloc_1024()
        } else if size <= 1280 as uint32_t {
            _emalloc_1280()
        } else if size <= 1536 as uint32_t {
            _emalloc_1536()
        } else if size <= 1792 as uint32_t {
            _emalloc_1792()
        } else if size <= 2048 as uint32_t {
            _emalloc_2048()
        } else if size <= 2560 as uint32_t {
            _emalloc_2560()
        } else if size <= 3072 as uint32_t {
            _emalloc_3072()
        } else if size as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size as size_t)
        } else {
            _emalloc_huge(size as size_t)
        }
    } else {
        _emalloc(size as size_t)
    }) as *mut ::core::ffi::c_char;
    p = text;
    q = new;
    while *p != 0 {
        if (*p as ::core::ffi::c_int == ' ' as i32) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            last_new_blank = q;
            let fresh0 = line_count;
            line_count = line_count.wrapping_add(1);
            last_blank_count = fresh0;
            let fresh1 = q;
            q = q.offset(1);
            *fresh1 = ' ' as i32 as ::core::ffi::c_char;
        } else if (*p as ::core::ffi::c_int == '\n' as i32) as ::core::ffi::c_int
            as ::core::ffi::c_long != 0
        {
            last_new_blank = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let fresh2 = q;
            q = q.offset(1);
            *fresh2 = *p;
            last_blank_count = 0 as uint32_t;
            line_count = 0 as uint32_t;
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '*' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '*' as i32
        {
            if php_zend_type_core::value_is_nonzero(bold_escape_len) {
                in_bold = (php_zend_type_core::value_is_zero(in_bold)) as ::core::ffi::c_int;
                q = zend_mempcpy(
                    q as *mut ::core::ffi::c_void,
                    (if php_zend_type_core::value_is_nonzero(in_bold) { bold_on_escape } else { bold_off_escape })
                        as *const ::core::ffi::c_void,
                    bold_escape_len,
                ) as *mut ::core::ffi::c_char;
            }
            p = p.offset(1);
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '$' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == 'P' as i32
        {
            q = zend_mempcpy(
                q as *mut ::core::ffi::c_void,
                prompt_escape as *const ::core::ffi::c_void,
                prompt_escape_len,
            ) as *mut ::core::ffi::c_char;
            line_count = (line_count as size_t).wrapping_add(prompt_len) as uint32_t
                as uint32_t;
            p = p.offset(1);
        } else if (*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            p = p.offset(1);
            let fresh3 = q;
            q = q.offset(1);
            *fresh3 = *p;
            line_count = line_count.wrapping_add(1);
        } else {
            let fresh4 = q;
            q = q.offset(1);
            *fresh4 = *p;
            line_count = line_count.wrapping_add(1);
        }
        if (line_count >= term_width) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            && php_zend_type_core::ptr_is_present(last_new_blank.is_null())
        {
            *last_new_blank = '\n' as i32 as ::core::ffi::c_char;
            last_new_blank = ::core::ptr::null_mut::<::core::ffi::c_char>();
            line_count = line_count.wrapping_sub(last_blank_count);
            last_blank_count = 0 as uint32_t;
        }
        p = p.offset(1);
    }
    let fresh5 = q;
    q = q.offset(1);
    *fresh5 = '\0' as i32 as ::core::ffi::c_char;
    if q.offset_from(new) as ::core::ffi::c_long > size as ::core::ffi::c_long {
        phpdbg_print(
            P_ERROR as ::core::ffi::c_int,
            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
            b"Output overrun of %u bytes\0" as *const u8 as *const ::core::ffi::c_char,
            (q.offset_from(new) as ::core::ffi::c_long - size as ::core::ffi::c_long)
                as uint32_t,
        );
    }
    phpdbg_out_internal(
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        new,
    );
    _efree(new as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn summary_print(cmd: *const phpdbg_command_t) {
    let mut summary: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    zend_spprintf(
        &raw mut summary,
        0 as size_t,
        b"Command: **%s**  Alias: **%c**  **%s**\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (*cmd).name,
        (*cmd).alias as ::core::ffi::c_int,
        (*cmd).tip,
    );
    pretty_print(summary);
    _efree(summary as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn get_help(
    key: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const phpdbg_help_text_t = ::core::ptr::null::<phpdbg_help_text_t>();
    p = &raw const phpdbg_help_text as *const phpdbg_help_text_t;
    while php_zend_type_core::ptr_is_present((*p).key.is_null()) {
        if strcmp((*p).key, key) == 0 {
            return (*p).text;
        }
        p = p.offset(1);
    }
    return b"\0" as *const u8 as *const ::core::ffi::c_char;
}
unsafe extern "C" fn get_command(
    mut key: *const ::core::ffi::c_char,
    mut len: size_t,
    mut command: *mut *const phpdbg_command_t,
    mut commands: *const phpdbg_command_t,
) -> ::core::ffi::c_int {
    let mut c: *const phpdbg_command_t = ::core::ptr::null::<phpdbg_command_t>();
    let mut num_matches: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if php_zend_type_core::value_is_one(len) {
        c = commands;
        while php_zend_type_core::ptr_is_present((*c).name.is_null()) {
            if (*c).alias as ::core::ffi::c_int
                == *key.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            {
                num_matches = num_matches.wrapping_add(1);
                if num_matches == 1 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present(command.is_null()) {
                    *command = c;
                }
            }
            c = c.offset(1);
        }
    } else {
        c = commands;
        while php_zend_type_core::ptr_is_present((*c).name.is_null()) {
            if strncmp((*c).name, key, len) == 0 {
                num_matches = num_matches.wrapping_add(1);
                if num_matches == 1 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present(command.is_null()) {
                    *command = c;
                }
            }
            c = c.offset(1);
        }
    }
    return num_matches as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_help_cmd(mut type_0: *const ::core::ffi::c_char) {
    let mut help: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(type_0.is_null()) {
        pretty_print(
            get_help(b"overview!\0" as *const u8 as *const ::core::ffi::c_char),
        );
        return;
    }
    help = get_help(type_0);
    if php_zend_type_core::ptr_is_absent(help.is_null())
        || memcmp(
            help as *const ::core::ffi::c_void,
            b"\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_char; 1]>() as size_t,
        ) == SUCCESS as ::core::ffi::c_int
    {
        pretty_print(
            get_help(b"overview!\0" as *const u8 as *const ::core::ffi::c_char),
        );
        pretty_print(
            b"\nrequested help page could not be found\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    pretty_print(help);
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_help(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut cmd: *const phpdbg_command_t = ::core::ptr::null::<phpdbg_command_t>();
    let mut n: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(param.is_null())
        || (*param).type_0 as ::core::ffi::c_uint
            == EMPTY_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        pretty_print(
            get_help(b"overview!\0" as *const u8 as *const ::core::ffi::c_char),
        );
        return SUCCESS as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present(param.is_null())
        && (*param).type_0 as ::core::ffi::c_uint
            == STR_PARAM as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        n = get_command(
            (*param).str_0,
            (*param).len,
            &raw mut cmd,
            &raw const phpdbg_prompt_commands as *const phpdbg_command_t,
        );
        if n == 1 as ::core::ffi::c_int {
            summary_print(cmd);
            pretty_print(get_help((*cmd).name));
            return SUCCESS as ::core::ffi::c_int;
        } else if n > 1 as ::core::ffi::c_int {
            if (*param).len > 1 as size_t {
                cmd = &raw const phpdbg_prompt_commands as *const phpdbg_command_t;
                while php_zend_type_core::ptr_is_present((*cmd).name.is_null()) {
                    if strncmp((*cmd).name, (*param).str_0, (*param).len) == 0 {
                        summary_print(cmd);
                    }
                    cmd = cmd.offset(1);
                }
                pretty_print(
                    get_help(b"duplicate!\0" as *const u8 as *const ::core::ffi::c_char),
                );
                return SUCCESS as ::core::ffi::c_int;
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"Internal help error, non-unique alias \"%c\"\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *(*param).str_0.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int,
                );
                return FAILURE as ::core::ffi::c_int;
            }
        } else {
            n = get_command(
                (*param).str_0,
                (*param).len,
                &raw mut cmd,
                &raw const phpdbg_help_commands as *const phpdbg_command_t,
            );
            if n > 0 as ::core::ffi::c_int {
                if (*cmd).alias as ::core::ffi::c_int == 'a' as i32 {
                    return (*cmd).handler.expect("non-null function pointer")(param)
                } else {
                    pretty_print(get_help((*cmd).name));
                    return SUCCESS as ::core::ffi::c_int;
                }
            } else {
                phpdbg_print(
                    P_ERROR as ::core::ffi::c_int,
                    phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                    b"No help topic found for %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*param).str_0,
                );
            }
        }
    }
    return FAILURE as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_help_aliases(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut c: *const phpdbg_command_t = ::core::ptr::null::<phpdbg_command_t>();
    let mut c_sub: *const phpdbg_command_t = ::core::ptr::null::<phpdbg_command_t>();
    let mut len: ::core::ffi::c_int = 0;
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b"Below are the aliased, short versions of all supported commands\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    c = &raw const phpdbg_prompt_commands as *const phpdbg_command_t;
    while php_zend_type_core::ptr_is_present((*c).name.is_null()) {
        if php_zend_type_core::value_is_nonzero((*c).alias as ::core::ffi::c_int)
            && (*c).alias as ::core::ffi::c_int != 'h' as i32
        {
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b" %c     %-20s  %s\0" as *const u8 as *const ::core::ffi::c_char,
                (*c).alias as ::core::ffi::c_int,
                (*c).name,
                (*c).tip,
            );
            if php_zend_type_core::ptr_is_present((*c).subs.is_null()) {
                len = ((20 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_sub((*c).name_len) as ::core::ffi::c_int;
                c_sub = (*c).subs;
                while php_zend_type_core::value_is_nonzero((*c_sub).alias) {
                    if php_zend_type_core::value_is_nonzero((*c_sub).alias) {
                        phpdbg_print(
                            P_WRITELN as ::core::ffi::c_int,
                            phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                            b" %c %c   %s %-*s  %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*c).alias as ::core::ffi::c_int,
                            (*c_sub).alias as ::core::ffi::c_int,
                            (*c).name,
                            len,
                            (*c_sub).name,
                            (*c_sub).tip,
                        );
                    }
                    c_sub = c_sub.offset(1);
                }
            }
        }
        c = c.offset(1);
    }
    get_command(
        b"h\0" as *const u8 as *const ::core::ffi::c_char,
        1 as size_t,
        &raw mut c,
        &raw const phpdbg_prompt_commands as *const phpdbg_command_t,
    );
    phpdbg_print(
        P_WRITELN as ::core::ffi::c_int,
        phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
        b" %c     %-20s  %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*c).alias as ::core::ffi::c_int,
        (*c).name,
        (*c).tip,
    );
    len = ((20 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
        .wrapping_sub((*c).name_len) as ::core::ffi::c_int;
    c_sub = (*c).subs;
    while php_zend_type_core::value_is_nonzero((*c_sub).alias) {
        if php_zend_type_core::value_is_nonzero((*c_sub).alias) {
            phpdbg_print(
                P_WRITELN as ::core::ffi::c_int,
                phpdbg_globals.io[PHPDBG_STDOUT as usize].fd,
                b" %c %c   %s %-*s  %s\0" as *const u8 as *const ::core::ffi::c_char,
                (*c).alias as ::core::ffi::c_int,
                (*c_sub).alias as ::core::ffi::c_int,
                (*c).name,
                len,
                (*c_sub).name,
                (*c_sub).tip,
            );
        }
        c_sub = c_sub.offset(1);
    }
    pretty_print(get_help(b"aliases!\0" as *const u8 as *const ::core::ffi::c_char));
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut phpdbg_help_text: [phpdbg_help_text_t; 32] = [
    _phpdbg_help_text_t {
        key: b"overview!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\n**phpdbg** is a lightweight, powerful and easy to use debugging platform for PHP\nIt supports the following commands:\n\n**Information**\n  **list**      list PHP source\n  **info**      displays information on the debug session\n  **print**     show opcodes\n  **frame**     select a stack frame and print a stack frame summary\n  **generator** show active generators or select a generator frame\n  **back**      shows the current backtrace\n  **help**      provide help on a topic\n\n**Starting and Stopping Execution**\n  **exec**      set execution context\n  **stdin**     set executing script from stdin\n  **run**       attempt execution\n  **step**      continue execution until other line is reached\n  **continue**  continue execution\n  **until**     continue execution up to the given location\n  **next**      continue execution up to the given location and halt on the first line after it\n  **finish**    continue up to end of the current execution frame\n  **leave**     continue up to end of the current execution frame and halt after the calling instruction\n  **break**     set a breakpoint at the specified target\n  **watch**     set a watchpoint on $variable\n  **clear**     clear one or all breakpoints\n  **clean**     clean the execution environment\n\n**Miscellaneous**\n  **set**       set the phpdbg configuration\n  **source**    execute a phpdbginit script\n  **register**  register a phpdbginit function as a command alias\n  **sh**        shell a command\n  **ev**        evaluate some code\n  **quit**      exit phpdbg\n\nType **help <command>** or (**help alias**) to get detailed help on any of the above commands, for example **help list** or **h l**.  Note that help will also match partial commands if unique (and list out options if not unique), so **help exp** will give help on the **export** command, but **help ex** will list the summary for **exec** and **export**.\n\nType **help aliases** to show a full alias list, including any registered phpdbginit functions\nType **help syntax** for a general introduction to the command syntax.\nType **help options** for a list of phpdbg command line options.\nType **help phpdbginit** to show how to customize the debugger environment.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"options\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\nBelow are the command line options supported by phpdbg\n\n**Command Line Options and Flags**\n  **Option**  **Example Argument**    **Description**\n  **-c**      **-c**/my/php.ini       Set php.ini file to load\n  **-d**      **-d**memory_limit=4G   Set a php.ini directive\n  **-n**                          Disable default php.ini\n  **-q**                          Suppress welcome banner\n  **-v**                          Enable oplog output\n  **-b**                          Disable colour\n  **-i**      **-i**my.init           Set .phpdbginit file\n  **-I**                          Ignore default .phpdbginit\n  **-r**                          Run execution context\n  **-rr**                         Run execution context and quit after execution (not respecting breakpoints)\n  **-e**                          Generate extended information for debugger/profiler\n  **-E**                          Enable step through eval, careful!\n  **-s**      **-s=**, **-s**=foo         Read code to execute from stdin with an optional delimiter\n  **-S**      **-S**cli               Override SAPI name, careful!\n  **-p**      **-p**, **-p=func**, **-p* **   Output opcodes and quit\n  **-z**      **-z**extlib            Load Zend extension\n  **-h**                          Print the help overview\n  **-V**                          Print version number\n  **--**      **--** arg1 arg2        Use to delimit phpdbg arguments and php $argv; append any $argv argument after it\n\n**Reading from stdin**\n\nThe **-s** option allows inputting a script to execute directly from stdin. The given delimiter (\"foo\" in the example) needs to be specified at the end of the input on its own line, followed by a line break. If **-rr** has been specified, it is allowed to omit the delimiter (**-s=**) and it will read until EOF. See also the help entry for the **stdin** command.\n\n**Opcode output**\n\nOutputting opcodes requires that a file path is passed as last argument. Modes of execution:\n**-p** Outputs the main execution context\n**-p* **Outputs all opcodes in the whole file (including classes and functions)\n**-p=function_name** Outputs opcodes of a given function in the file\n**-p=class_name::** Outputs opcodes of all the methods of a given class\n**-p=class_name::method** Outputs opcodes of a given method\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"phpdbginit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\nPhpdbg uses an debugger script file to initialize the debugger context.  By default, phpdbg looks for the file named **.phpdbginit** in the current working directory.  This location can be overridden on the command line using the **-i** switch (see **help options** for a more details).\n\nDebugger scripts can also be executed using the **source** command.\n\nA script file can contain a sequence of valid debugger commands, comments and embedded PHP code. \n\nComment lines are prefixed by the **#** character.  Note that comments are only allowed in script files and not in interactive sessions.\n\nPHP code is delimited by the start and end escape tags **<:** and **:>**. PHP code can be used to define application context for a debugging session and also to extend the debugger by defining and **register** PHP functions as new commands.\n\nAlso note that executing a **clear** command will cause the current **phpdbginit** to be reparsed / reloaded.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"syntax\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\nCommands start with a keyword, and some (**break**, **info**, **set**, **print** and **list**) may include a subcommand keyword.  All keywords are lower case but also have a single letter alias that may be used as an alternative to typing in thekeyword in full.  Note some aliases are uppercase, and that keywords cannot be abbreviated other than by substitution by the alias.\n\nSome commands take an argument.  Arguments are typed according to their format:\n     *  **omitted**\n     *  **address**      **0x** followed by a hex string\n     *  **number**       an optionally signed number\n     *  **method**       a valid **Class::methodName** expression\n     *  **func#op**      a valid **Function name** follow by # and an integer\n     *  **method#op**    a valid **Class::methodName** follow by # and an integer\n     *  **string**       a general string\n     *  **function**     a valid **Function name**\n     *  **file:line**    a valid **filename** follow by : and an integer\n\nIn some cases the type of the argument enables the second keyword to be omitted.\n\nType **help** for an overview of all commands and type **help <command>** to get detailed help on any specific command.\n\n**Valid Examples**\n\n     $P quit\n     $P q\n     Quit the debugger\n\n     $P ev $total[2]\n     Evaluate and print the variable $total[2] in the current stack frame\n    \n     $P break 200\n     $P b my_source.php:200\n     Break at line 200 in the current source and in file **my_source.php**. \n\n     $P b @ ClassX::get_args if $arg[0] == \"fred\"\n     $P b ~ 3\n     Break at ClassX::get_args() if $arg[0] == \"fred\" and delete breakpoint 3\n\n**Examples of invalid commands**\n     $P #This is a comment\n     Comments introduced by the **#** character are only allowed in **phpdbginit** script files.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"aliases!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\nNote that aliases can be used for either command or sub-command keywords or both, so **info b** is a synonym for **info break** and **l func** for **list func**, etc.\n\nNote that help will also accept any alias as a parameter and provide help on that command, for example **h p** will provide help on the print command.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"duplicate!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"\nParameter is not unique. For detailed help select help on one of the above commands.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"back\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Provide a formatted backtrace using the standard debug_backtrace() functionality.  An optional unsigned integer argument specifying the maximum number of frames to be traced; if omitted then a complete backtrace is given.\n\n**Examples**\n\n    $P back 5\n    $P t \n \nA backtrace can be executed at any time during execution.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"break\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Breakpoints can be set at a range of targets within the execution environment.  Execution will be paused if the program flow hits a breakpoint.  The break target can be one of the following types:\n\n  **Target**   **Alias** **Purpose**\n  **at**       **@**     specify breakpoint by location and condition\n  **del**      **~**     delete breakpoint by breakpoint identifier number\n\n**Break at** takes two arguments. The first is any valid target. The second is a valid PHP expression which will trigger the break in execution, if evaluated as true in a boolean context at the specified target.\n\nNote that breakpoints can also be disabled and re-enabled by the **set break** command.\n\n**Examples**\n\n    $P break test.php:100\n    $P b test.php:100\n    Break execution at line 100 of test.php\n\n    $P break 200\n    $P b 200\n    Break execution at line 200 of the currently PHP script file\n\n    $P break \\\\mynamespace\\\\my_function\n    $P b \\\\mynamespace\\\\my_function\n    Break execution on entry to \\\\mynamespace\\\\my_function\n\n    $P break classX::method\n    $P b classX::method\n    Break execution on entry to classX::method\n\n    $P break 0x7ff68f570e08\n    $P b 0x7ff68f570e08\n    Break at the opline at the address 0x7ff68f570e08\n\n    $P break my_function#14\n    $P b my_function#14\n    Break at the opline #14 of the function my_function\n\n    $P break \\\\my\\\\class::method#2\n    $P b \\\\my\\\\class::method#2\n    Break at the opline #2 of the method \\\\my\\\\class::method\n\n    $P break test.php:#3\n    $P b test.php:#3\n    Break at opline #3 in test.php\n\n    $P break if $cnt > 10\n    $P b if $cnt > 10\n    Break when the condition ($cnt > 10) evaluates to true\n\n    $P break at phpdbg::isGreat if $opt == 'S'\n    $P break @ phpdbg::isGreat if $opt == 'S'\n    Break at any opcode in phpdbg::isGreat when the condition ($opt == 'S') is true\n\n    $P break at test.php:20 if !isset($x)\n    Break at every opcode on line 20 of test.php when the condition evaluates to true\n\n    $P break ZEND_ADD\n    $P b ZEND_ADD\n    Break on any occurrence of the opcode ZEND_ADD\n\n    $P break del 2\n    $P b ~ 2\n    Remove breakpoint 2\n\nNote: Conditional breaks are costly in terms of runtime overhead. Use them only when required as they significantly slow execution.\n\nNote: An address is only valid for the current compilation.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"clean\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Classes, constants or functions can only be declared once in PHP.  You may experience errors during a debug session if you attempt to recompile a PHP source.  The clean command clears the Zend runtime tables which holds the sets of compiled classes, constants and functions, releasing any associated storage back into the storage pool.  This enables recompilation to take place.\n\nNote that you cannot selectively trim any of these resource pools. You can only do a complete clean.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"clear\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Clearing breakpoints means you can once again run code without interruption.\n\nNote: use break delete N to clear a specific breakpoint.\n\nNote: if all breakpoints are cleared, then the PHP script will run until normal completion.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"ev\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **ev** command takes a string expression which it evaluates and then displays. It evaluates in the context of the lowest (that is the executing) frame, unless this has first been explicitly changed by issuing a **frame** command. \n\n**Examples**\n\n    $P ev $variable\n    Will print_r($variable) on the console, if it is defined\n\n    $P ev $variable = \"Hello phpdbg :)\"\n    Will set $variable in the current scope\n\nNote that **ev** allows any valid PHP expression including assignments, function calls and other write statements.  This enables you to change the environment during execution, so care is needed here.  You can even call PHP functions which have breakpoints defined. \n\nNote: **ev** will always show the result, so do not prefix the code with **return**\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"exec\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **exec** command sets the execution context, that is the script to be executed.  The execution context must be defined either by executing the **exec** command or by using the **-e** command line option.\n\nNote that the **exec** command also can be used to replace a previously defined execution context.\n\n**Examples**\n\n    $P exec /tmp/script.php\n    $P e /tmp/script.php\n    Set the execution context to **/tmp/script.php**\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"stdin\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **stdin** command takes a string serving as delimiter. It will then read all the input from stdin until encountering the given delimiter on a standalone line. It can also be passed at startup using the **-s=** command line option (the delimiter then is optional if **-rr** is also passed - in that case it will just read until EOF).\nThis input will be then compiled as PHP code and set as execution context.\n\n**Example**\n\n    $P stdin foo\n    <?php\n    echo \"Hello, world!\\n\";\n    foo\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"finish\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **finish** command causes control to be passed back to the vm, continuing execution.  Any breakpoints that are encountered within the current stack frame will be skipped.  Execution will then continue until the next breakpoint after leaving the stack frame or until completion of the script\n\nNote when **step**ping is enabled, any opcode steps within the current stack frame are also skipped. \n\nNote **finish** will trigger a \"not executing\" error if not executing.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"frame\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **frame** takes an optional integer argument. If omitted, then the current frame is displayed. If specified, then the current scope is set to the corresponding frame listed in a **back** trace. This can be used to allowing access to the variables in a higher stack frame than that currently being executed.\n\n**Examples**\n\n    $P frame 2\n    $P ev $count\n    Go to frame 2 and print out variable **$count** in that frame\n\nNote that this frame scope is discarded when execution continues, with the execution frame then reset to the lowest executing frame.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"generator\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **generator** command takes an optional integer argument. If omitted, then a list of the currently active generators is displayed. If specified then the current scope is set to the frame of the generator with the corresponding object handle. This can be used to inspect any generators not in the current **back** trace.\n\n**Examples**\n\n    $P generator\n    List of generators, with the #id being the object handle, e.g.:\n    #3: my_generator(argument=\"value\") at test.php:5\n    $P g 3\n    $P ev $i\n    Go to frame of generator with object handle 3 and print out variable **$i** in that frame\n\nNote that this frame scope is discarded when execution continues, with the execution frame then reset to the lowest executing frame.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"info\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"**info** commands provide quick access to various types of information about the PHP environment\nBy default general information about environment and PHP build is shown.\nSpecific info commands are show below:\n\n  **Target**   **Alias**  **Purpose**\n  **break**      **b**      show current breakpoints\n  **files**      **F**      show included files\n  **classes**    **c**      show loaded classes\n  **funcs**      **f**      show loaded functions\n  **error**      **e**      show last error\n  **constants**  **d**      show user-defined constants\n  **vars**       **v**      show active variables\n  **globals**    **g**      show superglobal variables\n  **literal**    **l**      show active literal constants\n  **memory**     **m**      show memory manager stats\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"leave\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **leave** command causes control to be passed back to the vm, continuing execution.  Any breakpoints that are encountered within the current stack frame will be skipped.  In effect a temporary breakpoint is associated with any return opcode, so that a break in execution occurs before leaving the current stack frame. This allows inspection / modification of any frame variables including the return value before it is returned\n\n**Examples**\n\n    $P leave\n    $P L\n\nNote when **step**ping is enabled, any opcode steps within the current stack frame are also skipped. \n\nNote **leave** will trigger a \"not executing\" error if not executing.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"list\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The list command displays source code for the given argument.  The target type is specified by a second subcommand keyword:\n\n  **Type**     **Alias**  **Purpose**\n  **lines**    **l**      List N lines from the current execution point\n  **func**     **f**      List the complete source for a specified function\n  **method**   **m**      List the complete source for a specified class::method\n  **class**    **c**      List the complete source for a specified class\n\nNote that the context of **lines**, **func** and **method** can be determined by parsing the argument, so these subcommands are optional.  However, you must specify the **class** keyword to list off a class.\n\n**Examples**\n\n    $P list 2\n    $P l l 2\n    List the next 2 lines from the current file\n\n    $P list my_function\n    $P l f my_function\n    List the source of the function **my_function**\n\n    $P list func .mine\n    $P l f .mine\n    List the source of the method **mine** from the active class in scope\n\n    $P list m my::method\n    $P l my::method\n    List the source of **my::method**\n\n    $P list c myClass\n    $P l c myClass\n    List the source of **myClass**\n\nNote that functions and classes can only be listed if the corresponding classes and functions table in the Zend executor has a corresponding entry.  You can use the compile command to populate these tables for a given execution context.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"continue\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Continue with execution after hitting a break or watchpoint\n\n**Examples**\n\n    $P continue\n    $P c\n    Continue executing until the next break or watchpoint\n\nNote **continue** will trigger a \"not running\" error if not executing.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"print\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"By default, print will show the opcodes of the current execution context.\nOther printing commands give access to instruction information.\nSpecific printers loaded are show below:\n\n  **Type**    **Alias**  **Purpose**\n  **exec**    **e**      print out the instructions in the execution context\n  **opline**  **o**      print out the instruction in the current opline\n  **class**   **c**      print out the instructions in the specified class\n  **method**  **m**      print out the instructions in the specified method\n  **func**    **f**      print out the instructions in the specified function\n  **stack**   **s**      print out the instructions in the current stack\n\nIn case passed argument does not match a specific printing command, it will treat it as function or method name and print its opcodes\n\n**Examples**\n\n    $P print class \\\\my\\\\class\n    $P p c \\\\my\\\\class\n    Print the instructions for the methods in \\\\my\\\\class\n\n    $P print method \\\\my\\\\class::method\n    $P p m \\\\my\\\\class::method\n    Print the instructions for \\\\my\\\\class::method\n\n    $P print func .getSomething\n    $P p f .getSomething\n    Print the instructions for ::getSomething in the active scope\n\n    $P print func my_function\n    $P p f my_function\n    Print the instructions for the global function my_function\n\n    $P print opline\n    $P p o\n    Print the instruction for the current opline\n\n    $P print exec\n    $P p e\n    Print the instructions for the execution context\n\n    $P print stack\n    $P p s\n    Print the instructions for the current stack\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"register\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Register any global function for use as a command in phpdbg console\n\n**Examples**\n\n    $P register scandir\n    $P R scandir\n    Will register the scandir function for use in phpdbg\n\nNote: arguments passed as strings, return (if present) print_r'd on console\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"run\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Enter the vm, starting execution. Execution will then continue until the next breakpoint or completion of the script. Add parameters you want to use as $argv. Add a trailing **< filename** for reading STDIN from a file.\n\n**Examples**\n\n    $P run\n    $P r\n    Will cause execution of the context, if it is set\n\n    $P r test < foo.txt\n    Will execute with $argv[1] == \"test\" and read from the foo.txt file for STDIN\n\nNote that the execution context must be set. If not previously compiled, then the script will be compiled before execution.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"set\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **set** command is used to configure how phpdbg looks and behaves.  Specific set commands are as follows:\n\n   **Type**    **Alias**    **Purpose**\n   **prompt**     **p**     set the prompt\n   **color**      **c**     set color  <element> <color>\n   **colors**     **C**     set colors [<on|off>]\n   **break**      **b**     set break **id** <on|off>\n   **breaks**     **B**     set breaks [<on|off>]\n   **quiet**      **q**     set quiet [<on|off>]\n   **stepping**   **s**     set stepping [<opcode|line>]\n   **refcount**   **r**     set refcount [<on|off>] \n\nValid colors are **none**, **white**, **red**, **green**, **yellow**, **blue**, **purple**, **cyan** and **black**.  All colours except **none** can be followed by an optional **-bold** or **-underline** qualifier.\n\nColor elements can be one of **prompt**, **notice**, or **error**.\n\n**Examples**\n\n     $P S C on\n     Set colors on\n\n     $P set p >\n     $P set color prompt white-bold\n     Set the prompt to a bold >\n\n     $P S c error red-bold\n     Use red bold for errors\n\n     $P S refcount on\n     Enable refcount display when hitting watchpoints\n\n     $P S b 4 off\n     Temporarily disable breakpoint 4.  This can be subsequently re-enabled by a **S b 4 on**.\n\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"sh\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Direct access to shell commands saves having to switch windows/consoles\n\n**Examples**\n\n    $P sh ls /usr/src/php-src\n    Will execute ls /usr/src/php-src, displaying the output in the console\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"source\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Sourcing a **phpdbginit** script during your debugging session might save some time.\n\n**Examples**\n\n    $P source /my/init\n    $P < /my/init\n    Will execute the phpdbginit file at /my/init\n\n\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"export\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Exporting breakpoints allows you to share, and or save your current debugging session\n\n**Examples**\n\n    $P export /my/exports\n    $P > /my/exports\n    Will export all breakpoints to /my/exports\n\n\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"step\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Execute opcodes until next line\n\n**Examples**\n\n    $P s\n    Will continue and break again in the next encountered line\n\n\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"next\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **next** command causes control to be passed back to the vm, continuing execution. Any breakpoints that are encountered before the next source line will be skipped. Execution willbe stopped when that line is left.\n\nNote when **step**ping is enabled, any opcode steps within the current line are also skipped. \n\nNote that if the next line is **not** executed then **all** subsequent breakpoints will be skipped. \n\nNote **next** will trigger a \"not executing\" error if not executing.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"until\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"The **until** command causes control to be passed back to the vm, continuing execution. Any breakpoints that are encountered before the next source line will be skipped. Execution will then continue until the next breakpoint or completion of the script\n\nNote when **step**ping is enabled, any opcode steps within the current line are also skipped. \n\nNote that if the next line is **not** executed then **all** subsequent breakpoints will be skipped. \n\nNote **until** will trigger a \"not executing\" error if not executing.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: b"watch\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: b"Sets watchpoints on variables as long as they are defined\nPassing no parameter to **watch**, lists all actually active watchpoints\n\n**Format for $variable**\n\n   **$var**      Variable $var\n   **$var[]**    All array elements of $var\n   **$var->**    All properties of $var\n   **$var->a**   Property $var->a\n   **$var[b]**   Array element with key b in array $var\n\nSubcommands of **watch**:\n\n   **Type**     **Alias**      **Purpose**\n   **array**       **a**       Sets watchpoint on array/object to observe if an entry is added or removed\n   **recursive**   **r**       Watches variable recursively and automatically adds watchpoints if some entry is added to an array/object\n   **delete**      **d**       Removes watchpoint\n\nNote when **recursive** watchpoints are removed, watchpoints on all the children are removed too\n\n**Examples**\n\n     $P watch\n     List currently active watchpoints\n\n     $P watch $array\n     $P w $array\n     Set watchpoint on $array\n\n     $P watch recursive $obj->\n     $P w r $obj->\n     Set recursive watchpoint on $obj->\n\n     $P watch delete $obj->a\n     $P w d $obj->a\n     Remove watchpoint $obj->a\n\nTechnical note: If using this feature with a debugger, you will get many segmentation faults, each time when a memory page containing a watched address is hit.\n                You then you can continue, phpdbg will remove the write protection, so that the program can continue.\n                If phpdbg could not handle that segfault, the same segfault is triggered again and this time phpdbg will abort.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    },
    _phpdbg_help_text_t {
        key: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        text: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    },
];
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
unsafe extern "C" fn run_static_initializers() {
    phpdbg_help_commands = [
        _phpdbg_command_t {
            name: b"aliases\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"show alias list\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 'a' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_help_aliases
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"options\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"command line options\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: None,
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"overview\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"help overview\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: None,
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"phpdbginit\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"phpdbginit file format\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: None,
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"syntax\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"syntax overview\0" as *const u8 as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: 0 as ::core::ffi::c_char,
            handler: None,
            subs: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
