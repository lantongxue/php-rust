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
pub struct _zend_function_entry {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_entry {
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

extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    static mut zend_flf_functions: *mut *mut zend_function;
    fn zend_get_opcode_name(opcode: uint8_t) -> *const ::core::ffi::c_char;
    fn zend_get_opcode_flags(opcode: uint8_t) -> uint32_t;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut zend_func_info_rid: ::core::ffi::c_int;
    fn smart_str_append_escaped(str: *mut smart_str, s: *const ::core::ffi::c_char, l: size_t);
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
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
pub struct _zend_module_dep {
    pub name: *const ::core::ffi::c_char,
    pub rel: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub type_0: ::core::ffi::c_uchar,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: uint32_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_basic_block {
    pub successors: *mut ::core::ffi::c_int,
    pub flags: uint32_t,
    pub start: uint32_t,
    pub len: uint32_t,
    pub successors_count: ::core::ffi::c_int,
    pub predecessors_count: ::core::ffi::c_int,
    pub predecessor_offset: ::core::ffi::c_int,
    pub idom: ::core::ffi::c_int,
    pub loop_header: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub children: ::core::ffi::c_int,
    pub next_child: ::core::ffi::c_int,
    pub successors_storage: [::core::ffi::c_int; 2],
}
pub type zend_basic_block = _zend_basic_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cfg {
    pub blocks_count: ::core::ffi::c_int,
    pub edges_count: ::core::ffi::c_int,
    pub blocks: *mut zend_basic_block,
    pub predecessors: *mut ::core::ffi::c_int,
    pub map: *mut uint32_t,
    pub flags: uint32_t,
}
pub type zend_cfg = _zend_cfg;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}
pub type zend_ssa_range = _zend_ssa_range;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;
pub const NEG_UNKNOWN: _zend_ssa_negative_lat = 5;
pub const NEG_USE_GT: _zend_ssa_negative_lat = 4;
pub const NEG_USE_LT: _zend_ssa_negative_lat = 3;
pub const NEG_INVARIANT: _zend_ssa_negative_lat = 2;
pub const NEG_INIT: _zend_ssa_negative_lat = 1;
pub const NEG_NONE: _zend_ssa_negative_lat = 0;
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_range_constraint {
    pub range: zend_ssa_range,
    pub min_var: ::core::ffi::c_int,
    pub max_var: ::core::ffi::c_int,
    pub min_ssa_var: ::core::ffi::c_int,
    pub max_ssa_var: ::core::ffi::c_int,
    pub negative: zend_ssa_negative_lat,
}
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_type_constraint {
    pub type_mask: uint32_t,
    pub ce: *mut zend_class_entry,
}
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_ssa_pi_constraint {
    pub range: zend_ssa_range_constraint,
    pub type_0: zend_ssa_type_constraint,
}
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_phi {
    pub next: *mut zend_ssa_phi,
    pub pi: ::core::ffi::c_int,
    pub constraint: zend_ssa_pi_constraint,
    pub var: ::core::ffi::c_int,
    pub ssa_var: ::core::ffi::c_int,
    pub block: ::core::ffi::c_int,
    pub has_range_constraint: bool,
    pub use_chains: *mut *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub sources: *mut ::core::ffi::c_int,
}
pub type zend_ssa_phi = _zend_ssa_phi;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_block {
    pub phis: *mut zend_ssa_phi,
}
pub type zend_ssa_block = _zend_ssa_block;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_op {
    pub op1_use: ::core::ffi::c_int,
    pub op2_use: ::core::ffi::c_int,
    pub result_use: ::core::ffi::c_int,
    pub op1_def: ::core::ffi::c_int,
    pub op2_def: ::core::ffi::c_int,
    pub result_def: ::core::ffi::c_int,
    pub op1_use_chain: ::core::ffi::c_int,
    pub op2_use_chain: ::core::ffi::c_int,
    pub res_use_chain: ::core::ffi::c_int,
}
pub type zend_ssa_op = _zend_ssa_op;
pub type _zend_ssa_escape_state = ::core::ffi::c_uint;
pub const ESCAPE_STATE_GLOBAL_ESCAPE: _zend_ssa_escape_state = 3;
pub const ESCAPE_STATE_FUNCTION_ESCAPE: _zend_ssa_escape_state = 2;
pub const ESCAPE_STATE_NO_ESCAPE: _zend_ssa_escape_state = 1;
pub const ESCAPE_STATE_UNKNOWN: _zend_ssa_escape_state = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var {
    pub var: ::core::ffi::c_int,
    pub scc: ::core::ffi::c_int,
    pub definition: ::core::ffi::c_int,
    pub use_chain: ::core::ffi::c_int,
    pub definition_phi: *mut zend_ssa_phi,
    pub phi_use_chain: *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub no_val_scc_entry_alias_escape_state: [u8; 1],
    pub c2rust_padding: [u8; 7],
}

// Hand-written bitfield accessors (round 10): no_val is bit 0,
// scc_entry is bit 1, escape_state is bits 4..=5 of the storage
// byte; see zend_ssa.h.
impl _zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self.no_val_scc_entry_alias_escape_state[0] & 1 != 0
    }
    pub fn scc_entry(&self) -> bool {
        (self.no_val_scc_entry_alias_escape_state[0] >> 1) & 1 != 0
    }
    pub fn escape_state(&self) -> u32 {
        ((self.no_val_scc_entry_alias_escape_state[0] >> 4) & 0b11) as u32
    }
}
pub type zend_ssa_var = _zend_ssa_var;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa_var_info {
    pub type_0: uint32_t,
    pub has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference:
        [u8; 1],
    pub c2rust_padding: [u8; 3],
    pub range: zend_ssa_range,
    pub ce: *mut zend_class_entry,
}

// Hand-written bitfield accessors (round 10): has_range is bit 0,
// is_instanceof is bit 1 of the storage byte; see zend_ssa.h.
impl _zend_ssa_var_info {
    pub fn has_range(&self) -> bool {
        self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] & 1 != 0
    }
    pub fn is_instanceof(&self) -> bool {
        (self.has_range_is_instanceof_recursive_use_as_double_delayed_fetch_this_avoid_refcounting_guarded_reference_indirect_reference[0] >> 1) & 1 != 0
    }
}
pub type zend_ssa_var_info = _zend_ssa_var_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ssa {
    pub cfg: zend_cfg,
    pub vars_count: ::core::ffi::c_int,
    pub sccs: ::core::ffi::c_int,
    pub blocks: *mut zend_ssa_block,
    pub ops: *mut zend_ssa_op,
    pub vars: *mut zend_ssa_var,
    pub var_info: *mut zend_ssa_var_info,
}
pub type zend_ssa = _zend_ssa;
pub type zend_bitset = *mut zend_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_func_info {
    pub num: ::core::ffi::c_int,
    pub flags: uint32_t,
    pub ssa: zend_ssa,
    pub caller_info: *mut zend_call_info,
    pub callee_info: *mut zend_call_info,
    pub call_map: *mut *mut zend_call_info,
    pub return_info: zend_ssa_var_info,
}
pub type zend_call_info = _zend_call_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_info {
    pub caller_op_array: *mut zend_op_array,
    pub caller_init_opline: *mut zend_op,
    pub caller_call_opline: *mut zend_op,
    pub callee_func: *mut zend_function,
    pub next_caller: *mut zend_call_info,
    pub next_callee: *mut zend_call_info,
    pub recursive: bool,
    pub send_unpack: bool,
    pub named_args: bool,
    pub is_prototype: bool,
    pub is_frameless: bool,
    pub num_args: ::core::ffi::c_int,
    pub arg_info: [zend_send_arg_info; 1],
}
pub type zend_send_arg_info = _zend_send_arg_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_send_arg_info {
    pub opline: *mut zend_op,
}
pub type zend_func_info = _zend_func_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_dfg {
    pub vars: ::core::ffi::c_int,
    pub size: uint32_t,
    pub tmp: zend_bitset,
    pub def: zend_bitset,
    pub use_0: zend_bitset,
    pub in_0: zend_bitset,
    pub out: zend_bitset,
}
pub type zend_dfg = _zend_dfg;
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const ZEND_LONG_MIN: ::core::ffi::c_long = INT64_MIN;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_CALLABLE: uint32_t = 12 as uint32_t;
pub const IS_VOID: uint32_t = 14 as uint32_t;
pub const IS_NEVER: uint32_t = 17 as uint32_t;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
#[inline(always)]
unsafe extern "C" fn zend_gc_delref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    return (*p).refcount;
}
pub const ZEND_LIVE_TMPVAR: uint32_t = 0 as uint32_t;
pub const ZEND_LIVE_LOOP: uint32_t = 1 as uint32_t;
pub const ZEND_LIVE_SILENCE: uint32_t = 2 as uint32_t;
pub const ZEND_LIVE_ROPE: uint32_t = 3 as uint32_t;
pub const ZEND_LIVE_NEW: uint32_t = 4 as uint32_t;
pub const ZEND_LIVE_MASK: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const IS_CV: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SELF: uint32_t = 1 as uint32_t;
pub const ZEND_FETCH_CLASS_PARENT: uint32_t = 2 as uint32_t;
pub const ZEND_FETCH_CLASS_STATIC: uint32_t = 3 as uint32_t;
pub const ZEND_FETCH_CLASS_AUTO: uint32_t = 4 as uint32_t;
pub const ZEND_FETCH_CLASS_INTERFACE: uint32_t = 5 as uint32_t;
pub const ZEND_FETCH_CLASS_TRAIT: uint32_t = 6 as uint32_t;
pub const ZEND_FETCH_CLASS_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_SILENT: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const ZEND_FETCH_CLASS_EXCEPTION: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const ZEND_EVAL: uint32_t = 1 as uint32_t;
pub const ZEND_INCLUDE: uint32_t = 2 as uint32_t;
pub const ZEND_INCLUDE_ONCE: uint32_t = 4 as uint32_t;
pub const ZEND_REQUIRE: uint32_t = 8 as uint32_t;
pub const ZEND_REQUIRE_ONCE: uint32_t = 16 as uint32_t;
pub const ZEND_FETCH_GLOBAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_LOCAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_GLOBAL_LOCK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_FETCH_REF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_WRITE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_FLAGS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_ISEMPTY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_ON_RETURN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const ZEND_RETURNS_FUNCTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_RETURNS_VALUE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ARRAY_ELEMENT_REF: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_ARRAY_NOT_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_ARRAY_SIZE_SHIFT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_VM_OP_MASK: ::core::ffi::c_int = 0xf0 as ::core::ffi::c_int;
pub const ZEND_VM_OP_NUM: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const ZEND_VM_OP_JMP_ADDR: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const ZEND_VM_OP_TRY_CATCH: ::core::ffi::c_int = 0x30 as ::core::ffi::c_int;
pub const ZEND_VM_OP_LOOP_END: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const ZEND_VM_OP_THIS: ::core::ffi::c_int = 0x50 as ::core::ffi::c_int;
pub const ZEND_VM_OP_NEXT: ::core::ffi::c_int = 0x60 as ::core::ffi::c_int;
pub const ZEND_VM_OP_CLASS_FETCH: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
pub const ZEND_VM_OP_CONSTRUCTOR: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const ZEND_VM_OP_CONST_FETCH: ::core::ffi::c_int = 0x90 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_VAR_FETCH: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_ISSET: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_ARRAY_INIT: ::core::ffi::c_int = 0x80000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_REF: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_FETCH_REF: ::core::ffi::c_int = 0x200000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_DIM_WRITE: ::core::ffi::c_int = 0x400000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_MASK: ::core::ffi::c_int = 0xf000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_NUM: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_JMP_ADDR: ::core::ffi::c_int = 0x3000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_OP: ::core::ffi::c_int = 0x4000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_TYPE: ::core::ffi::c_int = 0x7000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_EVAL: ::core::ffi::c_int = 0x8000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_TYPE_MASK: ::core::ffi::c_int = 0x9000000 as ::core::ffi::c_int;
pub const ZEND_VM_EXT_SRC: ::core::ffi::c_int = 0xb000000 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107 as ::core::ffi::c_int;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_0: ::core::ffi::c_int = 204 as ::core::ffi::c_int;
pub const ZEND_FRAMELESS_ICALL_3: ::core::ffi::c_int = 207 as ::core::ffi::c_int;
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
pub const MAY_BE_PACKED_GUARD: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const MAY_BE_GUARD: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_FUNC_INDIRECT_VAR_ACCESS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FUNC_NO_LOOPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_FUNC_IRREDUCIBLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE_DIRECTLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_FUNC_RECURSIVE_INDIRECTLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_EXTENDED_FCALL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const ZEND_FUNC_HAS_EXTENDED_STMT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_dump_ht(mut ht: *mut HashTable) {
    let mut index: zend_ulong = 0;
    let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut val: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut first: bool = 1 as ::core::ffi::c_int != 0;
    let mut __ht: *const HashTable = ht;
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
    while crate::zend_type_core::value_is_positive(_count) {
        let mut _z: *mut zval = __z;
        if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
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
        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            index = __h;
            key = __key;
            val = _z;
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            if crate::zend_type_core::ptr_is_present(key.is_null()) {
                fprintf(
                    stderr,
                    b"\"%s\"\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*key).val as *mut ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    stderr,
                    b"%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    index,
                );
            }
            fprintf(stderr, b" =>\0" as *const u8 as *const ::core::ffi::c_char);
            zend_dump_const(val);
        }
        _count = _count.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_const(mut zv: *const zval) {
    match zval_get_type(zv) as ::core::ffi::c_int {
        IS_NULL => {
            fprintf(
                stderr,
                b" null\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        IS_FALSE => {
            fprintf(
                stderr,
                b" bool(false)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        IS_TRUE => {
            fprintf(
                stderr,
                b" bool(true)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        IS_LONG => {
            fprintf(
                stderr,
                b" int(%ld)\0" as *const u8 as *const ::core::ffi::c_char,
                (*zv).value.lval,
            );
        }
        IS_DOUBLE => {
            fprintf(
                stderr,
                b" float(%g)\0" as *const u8 as *const ::core::ffi::c_char,
                (*zv).value.dval,
            );
        }
        IS_STRING => {
            let mut escaped_string: smart_str = smart_str {
                s: ::core::ptr::null_mut::<zend_string>(),
                a: 0,
            };
            smart_str_append_escaped(
                &raw mut escaped_string,
                &raw mut (*(*zv).value.str_0).val as *mut ::core::ffi::c_char,
                (*(*zv).value.str_0).len,
            );
            smart_str_0(&raw mut escaped_string);
            fprintf(
                stderr,
                b" string(\"\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut i: size_t = 0 as size_t;
            while i < (*escaped_string.s).len {
                if *(&raw mut (*escaped_string.s).val as *mut ::core::ffi::c_char)
                    .offset(i as isize) as ::core::ffi::c_int
                    == '"' as i32
                {
                    fprintf(stderr, b"\\\"\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    putc(
                        *(&raw mut (*escaped_string.s).val as *mut ::core::ffi::c_char)
                            .offset(i as isize) as ::core::ffi::c_int,
                        stderr,
                    );
                }
                i = i.wrapping_add(1);
            }
            fprintf(stderr, b"\")\0" as *const u8 as *const ::core::ffi::c_char);
            smart_str_free_ex(&raw mut escaped_string, false_0 != 0);
        }
        IS_ARRAY => {
            fprintf(
                stderr,
                b" array(...)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _ => {
            fprintf(
                stderr,
                b" zval(type=%d)\0" as *const u8 as *const ::core::ffi::c_char,
                zval_get_type(zv) as ::core::ffi::c_int,
            );
        }
    };
}
unsafe extern "C" fn zend_dump_class_fetch_type(mut fetch_type: uint32_t) {
    match fetch_type & ZEND_FETCH_CLASS_MASK as uint32_t {
        1 => {
            fprintf(
                stderr,
                b" (self)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        2 => {
            fprintf(
                stderr,
                b" (parent)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        3 => {
            fprintf(
                stderr,
                b" (static)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        4 => {
            fprintf(
                stderr,
                b" (auto)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        5 => {
            fprintf(
                stderr,
                b" (interface)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        6 => {
            fprintf(
                stderr,
                b" (trait)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    if crate::zend_type_core::flags_any_set(fetch_type, ZEND_FETCH_CLASS_NO_AUTOLOAD as uint32_t) {
        fprintf(
            stderr,
            b" (no-autoload)\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(fetch_type, ZEND_FETCH_CLASS_SILENT as uint32_t) {
        fprintf(
            stderr,
            b" (silent)\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(fetch_type, ZEND_FETCH_CLASS_EXCEPTION as uint32_t) {
        fprintf(
            stderr,
            b" (exception)\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn zend_dump_unused_op(
    mut opline: *const zend_op,
    mut op: znode_op,
    mut flags: uint32_t,
) {
    if ZEND_VM_OP_NUM as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        fprintf(
            stderr,
            b" %u\0" as *const u8 as *const ::core::ffi::c_char,
            op.num,
        );
    } else if ZEND_VM_OP_TRY_CATCH as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        if op.num != -(1 as ::core::ffi::c_int) as uint32_t {
            fprintf(
                stderr,
                b" try-catch(%u)\0" as *const u8 as *const ::core::ffi::c_char,
                op.num,
            );
        }
    } else if ZEND_VM_OP_LOOP_END as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FREE_ON_RETURN as uint32_t) {
            fprintf(
                stderr,
                b" loop-end(+%u)\0" as *const u8 as *const ::core::ffi::c_char,
                op.num,
            );
        }
    } else if ZEND_VM_OP_THIS as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        fprintf(
            stderr,
            b" THIS\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if ZEND_VM_OP_NEXT as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        fprintf(
            stderr,
            b" NEXT\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if ZEND_VM_OP_CLASS_FETCH as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        zend_dump_class_fetch_type(op.num);
    } else if ZEND_VM_OP_CONSTRUCTOR as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        fprintf(
            stderr,
            b" CONSTRUCTOR\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if ZEND_VM_OP_CONST_FETCH as uint32_t == flags & ZEND_VM_OP_MASK as uint32_t {
        if crate::zend_type_core::flags_any_set(op.num, IS_CONSTANT_UNQUALIFIED_IN_NAMESPACE as uint32_t) {
            fprintf(
                stderr,
                b" (unqualified-in-namespace)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_var(
    mut op_array: *const zend_op_array,
    mut var_type: uint8_t,
    mut var_num: uint32_t,
) {
    if var_type as ::core::ffi::c_int == IS_CV && var_num < (*op_array).last_var as uint32_t {
        fprintf(
            stderr,
            b"CV%d($%s)\0" as *const u8 as *const ::core::ffi::c_char,
            var_num,
            &raw mut (**(*op_array).vars.offset(var_num as isize)).val as *mut ::core::ffi::c_char,
        );
    } else if var_type as ::core::ffi::c_int == IS_VAR {
        fprintf(
            stderr,
            b"V%d\0" as *const u8 as *const ::core::ffi::c_char,
            var_num,
        );
    } else if var_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) == IS_TMP_VAR {
        fprintf(
            stderr,
            b"T%d\0" as *const u8 as *const ::core::ffi::c_char,
            var_num,
        );
    } else {
        fprintf(
            stderr,
            b"X%d\0" as *const u8 as *const ::core::ffi::c_char,
            var_num,
        );
    };
}
unsafe extern "C" fn zend_dump_range(mut r: *const zend_ssa_range) {
    if crate::zend_type_core::value_is_nonzero((*r).underflow as ::core::ffi::c_int) && crate::zend_type_core::value_is_nonzero((*r).overflow as ::core::ffi::c_int) {
        return;
    }
    fprintf(
        stderr,
        b" RANGE[\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*r).underflow {
        fprintf(stderr, b"--..\0" as *const u8 as *const ::core::ffi::c_char);
    } else if (*r).min == ZEND_LONG_MIN as zend_long {
        fprintf(
            stderr,
            b"MIN..\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        fprintf(
            stderr,
            b"%ld..\0" as *const u8 as *const ::core::ffi::c_char,
            (*r).min,
        );
    }
    if (*r).overflow {
        fprintf(stderr, b"++]\0" as *const u8 as *const ::core::ffi::c_char);
    } else if (*r).max == ZEND_LONG_MAX as zend_long {
        fprintf(stderr, b"MAX]\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        fprintf(
            stderr,
            b"%ld]\0" as *const u8 as *const ::core::ffi::c_char,
            (*r).max,
        );
    };
}
unsafe extern "C" fn zend_dump_type_info(
    mut info: uint32_t,
    mut ce: *mut zend_class_entry,
    mut is_instanceof: ::core::ffi::c_int,
    mut dump_flags: uint32_t,
) {
    let mut first: bool = 1 as ::core::ffi::c_int != 0;
    fprintf(stderr, b" [\0" as *const u8 as *const ::core::ffi::c_char);
    if crate::zend_type_core::flags_any_set(info, MAY_BE_GUARD as uint32_t) {
        fprintf(stderr, b"!\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if crate::zend_type_core::flags_any_set(info, MAY_BE_UNDEF as uint32_t) {
        if first {
            first = 0 as ::core::ffi::c_int != 0;
        } else {
            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(
            stderr,
            b"undef\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(info, MAY_BE_INDIRECT as uint32_t) {
        if first {
            first = 0 as ::core::ffi::c_int != 0;
        } else {
            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(stderr, b"ind\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if crate::zend_type_core::flags_any_set(info, MAY_BE_REF as uint32_t) {
        if first {
            first = 0 as ::core::ffi::c_int != 0;
        } else {
            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(stderr, b"ref\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_RC_INFERENCE as uint32_t) {
        if crate::zend_type_core::flags_any_set(info, MAY_BE_RC1 as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"rc1\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_RCN as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"rcn\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if crate::zend_type_core::flags_any_set(info, MAY_BE_CLASS as uint32_t) {
        if first {
            first = 0 as ::core::ffi::c_int != 0;
        } else {
            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(
            stderr,
            b"class\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if crate::zend_type_core::ptr_is_present(ce.is_null()) {
            if crate::zend_type_core::value_is_nonzero(is_instanceof) {
                fprintf(
                    stderr,
                    b" (instanceof %s)\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    stderr,
                    b" (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                );
            }
        }
    } else if info & MAY_BE_ANY as uint32_t == MAY_BE_ANY as uint32_t {
        if first {
            first = 0 as ::core::ffi::c_int != 0;
        } else {
            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(stderr, b"any\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        if crate::zend_type_core::flags_any_set(info, MAY_BE_NULL as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"null\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_FALSE as uint32_t) && crate::zend_type_core::flags_any_set(info, MAY_BE_TRUE as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"bool\0" as *const u8 as *const ::core::ffi::c_char);
        } else if crate::zend_type_core::flags_any_set(info, MAY_BE_FALSE as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set(info, MAY_BE_TRUE as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"true\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_LONG as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(stderr, b"long\0" as *const u8 as *const ::core::ffi::c_char);
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_DOUBLE as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"double\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_STRING as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"string\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            if crate::zend_type_core::flags_any_set(info, MAY_BE_PACKED_GUARD as uint32_t) {
                fprintf(stderr, b"!\0" as *const u8 as *const ::core::ffi::c_char);
            }
            if info & MAY_BE_ARRAY_KEY_ANY as uint32_t == MAY_BE_ARRAY_EMPTY as uint32_t {
                fprintf(
                    stderr,
                    b"empty \0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if info & MAY_BE_ARRAY_KEY_ANY as uint32_t == MAY_BE_ARRAY_PACKED as uint32_t {
                fprintf(
                    stderr,
                    b"packed \0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if info & (MAY_BE_ARRAY_NUMERIC_HASH | MAY_BE_ARRAY_KEY_STRING) as uint32_t != 0
                && info & (MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_EMPTY) as uint32_t == 0
            {
                fprintf(
                    stderr,
                    b"hash \0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if info & MAY_BE_ARRAY_KEY_ANY as uint32_t != MAY_BE_ARRAY_KEY_ANY as uint32_t
                && crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_KEY_ANY as uint32_t)
            {
                let mut afirst: bool = 1 as ::core::ffi::c_int != 0;
                fprintf(stderr, b"[\0" as *const u8 as *const ::core::ffi::c_char);
                if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_EMPTY as uint32_t) {
                    if afirst {
                        afirst = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(
                        stderr,
                        b"empty\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_PACKED as uint32_t) {
                    if afirst {
                        afirst = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(
                        stderr,
                        b"packed\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                if info & (MAY_BE_ARRAY_NUMERIC_HASH | MAY_BE_ARRAY_KEY_STRING) as uint32_t != 0 {
                    if afirst {
                        afirst = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(stderr, b"hash\0" as *const u8 as *const ::core::ffi::c_char);
                }
                fprintf(stderr, b"] \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"array\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if info & (MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING) as uint32_t != 0 as uint32_t
                && (crate::zend_type_core::flags_are_clear(info, MAY_BE_ARRAY_KEY_LONG as uint32_t)
                    || crate::zend_type_core::flags_are_clear(info, MAY_BE_ARRAY_KEY_STRING as uint32_t))
            {
                let mut afirst_0: bool = 1 as ::core::ffi::c_int != 0;
                fprintf(stderr, b" [\0" as *const u8 as *const ::core::ffi::c_char);
                if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_KEY_LONG as uint32_t) {
                    if afirst_0 {
                        afirst_0 = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(stderr, b"long\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_KEY_STRING as uint32_t) {
                    if afirst_0 {
                        afirst_0 = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(
                        stderr,
                        b"string\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                fprintf(stderr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
            }
            if info & (MAY_BE_ARRAY_OF_ANY | MAY_BE_ARRAY_OF_REF) as uint32_t != 0 {
                let mut afirst_1: bool = 1 as ::core::ffi::c_int != 0;
                fprintf(
                    stderr,
                    b" of [\0" as *const u8 as *const ::core::ffi::c_char,
                );
                if info & MAY_BE_ARRAY_OF_ANY as uint32_t == MAY_BE_ARRAY_OF_ANY as uint32_t {
                    if afirst_1 {
                        afirst_1 = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(stderr, b"any\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_NULL as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(stderr, b"null\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_FALSE as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"false\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_TRUE as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(stderr, b"true\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_LONG as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(stderr, b"long\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_DOUBLE as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"double\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_STRING as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"string\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_ARRAY as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"array\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_OBJECT as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"object\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_RESOURCE as uint32_t) {
                        if afirst_1 {
                            afirst_1 = 0 as ::core::ffi::c_int != 0;
                        } else {
                            fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        fprintf(
                            stderr,
                            b"resource\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                }
                if crate::zend_type_core::flags_any_set(info, MAY_BE_ARRAY_OF_REF as uint32_t) {
                    if afirst_1 {
                        afirst_1 = 0 as ::core::ffi::c_int != 0;
                    } else {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    fprintf(stderr, b"ref\0" as *const u8 as *const ::core::ffi::c_char);
                }
                fprintf(stderr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_OBJECT as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"object\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                if crate::zend_type_core::value_is_nonzero(is_instanceof) {
                    fprintf(
                        stderr,
                        b" (instanceof %s)\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                } else {
                    fprintf(
                        stderr,
                        b" (%s)\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
        if crate::zend_type_core::flags_any_set(info, MAY_BE_RESOURCE as uint32_t) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                stderr,
                b"resource\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    fprintf(stderr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn zend_dump_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
    mut dump_flags: uint32_t,
) {
    zend_dump_type_info(
        (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0,
        (*(*ssa).var_info.offset(ssa_var_num as isize)).ce,
        if !(*(*ssa).var_info.offset(ssa_var_num as isize)).ce.is_null() {
            (*(*ssa).var_info.offset(ssa_var_num as isize)).is_instanceof() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        },
        dump_flags,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_ssa_var(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
    mut var_type: uint8_t,
    mut var_num: uint32_t,
    mut dump_flags: uint32_t,
) {
    if ssa_var_num >= 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"#%d.\0" as *const u8 as *const ::core::ffi::c_char,
            ssa_var_num,
        );
    } else {
        fprintf(stderr, b"#?.\0" as *const u8 as *const ::core::ffi::c_char);
    }
    zend_dump_var(
        op_array,
        (if var_num < (*op_array).last_var as uint32_t {
            IS_CV
        } else {
            var_type as ::core::ffi::c_int
        }) as uint8_t,
        var_num,
    );
    if ssa_var_num >= 0 as ::core::ffi::c_int && crate::zend_type_core::ptr_is_present((*ssa).vars.is_null()) {
        if (*(*ssa).vars.offset(ssa_var_num as isize)).no_val() {
            fprintf(
                stderr,
                b" NOVAL\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if (*(*ssa).vars.offset(ssa_var_num as isize)).escape_state() as ::core::ffi::c_int
            == ESCAPE_STATE_NO_ESCAPE as ::core::ffi::c_int
        {
            fprintf(
                stderr,
                b" NOESC\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
            zend_dump_ssa_var_info(ssa, ssa_var_num, dump_flags);
            if (*(*ssa).var_info.offset(ssa_var_num as isize)).has_range() {
                zend_dump_range(&raw mut (*(*ssa).var_info.offset(ssa_var_num as isize)).range);
            }
        }
    }
}
unsafe extern "C" fn zend_dump_type_constraint(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut constraint: *const zend_ssa_type_constraint,
    mut dump_flags: uint32_t,
) {
    fprintf(
        stderr,
        b" TYPE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_dump_type_info(
        (*constraint).type_mask,
        (*constraint).ce,
        1 as ::core::ffi::c_int,
        dump_flags,
    );
}
unsafe extern "C" fn zend_dump_range_constraint(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut r: *const zend_ssa_range_constraint,
    mut dump_flags: uint32_t,
) {
    if crate::zend_type_core::value_is_nonzero((*r).range.underflow as ::core::ffi::c_int)
        && crate::zend_type_core::value_is_nonzero((*r).range.overflow as ::core::ffi::c_int)
    {
        return;
    }
    fprintf(
        stderr,
        b" RANGE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::value_is_nonzero((*r).negative as u64) {
        fprintf(stderr, b"~\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fprintf(stderr, b"[\0" as *const u8 as *const ::core::ffi::c_char);
    if (*r).range.underflow {
        fprintf(
            stderr,
            b"-- .. \0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if (*r).min_ssa_var >= 0 as ::core::ffi::c_int {
        zend_dump_ssa_var(
            op_array,
            ssa,
            (*r).min_ssa_var,
            (if (*r).min_var < (*op_array).last_var {
                IS_CV
            } else {
                0 as ::core::ffi::c_int
            }) as uint8_t,
            (*r).min_var as uint32_t,
            dump_flags,
        );
        if crate::zend_type_core::value_is_positive((*r).range.min) {
            fprintf(
                stderr,
                b" + %ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*r).range.min,
            );
        } else if crate::zend_type_core::value_is_negative((*r).range.min) {
            fprintf(
                stderr,
                b" - %ld\0" as *const u8 as *const ::core::ffi::c_char,
                -(*r).range.min,
            );
        }
        fprintf(stderr, b" .. \0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        fprintf(
            stderr,
            b"%ld .. \0" as *const u8 as *const ::core::ffi::c_char,
            (*r).range.min,
        );
    }
    if (*r).range.overflow {
        fprintf(stderr, b"++]\0" as *const u8 as *const ::core::ffi::c_char);
    } else if (*r).max_ssa_var >= 0 as ::core::ffi::c_int {
        zend_dump_ssa_var(
            op_array,
            ssa,
            (*r).max_ssa_var,
            (if (*r).max_var < (*op_array).last_var {
                IS_CV
            } else {
                0 as ::core::ffi::c_int
            }) as uint8_t,
            (*r).max_var as uint32_t,
            dump_flags,
        );
        if crate::zend_type_core::value_is_positive((*r).range.max) {
            fprintf(
                stderr,
                b" + %ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*r).range.max,
            );
        } else if crate::zend_type_core::value_is_negative((*r).range.max) {
            fprintf(
                stderr,
                b" - %ld\0" as *const u8 as *const ::core::ffi::c_char,
                -(*r).range.max,
            );
        }
        fprintf(stderr, b"]\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        fprintf(
            stderr,
            b"%ld]\0" as *const u8 as *const ::core::ffi::c_char,
            (*r).range.max,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_op(
    mut op_array: *const zend_op_array,
    mut b: *const zend_basic_block,
    mut opline: *const zend_op,
    mut dump_flags: uint32_t,
    mut ssa: *const zend_ssa,
    mut ssa_op: *const zend_ssa_op,
) {
    let mut name: *const ::core::ffi::c_char = zend_get_opcode_name((*opline).opcode);
    let mut flags: uint32_t = zend_get_opcode_flags((*opline).opcode);
    let mut n: uint32_t = 0 as uint32_t;
    if crate::zend_type_core::ptr_is_absent(ssa_op.is_null()) || (*ssa_op).result_use < 0 as ::core::ffi::c_int {
        if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) && (*ssa_op).result_def >= 0 as ::core::ffi::c_int {
                let mut ssa_var_num: ::core::ffi::c_int = (*ssa_op).result_def;
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    ssa_var_num,
                    (*opline).result_type,
                    ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    dump_flags,
                );
            } else {
                zend_dump_var(
                    op_array,
                    (*opline).result_type,
                    ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            fprintf(stderr, b" = \0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if crate::zend_type_core::ptr_is_present(name.is_null()) {
        fprintf(
            stderr,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            name.offset(5 as ::core::ffi::c_int as isize),
        );
    } else {
        fprintf(
            stderr,
            b"OP_%d\0" as *const u8 as *const ::core::ffi::c_char,
            (*opline).opcode as ::core::ffi::c_int,
        );
    }
    if (*opline).opcode as ::core::ffi::c_int >= ZEND_FRAMELESS_ICALL_0
        && (*opline).opcode as ::core::ffi::c_int <= ZEND_FRAMELESS_ICALL_3
    {
        let mut func: *mut zend_function =
            *zend_flf_functions.offset((*opline).extended_value as isize);
        fprintf(
            stderr,
            b"(%s)\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*(*func).common.function_name).val as *mut ::core::ffi::c_char,
        );
    }
    if ZEND_VM_EXT_NUM as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        fprintf(
            stderr,
            b" %u\0" as *const u8 as *const ::core::ffi::c_char,
            (*opline).extended_value,
        );
    } else if ZEND_VM_EXT_OP as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        fprintf(
            stderr,
            b" (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            zend_get_opcode_name((*opline).extended_value as uint8_t)
                .offset(5 as ::core::ffi::c_int as isize),
        );
    } else if ZEND_VM_EXT_TYPE as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        match (*opline).extended_value {
            1 => {
                fprintf(
                    stderr,
                    b" (null)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    stderr,
                    b" (false)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            3 => {
                fprintf(
                    stderr,
                    b" (true)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    stderr,
                    b" (long)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            5 => {
                fprintf(
                    stderr,
                    b" (double)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            6 => {
                fprintf(
                    stderr,
                    b" (string)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            7 => {
                fprintf(
                    stderr,
                    b" (array)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            8 => {
                fprintf(
                    stderr,
                    b" (object)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            9 => {
                fprintf(
                    stderr,
                    b" (resource)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            18 => {
                fprintf(
                    stderr,
                    b" (bool)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            12 => {
                fprintf(
                    stderr,
                    b" (callable)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            14 => {
                fprintf(
                    stderr,
                    b" (void)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            17 => {
                fprintf(
                    stderr,
                    b" (never)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                fprintf(
                    stderr,
                    b" (???)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    } else if ZEND_VM_EXT_TYPE_MASK as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        match (*opline).extended_value {
            2 => {
                fprintf(
                    stderr,
                    b" (null)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    stderr,
                    b" (false)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            8 => {
                fprintf(
                    stderr,
                    b" (true)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            16 => {
                fprintf(
                    stderr,
                    b" (long)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            32 => {
                fprintf(
                    stderr,
                    b" (double)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            64 => {
                fprintf(
                    stderr,
                    b" (string)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            128 => {
                fprintf(
                    stderr,
                    b" (array)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            256 => {
                fprintf(
                    stderr,
                    b" (object)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            512 => {
                fprintf(
                    stderr,
                    b" (resource)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            12 => {
                fprintf(
                    stderr,
                    b" (bool)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                fprintf(
                    stderr,
                    b" TYPE\0" as *const u8 as *const ::core::ffi::c_char,
                );
                zend_dump_type_info(
                    (*opline).extended_value,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    0 as ::core::ffi::c_int,
                    dump_flags,
                );
            }
        }
    } else if ZEND_VM_EXT_EVAL as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        match (*opline).extended_value {
            1 => {
                fprintf(
                    stderr,
                    b" (eval)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            2 => {
                fprintf(
                    stderr,
                    b" (include)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            4 => {
                fprintf(
                    stderr,
                    b" (include_once)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            8 => {
                fprintf(
                    stderr,
                    b" (require)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            16 => {
                fprintf(
                    stderr,
                    b" (require_once)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                fprintf(
                    stderr,
                    b" (???)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    } else if ZEND_VM_EXT_SRC as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        if (*opline).extended_value == ZEND_RETURNS_VALUE as uint32_t {
            fprintf(
                stderr,
                b" (value)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_RETURNS_FUNCTION as uint32_t) {
            fprintf(
                stderr,
                b" (function)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        if ZEND_VM_EXT_VAR_FETCH as uint32_t & flags != 0 {
            if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FETCH_GLOBAL as uint32_t) {
                fprintf(
                    stderr,
                    b" (global)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FETCH_LOCAL as uint32_t) {
                fprintf(
                    stderr,
                    b" (local)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FETCH_GLOBAL_LOCK as uint32_t) {
                fprintf(
                    stderr,
                    b" (global+lock)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        if ZEND_VM_EXT_ISSET as uint32_t & flags != 0 {
            if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_ISEMPTY as uint32_t) {
                fprintf(
                    stderr,
                    b" (isset)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    stderr,
                    b" (empty)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        if ZEND_VM_EXT_ARRAY_INIT as uint32_t & flags != 0 {
            fprintf(
                stderr,
                b" %u\0" as *const u8 as *const ::core::ffi::c_char,
                (*opline).extended_value >> ZEND_ARRAY_SIZE_SHIFT,
            );
            if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_ARRAY_NOT_PACKED as uint32_t) {
                fprintf(
                    stderr,
                    b" (packed)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        if ZEND_VM_EXT_REF as uint32_t & flags != 0 {
            if crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_ARRAY_ELEMENT_REF as uint32_t) {
                fprintf(
                    stderr,
                    b" (ref)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        if (ZEND_VM_EXT_DIM_WRITE | ZEND_VM_EXT_FETCH_REF) as uint32_t & flags != 0 {
            let mut obj_flags: uint32_t =
                (*opline).extended_value & ZEND_FETCH_OBJ_FLAGS as uint32_t;
            if obj_flags == ZEND_FETCH_REF as uint32_t {
                fprintf(
                    stderr,
                    b" (ref)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if obj_flags == ZEND_FETCH_DIM_WRITE as uint32_t {
                fprintf(
                    stderr,
                    b" (dim write)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        zend_dump_const(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op1.constant as isize)
            },
        );
    } else if (*opline).op1_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
            let mut ssa_var_num_0: ::core::ffi::c_int = (*ssa_op).op1_use;
            if ssa_var_num_0 >= 0 as ::core::ffi::c_int {
                fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    ssa_var_num_0,
                    (*opline).op1_type,
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    dump_flags,
                );
            } else if (*ssa_op).op1_def < 0 as ::core::ffi::c_int {
                fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_var(
                    op_array,
                    (*opline).op1_type,
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
        } else {
            fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
            zend_dump_var(
                op_array,
                (*opline).op1_type,
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
            let mut ssa_var_num_1: ::core::ffi::c_int = (*ssa_op).op1_def;
            if ssa_var_num_1 >= 0 as ::core::ffi::c_int {
                fprintf(stderr, b" -> \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    ssa_var_num_1,
                    (*opline).op1_type,
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    dump_flags,
                );
            }
        }
    } else {
        let mut op1_flags: uint32_t = flags & 0xff as uint32_t;
        if ZEND_VM_OP_JMP_ADDR as uint32_t == op1_flags & ZEND_VM_OP_MASK as uint32_t {
            if crate::zend_type_core::ptr_is_present(b.is_null()) {
                let fresh0 = n;
                n = n.wrapping_add(1);
                fprintf(
                    stderr,
                    b" BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*b).successors.offset(fresh0 as isize),
                );
            } else {
                fprintf(
                    stderr,
                    b" %04u\0" as *const u8 as *const ::core::ffi::c_char,
                    ((opline as *mut ::core::ffi::c_char)
                        .offset((*opline).op1.jmp_offset as ::core::ffi::c_int as isize)
                        as *mut zend_op)
                        .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as uint32_t,
                );
            }
        } else {
            zend_dump_unused_op(opline, (*opline).op1, op1_flags);
        }
    }
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        let mut op: *mut zval = if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
            (opline as *mut ::core::ffi::c_char).offset((*opline).op2.constant as int32_t as isize)
                as *mut zval
        } else {
            (*op_array).literals.offset((*opline).op2.constant as isize)
        };
        if (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
            || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
            || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
        {
            let mut jumptable: *mut HashTable = (*op).value.arr as *mut HashTable;
            let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut num_key: zend_ulong = 0;
            let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut __ht: *const HashTable = jumptable;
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
            while crate::zend_type_core::value_is_positive(_count) {
                let mut _z: *mut zval = __z;
                if crate::zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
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
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    num_key = __h;
                    key = __key;
                    zv = _z;
                    if crate::zend_type_core::ptr_is_present(key.is_null()) {
                        fprintf(
                            stderr,
                            b" \"%s\":\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut (*key).val as *mut ::core::ffi::c_char,
                        );
                    } else {
                        fprintf(
                            stderr,
                            b" %ld:\0" as *const u8 as *const ::core::ffi::c_char,
                            num_key,
                        );
                    }
                    if crate::zend_type_core::ptr_is_present(b.is_null()) {
                        let fresh1 = n;
                        n = n.wrapping_add(1);
                        fprintf(
                            stderr,
                            b" BB%d,\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*b).successors.offset(fresh1 as isize),
                        );
                    } else {
                        fprintf(
                            stderr,
                            b" %04u,\0" as *const u8 as *const ::core::ffi::c_char,
                            ((opline as *mut ::core::ffi::c_char)
                                .offset((*zv).value.lval as ::core::ffi::c_int as isize)
                                as *mut zend_op)
                                .offset_from((*op_array).opcodes)
                                as ::core::ffi::c_long as uint32_t,
                        );
                    }
                }
                _count = _count.wrapping_sub(1);
            }
            fprintf(
                stderr,
                b" default:\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            zend_dump_const(op);
        }
    } else if (*opline).op2_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
        if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
            let mut ssa_var_num_2: ::core::ffi::c_int = (*ssa_op).op2_use;
            if ssa_var_num_2 >= 0 as ::core::ffi::c_int {
                fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    ssa_var_num_2,
                    (*opline).op2_type,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    dump_flags,
                );
            } else if (*ssa_op).op2_def < 0 as ::core::ffi::c_int {
                fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_var(
                    op_array,
                    (*opline).op2_type,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
        } else {
            fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
            zend_dump_var(
                op_array,
                (*opline).op2_type,
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t,
            );
        }
        if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
            let mut ssa_var_num_3: ::core::ffi::c_int = (*ssa_op).op2_def;
            if ssa_var_num_3 >= 0 as ::core::ffi::c_int {
                fprintf(stderr, b" -> \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    ssa_var_num_3,
                    (*opline).op2_type,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    dump_flags,
                );
            }
        }
    } else {
        let mut op2_flags: uint32_t = flags >> 8 as ::core::ffi::c_int & 0xff as uint32_t;
        if ZEND_VM_OP_JMP_ADDR as uint32_t == op2_flags & ZEND_VM_OP_MASK as uint32_t {
            if (*opline).opcode as ::core::ffi::c_int != ZEND_CATCH
                || crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t)
            {
                if crate::zend_type_core::ptr_is_present(b.is_null()) {
                    let fresh2 = n;
                    n = n.wrapping_add(1);
                    fprintf(
                        stderr,
                        b" BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*b).successors.offset(fresh2 as isize),
                    );
                } else {
                    fprintf(
                        stderr,
                        b" %04u\0" as *const u8 as *const ::core::ffi::c_char,
                        ((opline as *mut ::core::ffi::c_char)
                            .offset((*opline).op2.jmp_offset as ::core::ffi::c_int as isize)
                            as *mut zend_op)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as uint32_t,
                    );
                }
            }
        } else {
            zend_dump_unused_op(opline, (*opline).op2, op2_flags);
        }
    }
    if ZEND_VM_EXT_JMP_ADDR as uint32_t == flags & ZEND_VM_EXT_MASK as uint32_t {
        if crate::zend_type_core::ptr_is_present(b.is_null()) {
            let fresh3 = n;
            n = n.wrapping_add(1);
            fprintf(
                stderr,
                b" BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                *(*b).successors.offset(fresh3 as isize),
            );
        } else {
            fprintf(
                stderr,
                b" %04u\0" as *const u8 as *const ::core::ffi::c_char,
                ((opline as *mut ::core::ffi::c_char)
                    .offset((*opline).extended_value as ::core::ffi::c_int as isize)
                    as *mut zend_op)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as uint32_t,
            );
        }
    }
    if (*opline).result_type as ::core::ffi::c_int == IS_CONST {
        zend_dump_const(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).result.constant as int32_t as isize)
                    as *mut zval
            } else {
                (*op_array)
                    .literals
                    .offset((*opline).result.constant as isize)
            },
        );
    } else if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) && (*ssa_op).result_use >= 0 as ::core::ffi::c_int {
        if (*opline).result_type as ::core::ffi::c_int & (IS_CV | IS_VAR | IS_TMP_VAR) != 0 {
            if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
                let mut ssa_var_num_4: ::core::ffi::c_int = (*ssa_op).result_use;
                if ssa_var_num_4 >= 0 as ::core::ffi::c_int {
                    fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_dump_ssa_var(
                        op_array,
                        ssa,
                        ssa_var_num_4,
                        (*opline).result_type,
                        ((*opline).result.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t,
                        dump_flags,
                    );
                }
            } else {
                fprintf(stderr, b" \0" as *const u8 as *const ::core::ffi::c_char);
                zend_dump_var(
                    op_array,
                    (*opline).result_type,
                    ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if crate::zend_type_core::ptr_is_present(ssa_op.is_null()) {
                let mut ssa_var_num_5: ::core::ffi::c_int = (*ssa_op).result_def;
                if ssa_var_num_5 >= 0 as ::core::ffi::c_int {
                    fprintf(stderr, b" -> \0" as *const u8 as *const ::core::ffi::c_char);
                    zend_dump_ssa_var(
                        op_array,
                        ssa,
                        ssa_var_num_5,
                        (*opline).result_type,
                        ((*opline).result.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t,
                        dump_flags,
                    );
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_op_line(
    mut op_array: *const zend_op_array,
    mut b: *const zend_basic_block,
    mut opline: *const zend_op,
    mut dump_flags: uint32_t,
    mut data: *const ::core::ffi::c_void,
) {
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ssa: *const zend_ssa = ::core::ptr::null::<zend_ssa>();
    let mut ssa_op: *mut zend_ssa_op = ::core::ptr::null_mut::<zend_ssa_op>();
    if crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_LINE_NUMBERS as uint32_t) {
        fprintf(
            stderr,
            b"L%04u \0" as *const u8 as *const ::core::ffi::c_char,
            (*opline).lineno,
        );
    }
    len = fprintf(
        stderr,
        b"%04u\0" as *const u8 as *const ::core::ffi::c_char,
        opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t,
    );
    fprintf(
        stderr,
        b"%*c\0" as *const u8 as *const ::core::ffi::c_char,
        5 as ::core::ffi::c_int - len,
        ' ' as i32,
    );
    if crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_SSA as uint32_t) {
        ssa = data as *const zend_ssa;
        if crate::zend_type_core::ptr_is_present(ssa.is_null()) && crate::zend_type_core::ptr_is_present((*ssa).ops.is_null()) {
            ssa_op = (*ssa)
                .ops
                .offset(opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize)
                as *mut zend_ssa_op;
        }
    }
    zend_dump_op(op_array, b, opline, dump_flags, ssa, ssa_op);
    fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn zend_dump_block_info(
    mut cfg: *const zend_cfg,
    mut n: ::core::ffi::c_int,
    mut dump_flags: uint32_t,
) {
    let mut b: *mut zend_basic_block = (*cfg).blocks.offset(n as isize);
    if n > 0 as ::core::ffi::c_int {
        fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fprintf(
        stderr,
        b"BB%d:\n     ;\0" as *const u8 as *const ::core::ffi::c_char,
        n,
    );
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_START as uint32_t) {
        fprintf(
            stderr,
            b" start\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_RECV_ENTRY as uint32_t) {
        fprintf(
            stderr,
            b" recv\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_FOLLOW as uint32_t) {
        fprintf(
            stderr,
            b" follow\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_TARGET as uint32_t) {
        fprintf(
            stderr,
            b" target\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_EXIT as uint32_t) {
        fprintf(
            stderr,
            b" exit\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*b).flags & (ZEND_BB_ENTRY | ZEND_BB_RECV_ENTRY) as uint32_t != 0 {
        fprintf(
            stderr,
            b" entry\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_TRY as uint32_t) {
        fprintf(stderr, b" try\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_CATCH as uint32_t) {
        fprintf(
            stderr,
            b" catch\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_FINALLY as uint32_t) {
        fprintf(
            stderr,
            b" finally\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_FINALLY_END as uint32_t) {
        fprintf(
            stderr,
            b" finally_end\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_are_clear(dump_flags, ZEND_DUMP_HIDE_UNREACHABLE as uint32_t)
        && crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t)
    {
        fprintf(
            stderr,
            b" unreachable\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_UNREACHABLE_FREE as uint32_t) {
        fprintf(
            stderr,
            b" unreachable_free\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_LOOP_HEADER as uint32_t) {
        fprintf(
            stderr,
            b" loop_header\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_IRREDUCIBLE_LOOP as uint32_t) {
        fprintf(
            stderr,
            b" irreducible\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::value_is_nonzero((*b).len) {
        fprintf(
            stderr,
            b" lines=[%d-%d]\0" as *const u8 as *const ::core::ffi::c_char,
            (*b).start,
            (*b).start
                .wrapping_add((*b).len)
                .wrapping_sub(1 as uint32_t),
        );
    } else {
        fprintf(
            stderr,
            b" empty\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    if crate::zend_type_core::value_is_nonzero((*b).predecessors_count) {
        let mut p: *mut ::core::ffi::c_int =
            (*cfg).predecessors.offset((*b).predecessor_offset as isize);
        let mut end: *mut ::core::ffi::c_int = p.offset((*b).predecessors_count as isize);
        fprintf(
            stderr,
            b"     ; from=(BB%d\0" as *const u8 as *const ::core::ffi::c_char,
            *p,
        );
        p = p.offset(1);
        while p < end {
            fprintf(
                stderr,
                b", BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                *p,
            );
            p = p.offset(1);
        }
        fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if (*b).successors_count > 0 as ::core::ffi::c_int {
        let mut s: ::core::ffi::c_int = 0;
        fprintf(
            stderr,
            b"     ; to=(BB%d\0" as *const u8 as *const ::core::ffi::c_char,
            *(*b).successors.offset(0 as ::core::ffi::c_int as isize),
        );
        s = 1 as ::core::ffi::c_int;
        while s < (*b).successors_count {
            fprintf(
                stderr,
                b", BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                *(*b).successors.offset(s as isize),
            );
            s += 1;
        }
        fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if (*b).idom >= 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"     ; idom=BB%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*b).idom,
        );
    }
    if (*b).level >= 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"     ; level=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*b).level,
        );
    }
    if (*b).loop_header >= 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"     ; loop_header=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            (*b).loop_header,
        );
    }
    if (*b).children >= 0 as ::core::ffi::c_int {
        let mut j: ::core::ffi::c_int = (*b).children;
        fprintf(
            stderr,
            b"     ; children=(BB%d\0" as *const u8 as *const ::core::ffi::c_char,
            j,
        );
        j = (*(*cfg).blocks.offset(j as isize)).next_child;
        while j >= 0 as ::core::ffi::c_int {
            fprintf(
                stderr,
                b", BB%d\0" as *const u8 as *const ::core::ffi::c_char,
                j,
            );
            j = (*(*cfg).blocks.offset(j as isize)).next_child;
        }
        fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn zend_dump_block_header(
    mut cfg: *const zend_cfg,
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut n: ::core::ffi::c_int,
    mut dump_flags: uint32_t,
) {
    zend_dump_block_info(cfg, n, dump_flags);
    if crate::zend_type_core::ptr_is_present(ssa.is_null())
        && crate::zend_type_core::ptr_is_present((*ssa).blocks.is_null())
        && !(*(*ssa).blocks.offset(n as isize)).phis.is_null()
    {
        let mut p: *mut zend_ssa_phi = (*(*ssa).blocks.offset(n as isize)).phis;
        loop {
            let mut j: ::core::ffi::c_int = 0;
            fprintf(
                stderr,
                b"     \0" as *const u8 as *const ::core::ffi::c_char,
            );
            zend_dump_ssa_var(
                op_array,
                ssa,
                (*p).ssa_var,
                0 as uint8_t,
                (*p).var as uint32_t,
                dump_flags,
            );
            if (*p).pi < 0 as ::core::ffi::c_int {
                fprintf(
                    stderr,
                    b" = Phi(\0" as *const u8 as *const ::core::ffi::c_char,
                );
                j = 0 as ::core::ffi::c_int;
                while j < (*(*cfg).blocks.offset(n as isize)).predecessors_count {
                    if j > 0 as ::core::ffi::c_int {
                        fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    zend_dump_ssa_var(
                        op_array,
                        ssa,
                        *(*p).sources.offset(j as isize),
                        0 as uint8_t,
                        (*p).var as uint32_t,
                        dump_flags,
                    );
                    j += 1;
                }
                fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
            } else {
                fprintf(
                    stderr,
                    b" = Pi<BB%d>(\0" as *const u8 as *const ::core::ffi::c_char,
                    (*p).pi,
                );
                zend_dump_ssa_var(
                    op_array,
                    ssa,
                    *(*p).sources.offset(0 as ::core::ffi::c_int as isize),
                    0 as uint8_t,
                    (*p).var as uint32_t,
                    dump_flags,
                );
                fprintf(stderr, b" &\0" as *const u8 as *const ::core::ffi::c_char);
                if (*p).has_range_constraint {
                    zend_dump_range_constraint(
                        op_array,
                        ssa,
                        &raw mut (*p).constraint.range,
                        dump_flags,
                    );
                } else {
                    zend_dump_type_constraint(
                        op_array,
                        ssa,
                        &raw mut (*p).constraint.type_0,
                        dump_flags,
                    );
                }
                fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            p = (*p).next;
            if crate::zend_type_core::ptr_is_absent(p.is_null()) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_op_array_name(mut op_array: *const zend_op_array) {
    if crate::zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        if crate::zend_type_core::ptr_is_present((*op_array).scope.is_null()) && !(*(*op_array).scope).name.is_null() {
            fprintf(
                stderr,
                b"%s::%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*(*op_array).scope).name).val as *mut ::core::ffi::c_char,
                &raw mut (*(*op_array).function_name).val as *mut ::core::ffi::c_char,
            );
        } else {
            fprintf(
                stderr,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut (*(*op_array).function_name).val as *mut ::core::ffi::c_char,
            );
        }
    } else {
        fprintf(
            stderr,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            b"$_main\0" as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_op_array(
    mut op_array: *const zend_op_array,
    mut dump_flags: uint32_t,
    mut msg: *const ::core::ffi::c_char,
    mut data: *const ::core::ffi::c_void,
) {
    let mut cfg: *const zend_cfg = ::core::ptr::null::<zend_cfg>();
    let mut ssa: *const zend_ssa = ::core::ptr::null::<zend_ssa>();
    let mut func_info: *mut zend_func_info = ::core::ptr::null_mut::<zend_func_info>();
    let mut func_flags: uint32_t = 0 as uint32_t;
    if dump_flags & (ZEND_DUMP_CFG | ZEND_DUMP_SSA) as uint32_t != 0 {
        cfg = data as *const zend_cfg;
        if crate::zend_type_core::ptr_is_absent((*cfg).blocks.is_null()) {
            data = ::core::ptr::null::<::core::ffi::c_void>();
            cfg = data as *const zend_cfg;
        }
    }
    if crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_SSA as uint32_t) {
        ssa = data as *const zend_ssa;
    }
    func_info = (*op_array).reserved[zend_func_info_rid as usize] as *mut zend_func_info;
    if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
        func_flags = (*func_info).flags;
    }
    fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    zend_dump_op_array_name(op_array);
    fprintf(
        stderr,
        b":\n     ; (lines=%d, args=%d\0" as *const u8 as *const ::core::ffi::c_char,
        (*op_array).last,
        (*op_array).num_args,
    );
    fprintf(
        stderr,
        b", vars=%d, tmps=%d\0" as *const u8 as *const ::core::ffi::c_char,
        (*op_array).last_var,
        (*op_array).T,
    );
    if crate::zend_type_core::ptr_is_present(ssa.is_null()) {
        fprintf(
            stderr,
            b", ssa_vars=%d\0" as *const u8 as *const ::core::ffi::c_char,
            (*ssa).vars_count,
        );
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_INDIRECT_VAR_ACCESS as uint32_t) {
        fprintf(
            stderr,
            b", dynamic\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_RECURSIVE as uint32_t) {
        fprintf(
            stderr,
            b", recursive\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_RECURSIVE_DIRECTLY as uint32_t) {
            fprintf(
                stderr,
                b" directly\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_RECURSIVE_INDIRECTLY as uint32_t) {
            fprintf(
                stderr,
                b" indirectly\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_IRREDUCIBLE as uint32_t) {
        fprintf(
            stderr,
            b", irreducible\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_NO_LOOPS as uint32_t) {
        fprintf(
            stderr,
            b", no_loops\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_HAS_EXTENDED_STMT as uint32_t) {
        fprintf(
            stderr,
            b", extended_stmt\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if crate::zend_type_core::flags_any_set(func_flags, ZEND_FUNC_HAS_EXTENDED_FCALL as uint32_t) {
        fprintf(
            stderr,
            b", extended_fcall\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fprintf(stderr, b")\n\0" as *const u8 as *const ::core::ffi::c_char);
    if crate::zend_type_core::ptr_is_present(msg.is_null()) {
        fprintf(
            stderr,
            b"     ; (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    }
    fprintf(
        stderr,
        b"     ; %s:%u-%u\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*(*op_array).filename).val as *mut ::core::ffi::c_char,
        (*op_array).line_start,
        (*op_array).line_end,
    );
    if crate::zend_type_core::ptr_is_present(func_info.is_null()) {
        fprintf(
            stderr,
            b"     ; return \0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_dump_type_info(
            (*func_info).return_info.type_0,
            (*func_info).return_info.ce,
            (*func_info).return_info.is_instanceof() as ::core::ffi::c_int,
            dump_flags,
        );
        zend_dump_range(&raw mut (*func_info).return_info.range);
        fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if crate::zend_type_core::ptr_is_present(ssa.is_null()) && crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
        let mut i: uint32_t = 0 as uint32_t;
        while i < (*op_array).last_var as uint32_t {
            fprintf(
                stderr,
                b"     ; \0" as *const u8 as *const ::core::ffi::c_char,
            );
            zend_dump_ssa_var(
                op_array,
                ssa,
                i as ::core::ffi::c_int,
                IS_CV as uint8_t,
                i,
                dump_flags,
            );
            fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            i = i.wrapping_add(1);
        }
    }
    if crate::zend_type_core::ptr_is_present(cfg.is_null()) {
        let mut n: ::core::ffi::c_int = 0;
        let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
        n = 0 as ::core::ffi::c_int;
        while n < (*cfg).blocks_count {
            b = (*cfg).blocks.offset(n as isize);
            if crate::zend_type_core::flags_are_clear(dump_flags, ZEND_DUMP_HIDE_UNREACHABLE as uint32_t)
                || crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t)
            {
                let mut opline: *const zend_op = ::core::ptr::null::<zend_op>();
                let mut end: *const zend_op = ::core::ptr::null::<zend_op>();
                zend_dump_block_header(cfg, op_array, ssa, n, dump_flags);
                opline = (*op_array).opcodes.offset((*b).start as isize);
                end = opline.offset((*b).len as isize);
                while opline < end {
                    zend_dump_op_line(op_array, b, opline, dump_flags, data);
                    opline = opline.offset(1);
                }
            }
            n += 1;
        }
        if crate::zend_type_core::value_is_nonzero((*op_array).last_live_range) && crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_LIVE_RANGES as uint32_t) {
            fprintf(
                stderr,
                b"LIVE RANGES:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i_0 < (*op_array).last_live_range {
                fprintf(
                    stderr,
                    b"     %u: %04u - %04u \0" as *const u8 as *const ::core::ffi::c_char,
                    (((*(*op_array).live_range.offset(i_0 as isize)).var
                        & !(7 as ::core::ffi::c_int) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    (*(*op_array).live_range.offset(i_0 as isize)).start,
                    (*(*op_array).live_range.offset(i_0 as isize)).end,
                );
                match (*(*op_array).live_range.offset(i_0 as isize)).var & ZEND_LIVE_MASK as uint32_t
                {
                    0 => {
                        fprintf(
                            stderr,
                            b"(tmp/var)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    1 => {
                        fprintf(
                            stderr,
                            b"(loop)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    2 => {
                        fprintf(
                            stderr,
                            b"(silence)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    3 => {
                        fprintf(
                            stderr,
                            b"(rope)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    4 => {
                        fprintf(
                            stderr,
                            b"(new)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    _ => {}
                }
                i_0 += 1;
            }
        }
        if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
            fprintf(
                stderr,
                b"EXCEPTION TABLE:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut i_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i_1 < (*op_array).last_try_catch {
                fprintf(
                    stderr,
                    b"        BB%u\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*cfg).map.offset(
                        (*(*op_array).try_catch_array.offset(i_1 as isize)).try_op as isize,
                    ),
                );
                if (*(*op_array).try_catch_array.offset(i_1 as isize)).catch_op != 0 {
                    fprintf(
                        stderr,
                        b", BB%u\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i_1 as isize)).catch_op as isize,
                        ),
                    );
                } else {
                    fprintf(stderr, b", -\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if (*(*op_array).try_catch_array.offset(i_1 as isize)).finally_op != 0 {
                    fprintf(
                        stderr,
                        b", BB%u\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i_1 as isize)).finally_op as isize,
                        ),
                    );
                } else {
                    fprintf(stderr, b", -\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if (*(*op_array).try_catch_array.offset(i_1 as isize)).finally_end != 0 {
                    fprintf(
                        stderr,
                        b", BB%u\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i_1 as isize)).finally_end
                                as isize,
                        ),
                    );
                } else {
                    fprintf(
                        stderr,
                        b", -\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                i_1 += 1;
            }
        }
    } else {
        let mut opline_0: *const zend_op = (*op_array).opcodes;
        let mut end_0: *const zend_op = opline_0.offset((*op_array).last as isize);
        while opline_0 < end_0 {
            zend_dump_op_line(
                op_array,
                ::core::ptr::null::<zend_basic_block>(),
                opline_0,
                dump_flags,
                data,
            );
            opline_0 = opline_0.offset(1);
        }
        if crate::zend_type_core::value_is_nonzero((*op_array).last_live_range) && crate::zend_type_core::flags_any_set(dump_flags, ZEND_DUMP_LIVE_RANGES as uint32_t) {
            fprintf(
                stderr,
                b"LIVE RANGES:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut i_2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i_2 < (*op_array).last_live_range {
                fprintf(
                    stderr,
                    b"     %u: %04u - %04u \0" as *const u8 as *const ::core::ffi::c_char,
                    (((*(*op_array).live_range.offset(i_2 as isize)).var
                        & !(7 as ::core::ffi::c_int) as uint32_t) as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                    (*(*op_array).live_range.offset(i_2 as isize)).start,
                    (*(*op_array).live_range.offset(i_2 as isize)).end,
                );
                match (*(*op_array).live_range.offset(i_2 as isize)).var & ZEND_LIVE_MASK as uint32_t
                {
                    0 => {
                        fprintf(
                            stderr,
                            b"(tmp/var)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    1 => {
                        fprintf(
                            stderr,
                            b"(loop)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    2 => {
                        fprintf(
                            stderr,
                            b"(silence)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    3 => {
                        fprintf(
                            stderr,
                            b"(rope)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    4 => {
                        fprintf(
                            stderr,
                            b"(new)\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    _ => {}
                }
                i_2 += 1;
            }
        }
        if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
            fprintf(
                stderr,
                b"EXCEPTION TABLE:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            let mut i_3: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i_3 < (*op_array).last_try_catch {
                fprintf(
                    stderr,
                    b"     %04u\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*op_array).try_catch_array.offset(i_3 as isize)).try_op,
                );
                if (*(*op_array).try_catch_array.offset(i_3 as isize)).catch_op != 0 {
                    fprintf(
                        stderr,
                        b", %04u\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*op_array).try_catch_array.offset(i_3 as isize)).catch_op,
                    );
                } else {
                    fprintf(stderr, b", -\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if (*(*op_array).try_catch_array.offset(i_3 as isize)).finally_op != 0 {
                    fprintf(
                        stderr,
                        b", %04u\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*op_array).try_catch_array.offset(i_3 as isize)).finally_op,
                    );
                } else {
                    fprintf(stderr, b", -\0" as *const u8 as *const ::core::ffi::c_char);
                }
                if (*(*op_array).try_catch_array.offset(i_3 as isize)).finally_end != 0 {
                    fprintf(
                        stderr,
                        b", %04u\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*(*op_array).try_catch_array.offset(i_3 as isize)).finally_end,
                    );
                } else {
                    fprintf(
                        stderr,
                        b", -\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                i_3 += 1;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_dominators(
    mut op_array: *const zend_op_array,
    mut cfg: *const zend_cfg,
) {
    let mut j: ::core::ffi::c_int = 0;
    fprintf(
        stderr,
        b"\nDOMINATORS-TREE for \"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_dump_op_array_name(op_array);
    fprintf(stderr, b"\"\n\0" as *const u8 as *const ::core::ffi::c_char);
    j = 0 as ::core::ffi::c_int;
    while j < (*cfg).blocks_count {
        let mut b: *mut zend_basic_block = (*cfg).blocks.offset(j as isize);
        if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
            zend_dump_block_info(cfg, j, 0 as uint32_t);
        }
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_ssa_variables(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut dump_flags: uint32_t,
) {
    let mut j: ::core::ffi::c_int = 0;
    if crate::zend_type_core::ptr_is_present((*ssa).vars.is_null()) {
        fprintf(
            stderr,
            b"\nSSA Variable for \"\0" as *const u8 as *const ::core::ffi::c_char,
        );
        zend_dump_op_array_name(op_array);
        fprintf(stderr, b"\"\n\0" as *const u8 as *const ::core::ffi::c_char);
        j = 0 as ::core::ffi::c_int;
        while j < (*ssa).vars_count {
            fprintf(stderr, b"    \0" as *const u8 as *const ::core::ffi::c_char);
            zend_dump_ssa_var(
                op_array,
                ssa,
                j,
                IS_CV as uint8_t,
                (*(*ssa).vars.offset(j as isize)).var as uint32_t,
                dump_flags,
            );
            if (*(*ssa).vars.offset(j as isize)).scc >= 0 as ::core::ffi::c_int {
                if (*(*ssa).vars.offset(j as isize)).scc_entry() {
                    fprintf(stderr, b" *\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    fprintf(stderr, b"  \0" as *const u8 as *const ::core::ffi::c_char);
                }
                fprintf(
                    stderr,
                    b"SCC=%d\0" as *const u8 as *const ::core::ffi::c_char,
                    (*(*ssa).vars.offset(j as isize)).scc,
                );
            }
            fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            j += 1;
        }
    }
}
unsafe extern "C" fn zend_dump_var_set(
    mut op_array: *const zend_op_array,
    mut name: *const ::core::ffi::c_char,
    mut set: zend_bitset,
) {
    let mut first: bool = 1 as ::core::ffi::c_int != 0;
    let mut i: uint32_t = 0;
    fprintf(
        stderr,
        b"    ; %s = {\0" as *const u8 as *const ::core::ffi::c_char,
        name,
    );
    i = 0 as uint32_t;
    while i < ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) {
        if zend_bitset_in(set, i) {
            if first {
                first = 0 as ::core::ffi::c_int != 0;
            } else {
                fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
            }
            zend_dump_var(op_array, IS_CV as uint8_t, i);
        }
        i = i.wrapping_add(1);
    }
    fprintf(stderr, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_dfg(
    mut op_array: *const zend_op_array,
    mut cfg: *const zend_cfg,
    mut dfg: *const zend_dfg,
) {
    let mut j: ::core::ffi::c_int = 0;
    fprintf(
        stderr,
        b"\nVariable Liveness for \"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_dump_op_array_name(op_array);
    fprintf(stderr, b"\"\n\0" as *const u8 as *const ::core::ffi::c_char);
    j = 0 as ::core::ffi::c_int;
    while j < (*cfg).blocks_count {
        fprintf(
            stderr,
            b"  BB%d:\n\0" as *const u8 as *const ::core::ffi::c_char,
            j,
        );
        zend_dump_var_set(
            op_array,
            b"def\0" as *const u8 as *const ::core::ffi::c_char,
            (*dfg)
                .def
                .offset((j as uint32_t).wrapping_mul((*dfg).size) as isize),
        );
        zend_dump_var_set(
            op_array,
            b"use\0" as *const u8 as *const ::core::ffi::c_char,
            (*dfg)
                .use_0
                .offset((j as uint32_t).wrapping_mul((*dfg).size) as isize),
        );
        zend_dump_var_set(
            op_array,
            b"in \0" as *const u8 as *const ::core::ffi::c_char,
            (*dfg)
                .in_0
                .offset((j as uint32_t).wrapping_mul((*dfg).size) as isize),
        );
        zend_dump_var_set(
            op_array,
            b"out\0" as *const u8 as *const ::core::ffi::c_char,
            (*dfg)
                .out
                .offset((j as uint32_t).wrapping_mul((*dfg).size) as isize),
        );
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_dump_phi_placement(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut ssa_blocks: *mut zend_ssa_block = (*ssa).blocks;
    let mut blocks_count: ::core::ffi::c_int = (*ssa).cfg.blocks_count;
    fprintf(
        stderr,
        b"\nSSA Phi() Placement for \"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_dump_op_array_name(op_array);
    fprintf(stderr, b"\"\n\0" as *const u8 as *const ::core::ffi::c_char);
    j = 0 as ::core::ffi::c_int;
    while j < blocks_count {
        if crate::zend_type_core::ptr_is_present(ssa_blocks.is_null()) && !(*ssa_blocks.offset(j as isize)).phis.is_null() {
            let mut p: *mut zend_ssa_phi = (*ssa_blocks.offset(j as isize)).phis;
            let mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            fprintf(
                stderr,
                b"  BB%d:\n\0" as *const u8 as *const ::core::ffi::c_char,
                j,
            );
            if (*p).pi >= 0 as ::core::ffi::c_int {
                fprintf(
                    stderr,
                    b"    ; pi={\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    stderr,
                    b"    ; phi={\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            loop {
                if crate::zend_type_core::value_is_nonzero(first) {
                    first = 0 as ::core::ffi::c_int;
                } else {
                    fprintf(stderr, b", \0" as *const u8 as *const ::core::ffi::c_char);
                }
                zend_dump_var(op_array, IS_CV as uint8_t, (*p).var as uint32_t);
                p = (*p).next;
                if crate::zend_type_core::ptr_is_absent(p.is_null()) {
                    break;
                }
            }
            fprintf(stderr, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        j += 1;
    }
}
pub const ZEND_BB_START: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_BB_FOLLOW: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_BB_TARGET: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BB_EXIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BB_ENTRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_BB_TRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_BB_CATCH: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY_END: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_BB_UNREACHABLE_FREE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_BB_RECV_ENTRY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_BB_LOOP_HEADER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
pub const ZEND_BB_IRREDUCIBLE_LOOP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_DUMP_HIDE_UNREACHABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_DUMP_RC_INFERENCE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_DUMP_CFG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_DUMP_SSA: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_DUMP_LIVE_RANGES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_DUMP_LINE_NUMBERS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn smart_str_free_ex(mut str: *mut smart_str, mut persistent: bool) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        zend_string_release_ex((*str).s as *mut zend_string, persistent);
        (*str).s = ::core::ptr::null_mut::<zend_string>();
    }
    (*str).a = 0 as size_t;
}
#[inline(always)]
unsafe extern "C" fn smart_str_0(mut str: *mut smart_str) {
    if crate::zend_type_core::ptr_is_present((*str).s.is_null()) {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char).offset((*(*str).s).len as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if persistent {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            }
        }
    }
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAY_BE_UNDEF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_UNDEF;
pub const MAY_BE_NULL: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_NULL;
pub const MAY_BE_FALSE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_FALSE;
pub const MAY_BE_TRUE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_TRUE;
pub const MAY_BE_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_LONG;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_DOUBLE;
pub const MAY_BE_STRING: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_STRING;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_ARRAY;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_OBJECT;
pub const MAY_BE_RESOURCE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_RESOURCE;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | MAY_BE_RESOURCE;
pub const MAY_BE_REF: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << IS_REFERENCE;
pub const MAY_BE_ARRAY_SHIFT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_OF_NULL: ::core::ffi::c_int = MAY_BE_NULL << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_FALSE: ::core::ffi::c_int = MAY_BE_FALSE << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_TRUE: ::core::ffi::c_int = MAY_BE_TRUE << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_LONG: ::core::ffi::c_int = MAY_BE_LONG << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_DOUBLE: ::core::ffi::c_int = MAY_BE_DOUBLE << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_STRING: ::core::ffi::c_int = MAY_BE_STRING << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_ARRAY: ::core::ffi::c_int = MAY_BE_ARRAY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_OBJECT: ::core::ffi::c_int = MAY_BE_OBJECT << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_RESOURCE: ::core::ffi::c_int = MAY_BE_RESOURCE << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_ANY: ::core::ffi::c_int = MAY_BE_ANY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_REF: ::core::ffi::c_int = MAY_BE_REF << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_NUMERIC_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_STRING_HASH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_KEY_LONG: ::core::ffi::c_int =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_ARRAY_KEY_STRING: ::core::ffi::c_int = MAY_BE_ARRAY_STRING_HASH;
pub const MAY_BE_ARRAY_KEY_ANY: ::core::ffi::c_int =
    MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING | MAY_BE_ARRAY_EMPTY;
pub const MAY_BE_CLASS: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const MAY_BE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
