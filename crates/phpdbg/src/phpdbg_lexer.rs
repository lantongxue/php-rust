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
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn _estrndup(
        s: *const ::core::ffi::c_char,
        length: size_t,
    ) -> *mut ::core::ffi::c_char;
    static mut phpdbg_globals: zend_phpdbg_globals;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_generator_node {
    pub parent: *mut zend_generator,
    pub children: uint32_t,
    pub child: C2RustUnnamed_28,
    pub ptr: C2RustUnnamed_27,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_27 {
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
pub union C2RustUnnamed_28 {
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
    pub file: C2RustUnnamed_30,
    pub method: C2RustUnnamed_29,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_29 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_30 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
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
    pub io: [C2RustUnnamed_32; 3],
    pub php_stdiop_write: Option<
        unsafe extern "C" fn(
            *mut php_stream,
            *const ::core::ffi::c_char,
            size_t,
        ) -> ssize_t,
    >,
    pub err_buf: C2RustUnnamed_31,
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
pub struct C2RustUnnamed_31 {
    pub active: bool,
    pub type_0: ::core::ffi::c_int,
    pub fd: ::core::ffi::c_int,
    pub msg: *mut ::core::ffi::c_char,
    pub msglen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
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
    pub backup: C2RustUnnamed_33,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub zv: zval,
    pub ref_0: zend_refcounted,
    pub ht: HashTable,
}
pub type phpdbg_watchpoint_t = _phpdbg_watchpoint_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_watchpoint_t {
    pub addr: C2RustUnnamed_35,
    pub size: size_t,
    pub type_0: phpdbg_watchtype,
    pub ref_0: *mut zend_refcounted,
    pub elements: HashTable,
    pub coll: *mut phpdbg_watch_collision,
    pub backup: C2RustUnnamed_34,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_34 {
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
pub union C2RustUnnamed_35 {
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
pub const T_SHELL: phpdbg_tokentype = 260;
pub const T_EVAL: phpdbg_tokentype = 258;
pub const T_RUN: phpdbg_tokentype = 259;
pub const T_SEPARATOR: phpdbg_tokentype = 268;
pub const T_INPUT: phpdbg_tokentype = 275;
pub const T_REQ_ID: phpdbg_tokentype = 277;
pub const T_OPCODE: phpdbg_tokentype = 273;
pub const T_PROTO: phpdbg_tokentype = 269;
pub const T_TRUTHY: phpdbg_tokentype = 262;
pub const T_FALSY: phpdbg_tokentype = 263;
pub const T_IF: phpdbg_tokentype = 261;
pub const T_ADDR: phpdbg_tokentype = 272;
pub const T_DCOLON: phpdbg_tokentype = 266;
pub const T_COLON: phpdbg_tokentype = 265;
pub const T_POUND: phpdbg_tokentype = 267;
pub const T_DIGITS: phpdbg_tokentype = 270;
pub const T_ID: phpdbg_tokentype = 274;
pub type phpdbg_tokentype = ::core::ffi::c_int;
pub const T_UNEXPECTED: phpdbg_tokentype = 276;
pub const T_LITERAL: phpdbg_tokentype = 271;
pub const T_STRING: phpdbg_tokentype = 264;
pub const PHPDBG_UNDEF: phpdbg_tokentype = 257;
pub const PHPDBG_error: phpdbg_tokentype = 256;
pub const END: phpdbg_tokentype = 0;
pub const PHPDBG_EMPTY: phpdbg_tokentype = -2;
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_init_lexer(
    mut stack: *mut phpdbg_param_t,
    mut input: *mut ::core::ffi::c_char,
) {
    phpdbg_globals.parser_stack = stack;
    phpdbg_globals.lexer.state = 3 as ::core::ffi::c_int;
    phpdbg_globals.lexer.cursor = input as *mut ::core::ffi::c_uchar;
    phpdbg_globals.lexer.text = phpdbg_globals.lexer.cursor;
    phpdbg_globals.lexer.len = strlen(input) as ::core::ffi::c_uint;
}
unsafe extern "C" fn unescape_string(
    mut s: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    match *s as ::core::ffi::c_int {
        39 | 34 => {
            let mut start: ::core::ffi::c_char = *s;
            let mut off: size_t = 1 as size_t;
            loop {
                if *s.offset(off as isize) as ::core::ffi::c_int == '\\' as i32 {
                    off = off.wrapping_add(1);
                }
                *s = *s.offset(off as isize);
                s = s.offset(1);
                if !(*s.offset(off as isize) as ::core::ffi::c_int
                    != start as ::core::ffi::c_int)
                {
                    break;
                }
            }
            return off.wrapping_add(1 as size_t) as ::core::ffi::c_int;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_lex(
    mut yylval: *mut phpdbg_param_t,
) -> ::core::ffi::c_int {
    let mut yych: ::core::ffi::c_uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0;
    static mut yybm_NORMAL: [::core::ffi::c_uchar; 512] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        127 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        254 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        190 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    static mut yybm_PRE_RAW: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    static mut yybm_RAW: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        148 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        162 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        247 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    static mut yybm_INITIAL: [::core::ffi::c_uchar; 256] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        128 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ];
    let mut current_block: u64;
    '_restart: loop {
        phpdbg_globals.lexer.text = phpdbg_globals.lexer.cursor;
        yych = 0;
        yyaccept = 0 as ::core::ffi::c_uint;
        if phpdbg_globals.lexer.state < 2 as ::core::ffi::c_int {
            if phpdbg_globals.lexer.state < 1 as ::core::ffi::c_int {
                yych = *phpdbg_globals.lexer.cursor;
                if yybm_NORMAL[(256 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0
                {
                    loop {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        yych = *phpdbg_globals.lexer.cursor;
                        if !(yybm_NORMAL[(256 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int != 0)
                        {
                            break;
                        }
                    }
                    phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                        .wrapping_sub(
                            phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                as size_t,
                        ) as ::core::ffi::c_uint;
                } else {
                    match yych as ::core::ffi::c_int {
                        0 | 9 | 10 => {
                            current_block = 11459959175219260272;
                            break;
                        }
                        34 => {
                            current_block = 1623252117315916725;
                            break;
                        }
                        35 => {
                            current_block = 9705665520141849625;
                            break;
                        }
                        39 => {
                            current_block = 2362946907345824597;
                            break;
                        }
                        45 => {
                            current_block = 6950488995570599823;
                            break;
                        }
                        46 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                            current_block = 12065775993741208975;
                            break;
                        }
                        48 => {
                            current_block = 7034501744547627146;
                            break;
                        }
                        58 => {
                            current_block = 4459663504651627985;
                            break;
                        }
                        68 | 100 => {
                            current_block = 10253503901371725554;
                            break;
                        }
                        69 | 101 => {
                            current_block = 14841185953239992141;
                            break;
                        }
                        70 | 102 => {
                            current_block = 10517665100358322178;
                            break;
                        }
                        73 | 105 => {
                            current_block = 10996290961880923853;
                            break;
                        }
                        78 | 110 => {
                            current_block = 3414715837273685534;
                            break;
                        }
                        79 | 111 => {
                            current_block = 14187386403465544025;
                            break;
                        }
                        84 | 116 => {
                            current_block = 2744454245025356400;
                            break;
                        }
                        89 | 121 => {
                            current_block = 5638484086777907119;
                            break;
                        }
                        90 => {
                            current_block = 16490726044247847113;
                            break;
                        }
                        122 => {
                            current_block = 11611889268825773381;
                            break;
                        }
                        _ => {
                            current_block = 18153031941552419006;
                            break;
                        }
                    }
                }
            } else {
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int <= '\r' as i32 {
                    if yych as ::core::ffi::c_int == '\t' as i32 {
                        current_block = 12753269347032833359;
                    } else if yych as ::core::ffi::c_int >= '\r' as i32 {
                        current_block = 12753269347032833359;
                    } else {
                        current_block = 9162433269210840852;
                    }
                    match current_block {
                        9162433269210840852 => {}
                        _ => {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yybm_PRE_RAW[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 64 as ::core::ffi::c_int != 0
                            {
                                current_block = 14951089859709286127;
                            } else {
                                current_block = 11387095715071311438;
                            }
                        }
                    }
                } else if yych as ::core::ffi::c_int <= ' ' as i32 {
                    if yych as ::core::ffi::c_int >= ' ' as i32 {
                        current_block = 14951089859709286127;
                    } else {
                        current_block = 9162433269210840852;
                    }
                } else if yych as ::core::ffi::c_int == '-' as i32 {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int != 'r' as i32 {
                        current_block = 11387095715071311438;
                    } else {
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yybm_PRE_RAW[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0
                            {
                                current_block = 17095102140889552316;
                                break '_restart;
                            }
                            if yych as ::core::ffi::c_int <= '\r' as i32 {
                                if yych as ::core::ffi::c_int == '\t' as i32 {
                                    continue;
                                }
                                if !(yych as ::core::ffi::c_int >= '\r' as i32) {
                                    current_block = 5959346631184548228;
                                    break;
                                }
                            } else if yych as ::core::ffi::c_int <= ' ' as i32 {
                                if !(yych as ::core::ffi::c_int >= ' ' as i32) {
                                    current_block = 5959346631184548228;
                                    break;
                                }
                            } else if yych as ::core::ffi::c_int == '-' as i32 {
                                current_block = 4550729491376650574;
                                break;
                            } else {
                                current_block = 5959346631184548228;
                                break;
                            }
                        }
                        match current_block {
                            4550729491376650574 => {
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                yych = *phpdbg_globals.lexer.cursor;
                                if yybm_PRE_RAW[(0 as ::core::ffi::c_int
                                    + yych as ::core::ffi::c_int) as usize]
                                    as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0
                                {
                                    current_block = 17095102140889552316;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.marker;
                        current_block = 11387095715071311438;
                    }
                } else {
                    current_block = 9162433269210840852;
                }
                match current_block {
                    14951089859709286127 => {
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if !(yybm_PRE_RAW[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 64 as ::core::ffi::c_int != 0)
                            {
                                break;
                            }
                        }
                        phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor
                            as size_t)
                            .wrapping_sub(
                                phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                    as size_t,
                            ) as ::core::ffi::c_uint;
                        continue;
                    }
                    9162433269210840852 => {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                    }
                    _ => {}
                }
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                phpdbg_globals.lexer.state = 2 as ::core::ffi::c_int;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.text;
            }
        } else if phpdbg_globals.lexer.state < 3 as ::core::ffi::c_int {
            yych = *phpdbg_globals.lexer.cursor;
            if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
            {
                current_block = 5651979207235220215;
                break;
            } else {
                current_block = 10494490446666710267;
                break;
            }
        } else {
            yych = *phpdbg_globals.lexer.cursor;
            if yych as ::core::ffi::c_int <= 'E' as i32 {
                if yych as ::core::ffi::c_int <= '\r' as i32 {
                    if yych as ::core::ffi::c_int == '\t' as i32 {
                        current_block = 17112248999824217500;
                    } else if yych as ::core::ffi::c_int >= '\r' as i32 {
                        current_block = 17112248999824217500;
                    } else {
                        current_block = 12270263176665891406;
                    }
                    match current_block {
                        12270263176665891406 => {}
                        _ => {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yybm_INITIAL[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0
                            {
                                current_block = 13213259555353584085;
                            } else {
                                current_block = 10375649909161560385;
                            }
                        }
                    }
                } else if yych as ::core::ffi::c_int == ' ' as i32 {
                    current_block = 13213259555353584085;
                } else if yych as ::core::ffi::c_int >= 'E' as i32 {
                    current_block = 17698775647407170462;
                } else {
                    current_block = 12270263176665891406;
                }
                match current_block {
                    12270263176665891406 => {}
                    10375649909161560385 => {}
                    17698775647407170462 => {}
                    _ => {
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if !(yybm_INITIAL[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0)
                            {
                                break;
                            }
                        }
                        phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor
                            as size_t)
                            .wrapping_sub(
                                phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                    as size_t,
                            ) as ::core::ffi::c_uint;
                        continue;
                    }
                }
            } else {
                if yych as ::core::ffi::c_int <= 'd' as i32 {
                    if yych as ::core::ffi::c_int <= 'Q' as i32 {
                        current_block = 12270263176665891406;
                    } else if yych as ::core::ffi::c_int <= 'R' as i32 {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                        yych = *phpdbg_globals.lexer.marker;
                        if yych as ::core::ffi::c_int == 'U' as i32 {
                            current_block = 6349786747810493944;
                        } else if yych as ::core::ffi::c_int == 'u' as i32 {
                            current_block = 6349786747810493944;
                        } else {
                            current_block = 10375649909161560385;
                        }
                    } else if yych as ::core::ffi::c_int <= 'S' as i32 {
                        current_block = 9472365110474305253;
                    } else {
                        current_block = 12270263176665891406;
                    }
                } else if yych as ::core::ffi::c_int <= 'q' as i32 {
                    if yych as ::core::ffi::c_int <= 'e' as i32 {
                        current_block = 17698775647407170462;
                    } else {
                        current_block = 12270263176665891406;
                    }
                } else if yych as ::core::ffi::c_int <= 'r' as i32 {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                        if yych as ::core::ffi::c_int <= '\t' as i32 {
                            if !(yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int)
                            {
                                current_block = 4922421269171521704;
                                break;
                            }
                        } else if yych as ::core::ffi::c_int == '\r' as i32 {
                            current_block = 4922421269171521704;
                            break;
                        }
                        current_block = 10375649909161560385;
                    } else if yych as ::core::ffi::c_int <= 'U' as i32 {
                        if yych as ::core::ffi::c_int <= ' ' as i32 {
                            current_block = 4922421269171521704;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= 'T' as i32 {
                            current_block = 10375649909161560385;
                        } else {
                            current_block = 6349786747810493944;
                        }
                    } else if yych as ::core::ffi::c_int == 'u' as i32 {
                        current_block = 6349786747810493944;
                    } else {
                        current_block = 10375649909161560385;
                    }
                } else if yych as ::core::ffi::c_int <= 's' as i32 {
                    current_block = 9472365110474305253;
                } else {
                    current_block = 12270263176665891406;
                }
                match current_block {
                    17698775647407170462 => {}
                    12270263176665891406 => {}
                    10375649909161560385 => {}
                    _ => {
                        match current_block {
                            6349786747810493944 => {
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                yych = *phpdbg_globals.lexer.cursor;
                                if yych as ::core::ffi::c_int == 'N' as i32 {
                                    current_block = 11802947412591999630;
                                } else if yych as ::core::ffi::c_int == 'n' as i32 {
                                    current_block = 11802947412591999630;
                                } else {
                                    current_block = 7376108633251332364;
                                }
                                match current_block {
                                    7376108633251332364 => {}
                                    _ => {
                                        phpdbg_globals.lexer.cursor = phpdbg_globals
                                            .lexer
                                            .cursor
                                            .offset(1);
                                        yych = *phpdbg_globals.lexer.cursor;
                                        if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                            if yych as ::core::ffi::c_int == '\t' as i32 {
                                                current_block = 4922421269171521704;
                                                break;
                                            }
                                        } else {
                                            if yych as ::core::ffi::c_int <= '\r' as i32 {
                                                current_block = 4922421269171521704;
                                                break;
                                            }
                                            if yych as ::core::ffi::c_int == ' ' as i32 {
                                                current_block = 4922421269171521704;
                                                break;
                                            }
                                        }
                                        current_block = 7376108633251332364;
                                    }
                                }
                            }
                            _ => {
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                yych = *phpdbg_globals.lexer.marker;
                                if yych as ::core::ffi::c_int == 'H' as i32 {
                                    current_block = 6943165809417450316;
                                } else if yych as ::core::ffi::c_int == 'h' as i32 {
                                    current_block = 6943165809417450316;
                                } else {
                                    current_block = 10375649909161560385;
                                }
                                match current_block {
                                    10375649909161560385 => {}
                                    _ => {
                                        phpdbg_globals.lexer.cursor = phpdbg_globals
                                            .lexer
                                            .cursor
                                            .offset(1);
                                        yych = *phpdbg_globals.lexer.cursor;
                                        if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                            if yych as ::core::ffi::c_int == '\t' as i32 {
                                                current_block = 9611649661950925259;
                                                break;
                                            }
                                        } else {
                                            if yych as ::core::ffi::c_int <= '\r' as i32 {
                                                current_block = 9611649661950925259;
                                                break;
                                            }
                                            if yych as ::core::ffi::c_int == ' ' as i32 {
                                                current_block = 9611649661950925259;
                                                break;
                                            }
                                        }
                                        current_block = 7376108633251332364;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            match current_block {
                17698775647407170462 => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'V' as i32 {
                        current_block = 8933601228169945053;
                    } else if yych as ::core::ffi::c_int == 'v' as i32 {
                        current_block = 8933601228169945053;
                    } else {
                        current_block = 10375649909161560385;
                    }
                    match current_block {
                        10375649909161560385 => {}
                        _ => {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                if yych as ::core::ffi::c_int == '\t' as i32 {
                                    current_block = 6586222955821935451;
                                    break;
                                }
                            } else {
                                if yych as ::core::ffi::c_int <= '\r' as i32 {
                                    current_block = 6586222955821935451;
                                    break;
                                }
                                if yych as ::core::ffi::c_int == ' ' as i32 {
                                    current_block = 6586222955821935451;
                                    break;
                                }
                            }
                            current_block = 7376108633251332364;
                        }
                    }
                }
                12270263176665891406 => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    current_block = 10375649909161560385;
                }
                _ => {}
            }
            match current_block {
                7376108633251332364 => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.marker;
                }
                _ => {}
            }
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            phpdbg_globals.lexer.state = 0 as ::core::ffi::c_int;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.text;
        }
    }
    match current_block {
        9611649661950925259 => {
            loop {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                    if !(yych as ::core::ffi::c_int == '\t' as i32) {
                        break;
                    }
                } else {
                    if yych as ::core::ffi::c_int <= '\r' as i32 {
                        continue;
                    }
                    if !(yych as ::core::ffi::c_int == ' ' as i32) {
                        break;
                    }
                }
            }
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            phpdbg_globals.lexer.state = 1 as ::core::ffi::c_int;
            (*yylval).type_0 = EMPTY_PARAM;
            (*yylval).addr = 0 as zend_ulong;
            (*yylval).num = 0 as zend_long;
            (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).file.line = 0 as zend_ulong;
            (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).len = 0 as size_t;
            (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
            (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
            return T_SHELL as ::core::ffi::c_int;
        }
        6586222955821935451 => {
            loop {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                    if !(yych as ::core::ffi::c_int == '\t' as i32) {
                        break;
                    }
                } else {
                    if yych as ::core::ffi::c_int <= '\r' as i32 {
                        continue;
                    }
                    if !(yych as ::core::ffi::c_int == ' ' as i32) {
                        break;
                    }
                }
            }
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            phpdbg_globals.lexer.state = 1 as ::core::ffi::c_int;
            (*yylval).type_0 = EMPTY_PARAM;
            (*yylval).addr = 0 as zend_ulong;
            (*yylval).num = 0 as zend_long;
            (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).file.line = 0 as zend_ulong;
            (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).len = 0 as size_t;
            (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
            (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
            return T_EVAL as ::core::ffi::c_int;
        }
        4922421269171521704 => {
            loop {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                    if !(yych as ::core::ffi::c_int == '\t' as i32) {
                        break;
                    }
                } else {
                    if yych as ::core::ffi::c_int <= '\r' as i32 {
                        continue;
                    }
                    if !(yych as ::core::ffi::c_int == ' ' as i32) {
                        break;
                    }
                }
            }
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            phpdbg_globals.lexer.state = 1 as ::core::ffi::c_int;
            (*yylval).type_0 = EMPTY_PARAM;
            (*yylval).addr = 0 as zend_ulong;
            (*yylval).num = 0 as zend_long;
            (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).file.line = 0 as zend_ulong;
            (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            (*yylval).len = 0 as size_t;
            (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
            (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
            return T_RUN as ::core::ffi::c_int;
        }
        10494490446666710267 => {
            if yych as ::core::ffi::c_int <= '\n' as i32 {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                return 0 as ::core::ffi::c_int;
            } else if yych as ::core::ffi::c_int <= '"' as i32 {
                current_block = 9772452440804935867;
            } else if yych as ::core::ffi::c_int <= '#' as i32 {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                phpdbg_globals.lexer.state = 3 as ::core::ffi::c_int;
                return T_SEPARATOR as ::core::ffi::c_int;
            } else if yych as ::core::ffi::c_int <= '\'' as i32 {
                current_block = 10509795499816262089;
            } else {
                current_block = 17301875942979641264;
            }
        }
        17095102140889552316 => {
            loop {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if !(yybm_PRE_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0)
                {
                    break;
                }
            }
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            let mut text_0: *mut ::core::ffi::c_char = (phpdbg_globals.lexer.text
                as *mut ::core::ffi::c_char)
                .offset(2 as ::core::ffi::c_int as isize);
            loop {
                text_0 = text_0.offset(1);
                if !((*text_0 as ::core::ffi::c_int) < '0' as i32) {
                    break;
                }
            }
            (*yylval).num = atoi(text_0) as zend_long;
            return T_REQ_ID as ::core::ffi::c_int;
        }
        10253503901371725554 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'I' as i32 {
                current_block = 645034895405708005;
            } else if yych as ::core::ffi::c_int == 'i' as i32 {
                current_block = 645034895405708005;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'S' as i32 {
                        current_block = 8084826727320315474;
                    } else if yych as ::core::ffi::c_int == 's' as i32 {
                        current_block = 8084826727320315474;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            yyaccept = 0 as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                            yych = *phpdbg_globals.lexer.marker;
                            if yych as ::core::ffi::c_int == 'A' as i32 {
                                current_block = 16212140949748728329;
                            } else if yych as ::core::ffi::c_int == 'a' as i32 {
                                current_block = 16212140949748728329;
                            } else {
                                current_block = 15597372965620363352;
                            }
                            match current_block {
                                15597372965620363352 => {}
                                _ => {
                                    yyaccept = 0 as ::core::ffi::c_uint;
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                    yych = *phpdbg_globals.lexer.marker;
                                    if yych as ::core::ffi::c_int == 'B' as i32 {
                                        current_block = 10568354111241927644;
                                    } else if yych as ::core::ffi::c_int == 'b' as i32 {
                                        current_block = 10568354111241927644;
                                    } else {
                                        current_block = 15597372965620363352;
                                    }
                                    match current_block {
                                        15597372965620363352 => {}
                                        _ => {
                                            yyaccept = 0 as ::core::ffi::c_uint;
                                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                                .lexer
                                                .cursor
                                                .offset(1);
                                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                            yych = *phpdbg_globals.lexer.marker;
                                            if yych as ::core::ffi::c_int == 'L' as i32 {
                                                current_block = 6275564102062984377;
                                            } else if yych as ::core::ffi::c_int == 'l' as i32 {
                                                current_block = 6275564102062984377;
                                            } else {
                                                current_block = 15597372965620363352;
                                            }
                                            match current_block {
                                                15597372965620363352 => {}
                                                _ => {
                                                    yyaccept = 0 as ::core::ffi::c_uint;
                                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                                        .lexer
                                                        .cursor
                                                        .offset(1);
                                                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                                    yych = *phpdbg_globals.lexer.marker;
                                                    if yych as ::core::ffi::c_int == 'E' as i32 {
                                                        current_block = 11580357488945038687;
                                                    } else if yych as ::core::ffi::c_int == 'e' as i32 {
                                                        current_block = 11580357488945038687;
                                                    } else {
                                                        current_block = 15597372965620363352;
                                                    }
                                                    match current_block {
                                                        15597372965620363352 => {}
                                                        _ => {
                                                            yyaccept = 0 as ::core::ffi::c_uint;
                                                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                                                .lexer
                                                                .cursor
                                                                .offset(1);
                                                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                                            yych = *phpdbg_globals.lexer.marker;
                                                            if yych as ::core::ffi::c_int == 'D' as i32 {
                                                                current_block = 8917342218618821523;
                                                            } else if yych as ::core::ffi::c_int == 'd' as i32 {
                                                                current_block = 8917342218618821523;
                                                            } else {
                                                                current_block = 15597372965620363352;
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
        14841185953239992141 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'N' as i32 {
                current_block = 8542748665062869145;
            } else if yych as ::core::ffi::c_int == 'n' as i32 {
                current_block = 8542748665062869145;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'A' as i32 {
                        current_block = 8195495264928745804;
                    } else if yych as ::core::ffi::c_int == 'a' as i32 {
                        current_block = 8195495264928745804;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            yyaccept = 0 as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                            yych = *phpdbg_globals.lexer.marker;
                            if yych as ::core::ffi::c_int == 'B' as i32 {
                                current_block = 737509761116885203;
                            } else if yych as ::core::ffi::c_int == 'b' as i32 {
                                current_block = 737509761116885203;
                            } else {
                                current_block = 15597372965620363352;
                            }
                            match current_block {
                                15597372965620363352 => {}
                                _ => {
                                    yyaccept = 0 as ::core::ffi::c_uint;
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                    yych = *phpdbg_globals.lexer.marker;
                                    if yych as ::core::ffi::c_int == 'L' as i32 {
                                        current_block = 6132968830968769653;
                                    } else if yych as ::core::ffi::c_int == 'l' as i32 {
                                        current_block = 6132968830968769653;
                                    } else {
                                        current_block = 15597372965620363352;
                                    }
                                    match current_block {
                                        15597372965620363352 => {}
                                        _ => {
                                            yyaccept = 0 as ::core::ffi::c_uint;
                                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                                .lexer
                                                .cursor
                                                .offset(1);
                                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                            yych = *phpdbg_globals.lexer.marker;
                                            if yych as ::core::ffi::c_int == 'E' as i32 {
                                                current_block = 8474695377215966988;
                                            } else if yych as ::core::ffi::c_int == 'e' as i32 {
                                                current_block = 8474695377215966988;
                                            } else {
                                                current_block = 15597372965620363352;
                                            }
                                            match current_block {
                                                15597372965620363352 => {}
                                                _ => {
                                                    yyaccept = 0 as ::core::ffi::c_uint;
                                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                                        .lexer
                                                        .cursor
                                                        .offset(1);
                                                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                                    yych = *phpdbg_globals.lexer.marker;
                                                    if yych as ::core::ffi::c_int == 'D' as i32 {
                                                        current_block = 10478647255069683367;
                                                    } else if yych as ::core::ffi::c_int == 'd' as i32 {
                                                        current_block = 10478647255069683367;
                                                    } else {
                                                        current_block = 15597372965620363352;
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
        10517665100358322178 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'A' as i32 {
                current_block = 4827958938735570823;
            } else if yych as ::core::ffi::c_int == 'a' as i32 {
                current_block = 4827958938735570823;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'L' as i32 {
                        current_block = 13671312823991402850;
                    } else if yych as ::core::ffi::c_int == 'l' as i32 {
                        current_block = 13671312823991402850;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            yyaccept = 0 as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                            yych = *phpdbg_globals.lexer.marker;
                            if yych as ::core::ffi::c_int == 'S' as i32 {
                                current_block = 7152189214196388529;
                            } else if yych as ::core::ffi::c_int == 's' as i32 {
                                current_block = 7152189214196388529;
                            } else {
                                current_block = 15597372965620363352;
                            }
                            match current_block {
                                15597372965620363352 => {}
                                _ => {
                                    yyaccept = 0 as ::core::ffi::c_uint;
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                    yych = *phpdbg_globals.lexer.marker;
                                    if yych as ::core::ffi::c_int == 'E' as i32 {
                                        current_block = 8917342218618821523;
                                    } else if yych as ::core::ffi::c_int == 'e' as i32 {
                                        current_block = 8917342218618821523;
                                    } else {
                                        current_block = 15597372965620363352;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        6950488995570599823 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                as usize] as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
            {
                current_block = 12065775993741208975;
            } else if yych as ::core::ffi::c_int == 'r' as i32 {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.marker;
                if yych as ::core::ffi::c_int <= ' ' as i32 {
                    if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                        if yych as ::core::ffi::c_int == '\t' as i32 {
                            current_block = 6721946588916655032;
                        } else {
                            current_block = 15597372965620363352;
                        }
                    } else if yych as ::core::ffi::c_int <= '\r' as i32 {
                        current_block = 6721946588916655032;
                    } else if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                        current_block = 15597372965620363352;
                    } else {
                        current_block = 6721946588916655032;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            loop {
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                yych = *phpdbg_globals.lexer.cursor;
                                if yych as ::core::ffi::c_int <= ' ' as i32 {
                                    if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                        if !(yych as ::core::ffi::c_int == '\t' as i32) {
                                            current_block = 15905385608785565022;
                                            break;
                                        }
                                    } else {
                                        if yych as ::core::ffi::c_int <= '\r' as i32 {
                                            continue;
                                        }
                                        if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int
                                        {
                                            current_block = 15905385608785565022;
                                            break;
                                        }
                                    }
                                } else if yych as ::core::ffi::c_int <= '.' as i32 {
                                    current_block = 2098166067884851927;
                                    break;
                                } else {
                                    current_block = 8229550803908011484;
                                    break;
                                }
                            }
                            match current_block {
                                15905385608785565022 => {}
                                _ => {
                                    match current_block {
                                        2098166067884851927 => {
                                            if yych as ::core::ffi::c_int <= ',' as i32 {
                                                current_block = 15905385608785565022;
                                            } else if yych as ::core::ffi::c_int <= '-' as i32 {
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                if yych as ::core::ffi::c_int == '.' as i32 {
                                                    current_block = 14910428593596980134;
                                                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    current_block = 15905385608785565022;
                                                } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                                    current_block = 15905385608785565022;
                                                } else {
                                                    current_block = 14910428593596980134;
                                                }
                                            } else {
                                                current_block = 14910428593596980134;
                                            }
                                        }
                                        _ => {
                                            if yych as ::core::ffi::c_int <= '/' as i32 {
                                                current_block = 15905385608785565022;
                                            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                                current_block = 14910428593596980134;
                                            } else {
                                                current_block = 15905385608785565022;
                                            }
                                        }
                                    }
                                    match current_block {
                                        15905385608785565022 => {}
                                        _ => {
                                            loop {
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                if yych as ::core::ffi::c_int == '.' as i32 {
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int <= '/' as i32 {
                                                    break;
                                                }
                                                if !(yych as ::core::ffi::c_int <= '9' as i32) {
                                                    break;
                                                }
                                            }
                                            current_block = 14227601527583608294;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    if yych as ::core::ffi::c_int <= '.' as i32 {
                        if yych as ::core::ffi::c_int <= ',' as i32 {
                            current_block = 15597372965620363352;
                        } else if yych as ::core::ffi::c_int <= '-' as i32 {
                            yyaccept = 0 as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                            yych = *phpdbg_globals.lexer.marker;
                            if yych as ::core::ffi::c_int == '.' as i32 {
                                current_block = 525314385345678618;
                            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 15597372965620363352;
                            } else if yych as ::core::ffi::c_int >= ':' as i32 {
                                current_block = 15597372965620363352;
                            } else {
                                current_block = 525314385345678618;
                            }
                        } else {
                            current_block = 525314385345678618;
                        }
                    } else if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 15597372965620363352;
                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                        current_block = 525314385345678618;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            loop {
                                yyaccept = 4 as ::core::ffi::c_uint;
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                yych = *phpdbg_globals.lexer.cursor;
                                if yych as ::core::ffi::c_int <= '"' as i32 {
                                    if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                        current_block = 4923917445496981135;
                                        break;
                                    } else {
                                        current_block = 3907157242508482772;
                                        break;
                                    }
                                } else if yych as ::core::ffi::c_int <= '-' as i32 {
                                    if yych as ::core::ffi::c_int <= '#' as i32 {
                                        current_block = 14227601527583608294;
                                        break;
                                    } else {
                                        current_block = 13640010392859817744;
                                        break;
                                    }
                                } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                    if !(yych as ::core::ffi::c_int <= '.' as i32) {
                                        current_block = 18153031941552419006;
                                        break;
                                    }
                                } else {
                                    if yych as ::core::ffi::c_int <= '9' as i32 {
                                        continue;
                                    }
                                    if yych as ::core::ffi::c_int <= ':' as i32 {
                                        current_block = 7539340762994337730;
                                        break;
                                    } else {
                                        current_block = 18153031941552419006;
                                        break;
                                    }
                                }
                            }
                            match current_block {
                                18153031941552419006 => {}
                                14227601527583608294 => {}
                                7539340762994337730 => {}
                                _ => {
                                    match current_block {
                                        13640010392859817744 => {
                                            if yych as ::core::ffi::c_int == '\'' as i32 {
                                                current_block = 6530401058219605690;
                                            } else {
                                                current_block = 18153031941552419006;
                                            }
                                        }
                                        4923917445496981135 => {
                                            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                                current_block = 14227601527583608294;
                                            } else if yych as ::core::ffi::c_int
                                                <= 0x8 as ::core::ffi::c_int
                                            {
                                                current_block = 18153031941552419006;
                                            } else if yych as ::core::ffi::c_int >= '\u{b}' as i32 {
                                                current_block = 18153031941552419006;
                                            } else {
                                                current_block = 14227601527583608294;
                                            }
                                        }
                                        _ => {
                                            if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int
                                            {
                                                if yych as ::core::ffi::c_int >= 0xe as ::core::ffi::c_int {
                                                    current_block = 18153031941552419006;
                                                } else {
                                                    current_block = 14227601527583608294;
                                                }
                                            } else if yych as ::core::ffi::c_int <= ' ' as i32 {
                                                current_block = 14227601527583608294;
                                            } else if yych as ::core::ffi::c_int <= '!' as i32 {
                                                current_block = 18153031941552419006;
                                            } else {
                                                current_block = 6530401058219605690;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 15597372965620363352;
            }
        }
        2362946907345824597 => {
            yyaccept = 1 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '\n' as i32 {
                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                    current_block = 7189308829251266000;
                } else if yych as ::core::ffi::c_int <= '\t' as i32 {
                    current_block = 8401395776411289795;
                } else {
                    current_block = 7189308829251266000;
                }
            } else if yych as ::core::ffi::c_int == '\'' as i32 {
                current_block = 6530401058219605690;
            } else {
                current_block = 8401395776411289795;
            }
            match current_block {
                7189308829251266000 => {}
                6530401058219605690 => {}
                _ => {
                    loop {
                        if !(yybm_NORMAL[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 16 as ::core::ffi::c_int != 0)
                        {
                            if yych as ::core::ffi::c_int <= '\n' as i32 {
                                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                    current_block = 15905385608785565022;
                                    break;
                                } else {
                                    current_block = 9977134618245315043;
                                    break;
                                }
                            } else {
                                if yych as ::core::ffi::c_int <= '#' as i32 {
                                    current_block = 12455146169486273713;
                                    break;
                                }
                                if yych as ::core::ffi::c_int <= '\'' as i32 {
                                    current_block = 2885348163762349817;
                                    break;
                                }
                                if yych as ::core::ffi::c_int <= ':' as i32 {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int == '/' as i32 {
                                        current_block = 3947454037804006806;
                                        break;
                                    } else {
                                        current_block = 5600328731811258759;
                                        break;
                                    }
                                } else {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int <= '"' as i32 {
                                        if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                            current_block = 11271090240167667812;
                                            break;
                                        } else {
                                            current_block = 10848699504537784535;
                                            break;
                                        }
                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                        if yych as ::core::ffi::c_int <= '#' as i32 {
                                            current_block = 15905385608785565022;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int == '\'' as i32) {
                                            current_block = 6530401058219605690;
                                            break;
                                        }
                                    } else {
                                        if yych as ::core::ffi::c_int <= ':' as i32 {
                                            current_block = 9488984262870295862;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int == '\\' as i32) {
                                            current_block = 6530401058219605690;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        yych = *phpdbg_globals.lexer.cursor;
                    }
                    match current_block {
                        9488984262870295862 => {}
                        2885348163762349817 => {}
                        15905385608785565022 => {}
                        6530401058219605690 => {}
                        _ => {
                            match current_block {
                                10848699504537784535 => {
                                    if yych as ::core::ffi::c_int <= '\r' as i32 {
                                        current_block = 15905385608785565022;
                                    } else if yych as ::core::ffi::c_int == ' ' as i32 {
                                        current_block = 15905385608785565022;
                                    } else {
                                        current_block = 6530401058219605690;
                                    }
                                }
                                11271090240167667812 => {
                                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                        current_block = 15905385608785565022;
                                    } else if yych as ::core::ffi::c_int
                                        <= 0x8 as ::core::ffi::c_int
                                    {
                                        current_block = 6530401058219605690;
                                    } else if yych as ::core::ffi::c_int <= '\n' as i32 {
                                        current_block = 15905385608785565022;
                                    } else {
                                        current_block = 6530401058219605690;
                                    }
                                }
                                3947454037804006806 => {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int == '/' as i32 {
                                        yyaccept = 6 as ::core::ffi::c_uint;
                                        phpdbg_globals.lexer.cursor = phpdbg_globals
                                            .lexer
                                            .cursor
                                            .offset(1);
                                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                        yych = *phpdbg_globals.lexer.marker;
                                        if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                            current_block = 14575203612169622940;
                                        } else if yych as ::core::ffi::c_int == '\n' as i32 {
                                            current_block = 14575203612169622940;
                                        } else {
                                            current_block = 5600328731811258759;
                                        }
                                    } else {
                                        current_block = 5600328731811258759;
                                    }
                                }
                                9977134618245315043 => {
                                    if yych as ::core::ffi::c_int >= '\n' as i32 {
                                        current_block = 15905385608785565022;
                                    } else {
                                        current_block = 12455146169486273713;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                15905385608785565022 => {}
                                6530401058219605690 => {}
                                14575203612169622940 => {}
                                _ => {
                                    loop {
                                        match current_block {
                                            12455146169486273713 => {
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                current_block = 5600328731811258759;
                                            }
                                            _ => {
                                                if yybm_NORMAL[(0 as ::core::ffi::c_int
                                                    + yych as ::core::ffi::c_int) as usize]
                                                    as ::core::ffi::c_int & 32 as ::core::ffi::c_int != 0
                                                {
                                                    current_block = 12455146169486273713;
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int <= '\n' as i32 {
                                                    current_block = 15905385608785565022;
                                                    break;
                                                }
                                                if yych as ::core::ffi::c_int <= '\'' as i32 {
                                                    current_block = 7381833562023054431;
                                                    break;
                                                }
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                if yych as ::core::ffi::c_int == '\'' as i32 {
                                                    current_block = 12455146169486273713;
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int == '\\' as i32 {
                                                    current_block = 12455146169486273713;
                                                } else {
                                                    current_block = 15905385608785565022;
                                                    break;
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
        1623252117315916725 => {
            yyaccept = 1 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '\n' as i32 {
                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                    current_block = 7189308829251266000;
                } else if yych as ::core::ffi::c_int <= '\t' as i32 {
                    current_block = 16988252441985098516;
                } else {
                    current_block = 7189308829251266000;
                }
            } else if yych as ::core::ffi::c_int == '"' as i32 {
                current_block = 6530401058219605690;
            } else {
                current_block = 16988252441985098516;
            }
            match current_block {
                7189308829251266000 => {}
                6530401058219605690 => {}
                _ => {
                    loop {
                        if !(yybm_NORMAL[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 4 as ::core::ffi::c_int != 0)
                        {
                            if yych as ::core::ffi::c_int <= ' ' as i32 {
                                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                    current_block = 15905385608785565022;
                                    break;
                                } else {
                                    current_block = 18368972393688527475;
                                    break;
                                }
                            } else {
                                if yych as ::core::ffi::c_int <= '"' as i32 {
                                    current_block = 2885348163762349817;
                                    break;
                                }
                                if yych as ::core::ffi::c_int <= '#' as i32 {
                                    current_block = 7591354809551635686;
                                    break;
                                }
                                if yych as ::core::ffi::c_int <= ':' as i32 {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int == '/' as i32 {
                                        current_block = 6015864261243718670;
                                        break;
                                    } else {
                                        current_block = 7942882540430375978;
                                        break;
                                    }
                                } else {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int <= ' ' as i32 {
                                        if yych as ::core::ffi::c_int <= '\n' as i32 {
                                            current_block = 8509155302313502899;
                                            break;
                                        } else {
                                            current_block = 573237344297737569;
                                            break;
                                        }
                                    } else if yych as ::core::ffi::c_int <= '9' as i32 {
                                        if yych as ::core::ffi::c_int <= '!' as i32 {
                                            current_block = 6530401058219605690;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int <= '"' as i32) {
                                            if yych as ::core::ffi::c_int <= '#' as i32 {
                                                current_block = 15905385608785565022;
                                                break;
                                            } else {
                                                current_block = 6530401058219605690;
                                                break;
                                            }
                                        }
                                    } else {
                                        if yych as ::core::ffi::c_int <= ':' as i32 {
                                            current_block = 9488984262870295862;
                                            break;
                                        }
                                        if !(yych as ::core::ffi::c_int == '\\' as i32) {
                                            current_block = 6530401058219605690;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        yych = *phpdbg_globals.lexer.cursor;
                    }
                    match current_block {
                        9488984262870295862 => {}
                        2885348163762349817 => {}
                        6530401058219605690 => {}
                        15905385608785565022 => {}
                        _ => {
                            match current_block {
                                573237344297737569 => {
                                    if yych as ::core::ffi::c_int == '\r' as i32 {
                                        current_block = 15905385608785565022;
                                    } else if yych as ::core::ffi::c_int
                                        <= 0x1f as ::core::ffi::c_int
                                    {
                                        current_block = 6530401058219605690;
                                    } else {
                                        current_block = 15905385608785565022;
                                    }
                                }
                                8509155302313502899 => {
                                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                        current_block = 15905385608785565022;
                                    } else if yych as ::core::ffi::c_int
                                        <= 0x8 as ::core::ffi::c_int
                                    {
                                        current_block = 6530401058219605690;
                                    } else {
                                        current_block = 15905385608785565022;
                                    }
                                }
                                6015864261243718670 => {
                                    phpdbg_globals.lexer.cursor = phpdbg_globals
                                        .lexer
                                        .cursor
                                        .offset(1);
                                    yych = *phpdbg_globals.lexer.cursor;
                                    if yych as ::core::ffi::c_int == '/' as i32 {
                                        yyaccept = 6 as ::core::ffi::c_uint;
                                        phpdbg_globals.lexer.cursor = phpdbg_globals
                                            .lexer
                                            .cursor
                                            .offset(1);
                                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                                        yych = *phpdbg_globals.lexer.marker;
                                        if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                            current_block = 14575203612169622940;
                                        } else if yych as ::core::ffi::c_int == '\n' as i32 {
                                            current_block = 14575203612169622940;
                                        } else {
                                            current_block = 7942882540430375978;
                                        }
                                    } else {
                                        current_block = 7942882540430375978;
                                    }
                                }
                                18368972393688527475 => {
                                    if yych as ::core::ffi::c_int == '\n' as i32 {
                                        current_block = 15905385608785565022;
                                    } else {
                                        current_block = 7591354809551635686;
                                    }
                                }
                                _ => {}
                            }
                            match current_block {
                                15905385608785565022 => {}
                                6530401058219605690 => {}
                                14575203612169622940 => {}
                                _ => {
                                    loop {
                                        match current_block {
                                            7591354809551635686 => {
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                current_block = 7942882540430375978;
                                            }
                                            _ => {
                                                if yybm_NORMAL[(0 as ::core::ffi::c_int
                                                    + yych as ::core::ffi::c_int) as usize]
                                                    as ::core::ffi::c_int & 8 as ::core::ffi::c_int != 0
                                                {
                                                    current_block = 7591354809551635686;
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int <= '\n' as i32 {
                                                    current_block = 15905385608785565022;
                                                    break;
                                                }
                                                if yych as ::core::ffi::c_int <= '"' as i32 {
                                                    current_block = 7381833562023054431;
                                                    break;
                                                }
                                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                                    .lexer
                                                    .cursor
                                                    .offset(1);
                                                yych = *phpdbg_globals.lexer.cursor;
                                                if yych as ::core::ffi::c_int == '"' as i32 {
                                                    current_block = 7591354809551635686;
                                                    continue;
                                                }
                                                if yych as ::core::ffi::c_int == '\\' as i32 {
                                                    current_block = 7591354809551635686;
                                                } else {
                                                    current_block = 15905385608785565022;
                                                    break;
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
        11611889268825773381 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'e' as i32 {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.marker;
                if yych as ::core::ffi::c_int == 'n' as i32 {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'd' as i32 {
                        current_block = 10386196784756884035;
                    } else {
                        current_block = 15597372965620363352;
                    }
                } else {
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
        }
        16490726044247847113 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'E' as i32 {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.marker;
                if yych as ::core::ffi::c_int == 'N' as i32 {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'D' as i32 {
                        current_block = 10386196784756884035;
                    } else {
                        current_block = 15597372965620363352;
                    }
                } else {
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
        }
        2744454245025356400 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'R' as i32 {
                current_block = 18188627968786870225;
            } else if yych as ::core::ffi::c_int == 'r' as i32 {
                current_block = 18188627968786870225;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'U' as i32 {
                        current_block = 10691396813628118496;
                    } else if yych as ::core::ffi::c_int == 'u' as i32 {
                        current_block = 10691396813628118496;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            yyaccept = 0 as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                            yych = *phpdbg_globals.lexer.marker;
                            if yych as ::core::ffi::c_int == 'E' as i32 {
                                current_block = 10478647255069683367;
                            } else if yych as ::core::ffi::c_int == 'e' as i32 {
                                current_block = 10478647255069683367;
                            } else {
                                current_block = 15597372965620363352;
                            }
                        }
                    }
                }
            }
        }
        10996290961880923853 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'F' as i32 {
                current_block = 4267368308198710847;
            } else if yych as ::core::ffi::c_int == 'f' as i32 {
                current_block = 4267368308198710847;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                        if yych as ::core::ffi::c_int == '\t' as i32 {
                            current_block = 14392712243325923049;
                        } else {
                            current_block = 15597372965620363352;
                        }
                    } else if yych as ::core::ffi::c_int <= '\r' as i32 {
                        current_block = 14392712243325923049;
                    } else if yych as ::core::ffi::c_int == ' ' as i32 {
                        current_block = 14392712243325923049;
                    } else {
                        current_block = 15597372965620363352;
                    }
                    match current_block {
                        15597372965620363352 => {}
                        _ => {
                            loop {
                                phpdbg_globals.lexer.cursor = phpdbg_globals
                                    .lexer
                                    .cursor
                                    .offset(1);
                                yych = *phpdbg_globals.lexer.cursor;
                                if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                                    if !(yych as ::core::ffi::c_int == '\t' as i32) {
                                        break;
                                    }
                                } else {
                                    if yych as ::core::ffi::c_int <= '\r' as i32 {
                                        continue;
                                    }
                                    if !(yych as ::core::ffi::c_int == ' ' as i32) {
                                        break;
                                    }
                                }
                            }
                            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor
                                as size_t)
                                .wrapping_sub(
                                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                        as size_t,
                                ) as ::core::ffi::c_uint;
                            phpdbg_globals.lexer.state = 2 as ::core::ffi::c_int;
                            (*yylval).type_0 = EMPTY_PARAM;
                            (*yylval).addr = 0 as zend_ulong;
                            (*yylval).num = 0 as zend_long;
                            (*yylval).file.name = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            (*yylval).file.line = 0 as zend_ulong;
                            (*yylval).method.class = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            (*yylval).method.name = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            (*yylval).str_0 = ::core::ptr::null_mut::<
                                ::core::ffi::c_char,
                            >();
                            (*yylval).len = 0 as size_t;
                            (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                            (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                            return T_IF as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
        7034501744547627146 => {
            yyaccept = 3 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                as usize] as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
            {
                current_block = 12065775993741208975;
            } else if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                if yych as ::core::ffi::c_int <= '\n' as i32 {
                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                        current_block = 12625034345703806147;
                    } else if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                        current_block = 15597372965620363352;
                    } else {
                        current_block = 12625034345703806147;
                    }
                } else if yych as ::core::ffi::c_int == '\r' as i32 {
                    current_block = 12625034345703806147;
                } else {
                    current_block = 15597372965620363352;
                }
            } else if yych as ::core::ffi::c_int <= '#' as i32 {
                if yych as ::core::ffi::c_int <= ' ' as i32 {
                    current_block = 12625034345703806147;
                } else if yych as ::core::ffi::c_int <= '"' as i32 {
                    current_block = 15597372965620363352;
                } else {
                    current_block = 12625034345703806147;
                }
            } else if yych as ::core::ffi::c_int == 'x' as i32 {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.marker;
                if yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 64 as ::core::ffi::c_int != 0
                {
                    loop {
                        yyaccept = 5 as ::core::ffi::c_uint;
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                        yych = *phpdbg_globals.lexer.cursor;
                        if !(yybm_NORMAL[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 64 as ::core::ffi::c_int != 0)
                        {
                            break;
                        }
                    }
                    if yych as ::core::ffi::c_int <= ' ' as i32 {
                        if yych as ::core::ffi::c_int <= '\n' as i32 {
                            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                current_block = 9075617506943177277;
                            } else if yych as ::core::ffi::c_int
                                <= 0x8 as ::core::ffi::c_int
                            {
                                current_block = 18153031941552419006;
                            } else {
                                current_block = 9075617506943177277;
                            }
                        } else if yych as ::core::ffi::c_int == '\r' as i32 {
                            current_block = 9075617506943177277;
                        } else if yych as ::core::ffi::c_int
                            <= 0x1f as ::core::ffi::c_int
                        {
                            current_block = 18153031941552419006;
                        } else {
                            current_block = 9075617506943177277;
                        }
                    } else if yych as ::core::ffi::c_int <= '&' as i32 {
                        if yych as ::core::ffi::c_int <= '!' as i32 {
                            current_block = 18153031941552419006;
                        } else if yych as ::core::ffi::c_int <= '"' as i32 {
                            current_block = 6530401058219605690;
                        } else if yych as ::core::ffi::c_int >= '$' as i32 {
                            current_block = 18153031941552419006;
                        } else {
                            current_block = 9075617506943177277;
                        }
                    } else if yych as ::core::ffi::c_int <= '\'' as i32 {
                        current_block = 6530401058219605690;
                    } else if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 18153031941552419006;
                    } else if yych as ::core::ffi::c_int <= ':' as i32 {
                        current_block = 7539340762994337730;
                    } else {
                        current_block = 18153031941552419006;
                    }
                } else {
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
        }
        5638484086777907119 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'E' as i32 {
                current_block = 2968497183096422187;
            } else if yych as ::core::ffi::c_int == 'e' as i32 {
                current_block = 2968497183096422187;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'S' as i32 {
                        current_block = 10478647255069683367;
                    } else if yych as ::core::ffi::c_int == 's' as i32 {
                        current_block = 10478647255069683367;
                    } else {
                        current_block = 15597372965620363352;
                    }
                }
            }
        }
        14187386403465544025 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= 'N' as i32 {
                if yych as ::core::ffi::c_int == 'F' as i32 {
                    current_block = 2118656925109510410;
                } else if yych as ::core::ffi::c_int <= 'M' as i32 {
                    current_block = 15597372965620363352;
                } else {
                    current_block = 10478647255069683367;
                }
            } else if yych as ::core::ffi::c_int <= 'f' as i32 {
                if yych as ::core::ffi::c_int <= 'e' as i32 {
                    current_block = 15597372965620363352;
                } else {
                    current_block = 2118656925109510410;
                }
            } else if yych as ::core::ffi::c_int == 'n' as i32 {
                current_block = 10478647255069683367;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                10478647255069683367 => {}
                _ => {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.marker;
                    if yych as ::core::ffi::c_int == 'F' as i32 {
                        current_block = 8917342218618821523;
                    } else if yych as ::core::ffi::c_int == 'f' as i32 {
                        current_block = 8917342218618821523;
                    } else {
                        current_block = 15597372965620363352;
                    }
                }
            }
        }
        4459663504651627985 => {
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            yych = *phpdbg_globals.lexer.cursor;
            if yych as ::core::ffi::c_int == ':' as i32 {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                return T_DCOLON as ::core::ffi::c_int;
            } else if !(yych as ::core::ffi::c_int == '\\' as i32) {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.cursor = phpdbg_globals
                    .lexer
                    .cursor
                    .offset(-(1 as ::core::ffi::c_int as isize));
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                return T_COLON as ::core::ffi::c_int;
            }
            current_block = 13152980528404747448;
        }
        9705665520141849625 => {
            yyaccept = 2 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '.' as i32 {
                if yych as ::core::ffi::c_int <= ',' as i32 {
                    current_block = 11071260907632769126;
                } else if yych as ::core::ffi::c_int <= '-' as i32 {
                    phpdbg_globals.lexer.ctxmarker = phpdbg_globals.lexer.cursor;
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    yych = *phpdbg_globals.lexer.cursor;
                    if yych as ::core::ffi::c_int == '.' as i32 {
                        current_block = 5726862278832168375;
                    } else if yych as ::core::ffi::c_int <= '/' as i32 {
                        current_block = 15905385608785565022;
                    } else if yych as ::core::ffi::c_int >= ':' as i32 {
                        current_block = 15905385608785565022;
                    } else {
                        current_block = 5726862278832168375;
                    }
                } else {
                    phpdbg_globals.lexer.ctxmarker = phpdbg_globals.lexer.cursor;
                    current_block = 5726862278832168375;
                }
            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                current_block = 11071260907632769126;
            } else if yych as ::core::ffi::c_int <= '9' as i32 {
                phpdbg_globals.lexer.ctxmarker = phpdbg_globals.lexer.cursor;
                current_block = 5726862278832168375;
            } else {
                current_block = 11071260907632769126;
            }
            match current_block {
                11071260907632769126 => {}
                15905385608785565022 => {}
                _ => {
                    loop {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        yych = *phpdbg_globals.lexer.cursor;
                        if yych as ::core::ffi::c_int == '.' as i32 {
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= '/' as i32 {
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= '9' as i32) {
                            break;
                        }
                    }
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.ctxmarker;
                    phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                        .wrapping_sub(
                            phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                as size_t,
                        ) as ::core::ffi::c_uint;
                    return T_POUND as ::core::ffi::c_int;
                }
            }
        }
        3414715837273685534 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == 'O' as i32 {
                current_block = 8917342218618821523;
            } else if yych as ::core::ffi::c_int == 'o' as i32 {
                current_block = 8917342218618821523;
            } else {
                current_block = 15597372965620363352;
            }
        }
        11459959175219260272 => {
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                .wrapping_sub(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                ) as ::core::ffi::c_uint;
            return 0 as ::core::ffi::c_int;
        }
        _ => {}
    }
    match current_block {
        10386196784756884035 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int == '_' as i32 {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.marker;
                if yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 128 as ::core::ffi::c_int != 0
                {
                    loop {
                        yyaccept = 7 as ::core::ffi::c_uint;
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                        yych = *phpdbg_globals.lexer.cursor;
                        if !(yybm_NORMAL[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int != 0)
                        {
                            break;
                        }
                    }
                    if yych as ::core::ffi::c_int <= ' ' as i32 {
                        if yych as ::core::ffi::c_int <= '\n' as i32 {
                            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                current_block = 10597345339362693228;
                            } else if yych as ::core::ffi::c_int
                                <= 0x8 as ::core::ffi::c_int
                            {
                                current_block = 18153031941552419006;
                            } else {
                                current_block = 10597345339362693228;
                            }
                        } else if yych as ::core::ffi::c_int == '\r' as i32 {
                            current_block = 10597345339362693228;
                        } else if yych as ::core::ffi::c_int
                            <= 0x1f as ::core::ffi::c_int
                        {
                            current_block = 18153031941552419006;
                        } else {
                            current_block = 10597345339362693228;
                        }
                    } else if yych as ::core::ffi::c_int <= '&' as i32 {
                        if yych as ::core::ffi::c_int <= '!' as i32 {
                            current_block = 18153031941552419006;
                        } else if yych as ::core::ffi::c_int <= '"' as i32 {
                            current_block = 6530401058219605690;
                        } else if yych as ::core::ffi::c_int >= '$' as i32 {
                            current_block = 18153031941552419006;
                        } else {
                            current_block = 10597345339362693228;
                        }
                    } else if yych as ::core::ffi::c_int <= '\'' as i32 {
                        current_block = 6530401058219605690;
                    } else if yych as ::core::ffi::c_int == ':' as i32 {
                        current_block = 7539340762994337730;
                    } else {
                        current_block = 18153031941552419006;
                    }
                } else {
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
        }
        10478647255069683367 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                    current_block = 8721743609413834362;
                } else if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                    current_block = 15597372965620363352;
                } else if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 8721743609413834362;
                } else {
                    current_block = 15597372965620363352;
                }
            } else if yych as ::core::ffi::c_int <= '\r' as i32 {
                current_block = 8721743609413834362;
            } else if yych as ::core::ffi::c_int == ' ' as i32 {
                current_block = 8721743609413834362;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.cursor = phpdbg_globals
                        .lexer
                        .cursor
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                        .wrapping_sub(
                            phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                as size_t,
                        ) as ::core::ffi::c_uint;
                    (*yylval).type_0 = NUMERIC_PARAM;
                    (*yylval).addr = 0 as zend_ulong;
                    (*yylval).num = 0 as zend_long;
                    (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    (*yylval).file.line = 0 as zend_ulong;
                    (*yylval).method.class = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    (*yylval).method.name = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    (*yylval).len = 0 as size_t;
                    (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                    (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                    (*yylval).num = 1 as zend_long;
                    return T_TRUTHY as ::core::ffi::c_int;
                }
            }
        }
        8917342218618821523 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                    current_block = 17838957735842640462;
                } else if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                    current_block = 15597372965620363352;
                } else if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 17838957735842640462;
                } else {
                    current_block = 15597372965620363352;
                }
            } else if yych as ::core::ffi::c_int <= '\r' as i32 {
                current_block = 17838957735842640462;
            } else if yych as ::core::ffi::c_int == ' ' as i32 {
                current_block = 17838957735842640462;
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {}
                _ => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.cursor = phpdbg_globals
                        .lexer
                        .cursor
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                        .wrapping_sub(
                            phpdbg_globals.lexer.text as *mut ::core::ffi::c_char
                                as size_t,
                        ) as ::core::ffi::c_uint;
                    (*yylval).type_0 = NUMERIC_PARAM;
                    (*yylval).addr = 0 as zend_ulong;
                    (*yylval).num = 0 as zend_long;
                    (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    (*yylval).file.line = 0 as zend_ulong;
                    (*yylval).method.class = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    (*yylval).method.name = ::core::ptr::null_mut::<
                        ::core::ffi::c_char,
                    >();
                    (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    (*yylval).len = 0 as size_t;
                    (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                    (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                    (*yylval).num = 0 as zend_long;
                    return T_FALSY as ::core::ffi::c_int;
                }
            }
        }
        2885348163762349817 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
            yych = *phpdbg_globals.lexer.marker;
            if yych as ::core::ffi::c_int <= '\r' as i32 {
                if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                        current_block = 12997042908615822766;
                    } else {
                        current_block = 8043170781270456123;
                    }
                } else if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 12997042908615822766;
                } else if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                    current_block = 8043170781270456123;
                } else {
                    current_block = 12997042908615822766;
                }
            } else if yych as ::core::ffi::c_int <= ' ' as i32 {
                if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                    current_block = 8043170781270456123;
                } else {
                    current_block = 12997042908615822766;
                }
            } else if yych as ::core::ffi::c_int == '#' as i32 {
                current_block = 12997042908615822766;
            } else {
                current_block = 8043170781270456123;
            }
        }
        12065775993741208975 => {
            loop {
                yyaccept = 3 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.cursor;
                if !(yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0)
                {
                    break;
                }
            }
            if yych as ::core::ffi::c_int <= ' ' as i32 {
                if yych as ::core::ffi::c_int <= '\n' as i32 {
                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                        current_block = 12625034345703806147;
                    } else if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                        current_block = 18153031941552419006;
                    } else {
                        current_block = 12625034345703806147;
                    }
                } else if yych as ::core::ffi::c_int == '\r' as i32 {
                    current_block = 12625034345703806147;
                } else if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                    current_block = 18153031941552419006;
                } else {
                    current_block = 12625034345703806147;
                }
            } else if yych as ::core::ffi::c_int <= '&' as i32 {
                if yych as ::core::ffi::c_int <= '!' as i32 {
                    current_block = 18153031941552419006;
                } else if yych as ::core::ffi::c_int <= '"' as i32 {
                    current_block = 6530401058219605690;
                } else if yych as ::core::ffi::c_int >= '$' as i32 {
                    current_block = 18153031941552419006;
                } else {
                    current_block = 12625034345703806147;
                }
            } else if yych as ::core::ffi::c_int <= '\'' as i32 {
                current_block = 6530401058219605690;
            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                current_block = 18153031941552419006;
            } else if yych as ::core::ffi::c_int <= ':' as i32 {
                current_block = 7539340762994337730;
            } else {
                current_block = 18153031941552419006;
            }
        }
        7381833562023054431 => {
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
            current_block = 12997042908615822766;
        }
        _ => {}
    }
    's_4098: loop {
        match current_block {
            18153031941552419006 => {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.cursor;
                current_block = 15597372965620363352;
                continue;
            }
            9772452440804935867 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 2 as ::core::ffi::c_int != 0
                {
                    current_block = 9772452440804935867;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 11020582689779776601;
                    break;
                }
                if yych as ::core::ffi::c_int <= '"' as i32 {
                    current_block = 5651979207235220215;
                    continue;
                }
                loop {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    yych = *phpdbg_globals.lexer.cursor;
                    if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int & 2 as ::core::ffi::c_int != 0
                    {
                        current_block = 9772452440804935867;
                        continue 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '\n' as i32 {
                        current_block = 11020582689779776601;
                        break 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '"' as i32 {
                        break;
                    }
                }
                current_block = 9199082132584423854;
            }
            17301875942979641264 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 8 as ::core::ffi::c_int != 0
                {
                    current_block = 17301875942979641264;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '!' as i32 {
                    if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                        current_block = 13878178881630082554;
                        break;
                    }
                    if yych as ::core::ffi::c_int == '\n' as i32 {
                        current_block = 13878178881630082554;
                        break;
                    } else {
                        current_block = 5651979207235220215;
                        continue;
                    }
                } else if yych as ::core::ffi::c_int <= '"' as i32 {
                    current_block = 9199082132584423854;
                } else {
                    if !(yych as ::core::ffi::c_int == '\'' as i32) {
                        current_block = 5651979207235220215;
                        continue;
                    }
                    current_block = 836556218847022642;
                }
            }
            5651979207235220215 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.cursor;
                if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 1 as ::core::ffi::c_int != 0
                {
                    current_block = 5651979207235220215;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 13878178881630082554;
                    break;
                }
                if yych as ::core::ffi::c_int <= '"' as i32 {
                    current_block = 9772452440804935867;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '#' as i32 {
                    current_block = 13878178881630082554;
                    break;
                }
                if yych as ::core::ffi::c_int <= '\'' as i32 {
                    current_block = 10509795499816262089;
                    continue;
                } else {
                    current_block = 17301875942979641264;
                    continue;
                }
            }
            10597345339362693228 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = OP_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).str_0 = _estrndup(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                    phpdbg_globals.lexer.len as size_t,
                );
                (*yylval).len = phpdbg_globals.lexer.len as size_t;
                return T_OPCODE as ::core::ffi::c_int;
            }
            14575203612169622940 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = STR_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).str_0 = _estrndup(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                    phpdbg_globals.lexer.len as size_t,
                );
                (*yylval).len = phpdbg_globals.lexer.len as size_t;
                return T_PROTO as ::core::ffi::c_int;
            }
            13152980528404747448 => {
                yyaccept = 0 as ::core::ffi::c_uint;
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int <= ' ' as i32 {
                    if yych as ::core::ffi::c_int <= '\n' as i32 {
                        if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                            current_block = 12997042908615822766;
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= 0x8 as ::core::ffi::c_int {
                            current_block = 13152980528404747448;
                            continue;
                        } else {
                            current_block = 12997042908615822766;
                            continue;
                        }
                    } else {
                        if yych as ::core::ffi::c_int == '\r' as i32 {
                            current_block = 12997042908615822766;
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= 0x1f as ::core::ffi::c_int {
                            current_block = 13152980528404747448;
                            continue;
                        } else {
                            current_block = 12997042908615822766;
                            continue;
                        }
                    }
                } else if yych as ::core::ffi::c_int <= '&' as i32 {
                    if yych as ::core::ffi::c_int <= '!' as i32 {
                        current_block = 13152980528404747448;
                        continue;
                    }
                    if yych as ::core::ffi::c_int <= '#' as i32 {
                        current_block = 12997042908615822766;
                        continue;
                    } else {
                        current_block = 13152980528404747448;
                        continue;
                    }
                } else {
                    if yych as ::core::ffi::c_int <= '\'' as i32 {
                        current_block = 12997042908615822766;
                        continue;
                    }
                    if !(yych as ::core::ffi::c_int == ':' as i32) {
                        current_block = 13152980528404747448;
                        continue;
                    }
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    yych = *phpdbg_globals.lexer.cursor;
                    if yych as ::core::ffi::c_int == '\\' as i32 {
                        current_block = 13152980528404747448;
                        continue;
                    } else {
                        current_block = 15905385608785565022;
                        continue;
                    }
                }
            }
            9075617506943177277 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = ADDR_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).addr = strtoul(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    16 as ::core::ffi::c_int,
                ) as zend_ulong;
                return T_ADDR as ::core::ffi::c_int;
            }
            14227601527583608294 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                let mut text: *mut ::core::ffi::c_char = (phpdbg_globals.lexer.text
                    as *mut ::core::ffi::c_char)
                    .offset(2 as ::core::ffi::c_int as isize);
                loop {
                    text = text.offset(1);
                    if !((*text as ::core::ffi::c_int) < '0' as i32) {
                        break;
                    }
                }
                (*yylval).num = atoi(text) as zend_long;
                return T_REQ_ID as ::core::ffi::c_int;
            }
            9488984262870295862 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int != '/' as i32 {
                    current_block = 15905385608785565022;
                    continue;
                }
                current_block = 8893300703063601464;
            }
            7539340762994337730 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yych as ::core::ffi::c_int == '/' as i32 {
                    current_block = 8893300703063601464;
                } else if yych as ::core::ffi::c_int == '\\' as i32 {
                    current_block = 13152980528404747448;
                    continue;
                } else {
                    current_block = 15905385608785565022;
                    continue;
                }
            }
            15905385608785565022 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.marker;
                if yyaccept <= 3 as ::core::ffi::c_uint {
                    if yyaccept <= 1 as ::core::ffi::c_uint {
                        if yyaccept == 0 as ::core::ffi::c_uint {
                            current_block = 12997042908615822766;
                            continue;
                        } else {
                            current_block = 7189308829251266000;
                            continue;
                        }
                    } else if yyaccept == 2 as ::core::ffi::c_uint {
                        current_block = 11071260907632769126;
                        continue;
                    } else {
                        current_block = 12625034345703806147;
                        continue;
                    }
                } else if yyaccept <= 5 as ::core::ffi::c_uint {
                    if yyaccept == 4 as ::core::ffi::c_uint {
                        current_block = 14227601527583608294;
                        continue;
                    } else {
                        current_block = 9075617506943177277;
                        continue;
                    }
                } else if yyaccept == 6 as ::core::ffi::c_uint {
                    current_block = 14575203612169622940;
                    continue;
                } else {
                    current_block = 10597345339362693228;
                    continue;
                }
            }
            8043170781270456123 => {
                if yybm_NORMAL[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 2 as ::core::ffi::c_int != 0
                {
                    current_block = 6530401058219605690;
                    continue;
                }
                if yych as ::core::ffi::c_int >= '$' as i32 {
                    current_block = 9488984262870295862;
                    continue;
                } else {
                    current_block = 15905385608785565022;
                    continue;
                }
            }
            6530401058219605690 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                current_block = 8043170781270456123;
                continue;
            }
            12625034345703806147 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = NUMERIC_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).num = atoi(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                ) as zend_long;
                return T_DIGITS as ::core::ffi::c_int;
            }
            11071260907632769126 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                phpdbg_globals.lexer.state = 3 as ::core::ffi::c_int;
                return T_SEPARATOR as ::core::ffi::c_int;
            }
            7189308829251266000 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = STR_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).str_0 = _estrndup(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                    phpdbg_globals.lexer.len as size_t,
                );
                (*yylval).len = phpdbg_globals.lexer.len as size_t;
                return T_ID as ::core::ffi::c_int;
            }
            12997042908615822766 => {
                phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
                    .wrapping_sub(
                        phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t,
                    ) as ::core::ffi::c_uint;
                (*yylval).type_0 = STR_PARAM;
                (*yylval).addr = 0 as zend_ulong;
                (*yylval).num = 0 as zend_long;
                (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).file.line = 0 as zend_ulong;
                (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                (*yylval).len = 0 as size_t;
                (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
                (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
                let mut len: size_t = phpdbg_globals
                    .lexer
                    .len
                    .wrapping_sub(
                        unescape_string(
                            phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                        ) as ::core::ffi::c_uint,
                    ) as size_t;
                (*yylval).str_0 = _estrndup(
                    phpdbg_globals.lexer.text as *mut ::core::ffi::c_char,
                    len,
                );
                (*yylval).len = len;
                return T_ID as ::core::ffi::c_int;
            }
            15597372965620363352 => {
                if yybm_NORMAL[(256 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 64 as ::core::ffi::c_int != 0
                {
                    current_block = 18153031941552419006;
                    continue;
                }
                if yych as ::core::ffi::c_int <= ' ' as i32 {
                    current_block = 12997042908615822766;
                    continue;
                }
                if yych as ::core::ffi::c_int == '#' as i32 {
                    current_block = 12997042908615822766;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '\'' as i32 {
                    current_block = 6530401058219605690;
                    continue;
                } else {
                    current_block = 7539340762994337730;
                    continue;
                }
            }
            _ => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                    as usize] as ::core::ffi::c_int & 4 as ::core::ffi::c_int != 0
                {
                    current_block = 10509795499816262089;
                    continue;
                }
                if yych as ::core::ffi::c_int <= '\n' as i32 {
                    current_block = 11020582689779776601;
                    break;
                }
                if yych as ::core::ffi::c_int <= '\'' as i32 {
                    current_block = 5651979207235220215;
                    continue;
                }
                loop {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    yych = *phpdbg_globals.lexer.cursor;
                    if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int & 4 as ::core::ffi::c_int != 0
                    {
                        current_block = 10509795499816262089;
                        continue 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '\n' as i32 {
                        current_block = 11020582689779776601;
                        break 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '\'' as i32 {
                        break;
                    }
                }
                current_block = 836556218847022642;
            }
        }
        match current_block {
            8893300703063601464 => {
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                yych = *phpdbg_globals.lexer.cursor;
                if !(yych as ::core::ffi::c_int == '/' as i32) {
                    current_block = 15905385608785565022;
                    continue;
                }
                phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                current_block = 14575203612169622940;
                continue;
            }
            _ => {}
        }
        's_4459: loop {
            match current_block {
                9199082132584423854 => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.cursor;
                    if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int & 16 as ::core::ffi::c_int != 0
                    {
                        current_block = 9199082132584423854;
                        continue;
                    }
                    if yych as ::core::ffi::c_int <= '\n' as i32 {
                        current_block = 13878178881630082554;
                        break 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '#' as i32 {
                        current_block = 9772452440804935867;
                        break;
                    }
                    if yych as ::core::ffi::c_int <= '\'' as i32 {
                        current_block = 5350243199883235038;
                    } else {
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yych as ::core::ffi::c_int <= '&' as i32 {
                                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                    current_block = 13878178881630082554;
                                    break 's_4098;
                                }
                                if yych as ::core::ffi::c_int == '\n' as i32 {
                                    current_block = 13878178881630082554;
                                    break 's_4098;
                                } else {
                                    current_block = 9199082132584423854;
                                    continue 's_4459;
                                }
                            } else {
                                if yych as ::core::ffi::c_int <= '\'' as i32 {
                                    break;
                                }
                                if !(yych as ::core::ffi::c_int == '\\' as i32) {
                                    current_block = 9199082132584423854;
                                    continue 's_4459;
                                }
                            }
                        }
                        current_block = 5696426328370851588;
                    }
                }
                _ => {
                    phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.cursor.offset(1);
                    phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                    yych = *phpdbg_globals.lexer.cursor;
                    if yybm_RAW[(0 as ::core::ffi::c_int + yych as ::core::ffi::c_int)
                        as usize] as ::core::ffi::c_int & 32 as ::core::ffi::c_int != 0
                    {
                        current_block = 836556218847022642;
                        continue;
                    }
                    if yych as ::core::ffi::c_int <= '\n' as i32 {
                        current_block = 13878178881630082554;
                        break 's_4098;
                    }
                    if yych as ::core::ffi::c_int <= '"' as i32 {
                        current_block = 5350243199883235038;
                    } else {
                        if yych as ::core::ffi::c_int <= '#' as i32 {
                            current_block = 10509795499816262089;
                            break;
                        }
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yych as ::core::ffi::c_int <= '!' as i32 {
                                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                    current_block = 13878178881630082554;
                                    break 's_4098;
                                }
                                if yych as ::core::ffi::c_int == '\n' as i32 {
                                    current_block = 13878178881630082554;
                                    break 's_4098;
                                } else {
                                    current_block = 836556218847022642;
                                    continue 's_4459;
                                }
                            } else {
                                if yych as ::core::ffi::c_int <= '"' as i32 {
                                    break;
                                }
                                if !(yych as ::core::ffi::c_int == '\\' as i32) {
                                    current_block = 836556218847022642;
                                    continue 's_4459;
                                }
                            }
                        }
                        current_block = 5696426328370851588;
                    }
                }
            }
            's_4497: loop {
                match current_block {
                    5350243199883235038 => {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        yych = *phpdbg_globals.lexer.cursor;
                        if yybm_RAW[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 64 as ::core::ffi::c_int != 0
                        {
                            current_block = 5350243199883235038;
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= '\n' as i32 {
                            current_block = 11020582689779776601;
                            break 's_4098;
                        }
                        if yych as ::core::ffi::c_int <= '"' as i32 {
                            current_block = 836556218847022642;
                            break;
                        }
                        if yych as ::core::ffi::c_int <= '\'' as i32 {
                            current_block = 9199082132584423854;
                            break;
                        }
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yybm_RAW[(0 as ::core::ffi::c_int
                                + yych as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int & 64 as ::core::ffi::c_int != 0
                            {
                                current_block = 5350243199883235038;
                                break;
                            }
                            if yych as ::core::ffi::c_int <= '\n' as i32 {
                                current_block = 11020582689779776601;
                                break 's_4098;
                            }
                            if !(yych as ::core::ffi::c_int >= '(' as i32) {
                                current_block = 5696426328370851588;
                                break;
                            }
                        }
                    }
                    _ => {
                        phpdbg_globals.lexer.cursor = phpdbg_globals
                            .lexer
                            .cursor
                            .offset(1);
                        phpdbg_globals.lexer.marker = phpdbg_globals.lexer.cursor;
                        yych = *phpdbg_globals.lexer.cursor;
                        if yybm_RAW[(0 as ::core::ffi::c_int
                            + yych as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                            & 128 as ::core::ffi::c_int != 0
                        {
                            current_block = 5696426328370851588;
                            continue;
                        }
                        if yych as ::core::ffi::c_int <= '\n' as i32 {
                            current_block = 13878178881630082554;
                            break 's_4098;
                        }
                        if yych as ::core::ffi::c_int <= '#' as i32 {
                            current_block = 5350243199883235038;
                            continue;
                        }
                        loop {
                            phpdbg_globals.lexer.cursor = phpdbg_globals
                                .lexer
                                .cursor
                                .offset(1);
                            yych = *phpdbg_globals.lexer.cursor;
                            if yych as ::core::ffi::c_int <= '\n' as i32 {
                                break;
                            }
                            if !(yych as ::core::ffi::c_int == '\\' as i32) {
                                current_block = 5696426328370851588;
                                continue 's_4497;
                            }
                        }
                        if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                            current_block = 13878178881630082554;
                            break 's_4098;
                        }
                        if yych as ::core::ffi::c_int <= '\t' as i32 {
                            current_block = 5696426328370851588;
                        } else {
                            current_block = 13878178881630082554;
                            break 's_4098;
                        }
                    }
                }
            }
        }
    }
    match current_block {
        11020582689779776601 => {
            phpdbg_globals.lexer.cursor = phpdbg_globals.lexer.marker;
        }
        _ => {}
    }
    phpdbg_globals.lexer.len = (phpdbg_globals.lexer.cursor as size_t)
        .wrapping_sub(phpdbg_globals.lexer.text as *mut ::core::ffi::c_char as size_t)
        as ::core::ffi::c_uint;
    (*yylval).type_0 = STR_PARAM;
    (*yylval).addr = 0 as zend_ulong;
    (*yylval).num = 0 as zend_long;
    (*yylval).file.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*yylval).file.line = 0 as zend_ulong;
    (*yylval).method.class = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*yylval).method.name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*yylval).str_0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*yylval).len = 0 as size_t;
    (*yylval).next = ::core::ptr::null_mut::<phpdbg_param_t>();
    (*yylval).top = ::core::ptr::null_mut::<phpdbg_param_t>();
    (*yylval).str_0 = _estrdup(phpdbg_globals.lexer.text as *mut ::core::ffi::c_char);
    (*yylval).len = phpdbg_globals.lexer.len as size_t;
    return T_INPUT as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
