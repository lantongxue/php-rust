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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_encoding {
    _private: [u8; 0],
}

extern "C" {
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut zend_printf: Option<unsafe extern "C" fn(*const ::core::ffi::c_char, ...) -> size_t>;
    static mut zend_write: zend_write_func_t;
    fn lex_scan(zendlval: *mut zval, elem: *mut zend_parser_stack_elem) -> ::core::ffi::c_int;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut language_scanner_globals: zend_php_scanner_globals;
    fn zend_clear_exception();
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type ssize_t = isize;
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
pub type zend_stream_fsizer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> size_t>;
pub type zend_stream_reader_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_char, size_t) -> ssize_t,
>;
pub type zend_stream_closer_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_write_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t) -> size_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_parser_stack_elem {
    pub ast: *mut zend_ast,
    pub str_0: *mut zend_string,
    pub num: zend_ulong,
    pub ptr: *mut ::core::ffi::c_uchar,
    pub ident: *mut ::core::ffi::c_uchar,
}
pub type zend_parser_stack_elem = _zend_parser_stack_elem;
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_php_scanner_globals {
    pub yy_in: *mut zend_file_handle,
    pub yy_out: *mut zend_file_handle,
    pub yy_leng: ::core::ffi::c_uint,
    pub yy_start: *mut ::core::ffi::c_uchar,
    pub yy_text: *mut ::core::ffi::c_uchar,
    pub yy_cursor: *mut ::core::ffi::c_uchar,
    pub yy_marker: *mut ::core::ffi::c_uchar,
    pub yy_limit: *mut ::core::ffi::c_uchar,
    pub yy_state: ::core::ffi::c_int,
    pub state_stack: zend_stack,
    pub heredoc_label_stack: zend_ptr_stack,
    pub nest_location_stack: zend_stack,
    pub heredoc_scan_ahead: bool,
    pub heredoc_indentation: ::core::ffi::c_int,
    pub heredoc_indentation_uses_spaces: bool,
    pub script_org: *mut ::core::ffi::c_uchar,
    pub script_org_size: size_t,
    pub script_filtered: *mut ::core::ffi::c_uchar,
    pub script_filtered_size: size_t,
    pub input_filter: zend_encoding_filter,
    pub output_filter: zend_encoding_filter,
    pub script_encoding: *const zend_encoding,
    pub scanned_string_len: ::core::ffi::c_int,
    pub on_event: Option<
        unsafe extern "C" fn(
            zend_php_scanner_event,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            *const ::core::ffi::c_char,
            size_t,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    pub on_event_context: *mut ::core::ffi::c_void,
}
pub type zend_php_scanner_event = ::core::ffi::c_uint;
pub const ON_STOP: zend_php_scanner_event = 2;
pub const ON_FEEDBACK: zend_php_scanner_event = 1;
pub const ON_TOKEN: zend_php_scanner_event = 0;
pub type zend_encoding_filter = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const ::core::ffi::c_uchar,
        size_t,
    ) -> size_t,
>;
pub type zend_ptr_stack = _zend_ptr_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ptr_stack {
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut *mut ::core::ffi::c_void,
    pub top_element: *mut *mut ::core::ffi::c_void,
    pub persistent: bool,
}
pub type zend_php_scanner_globals = _zend_php_scanner_globals;
pub type zendtokentype = ::core::ffi::c_int;
pub const T_ERROR: zendtokentype = 412;
pub const T_BAD_CHARACTER: zendtokentype = 411;
pub const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 410;
pub const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG: zendtokentype = 409;
pub const T_PIPE: zendtokentype = 408;
pub const T_POW_EQUAL: zendtokentype = 407;
pub const T_POW: zendtokentype = 406;
pub const T_COALESCE: zendtokentype = 405;
pub const T_ELLIPSIS: zendtokentype = 404;
pub const T_NS_SEPARATOR: zendtokentype = 403;
pub const T_PAAMAYIM_NEKUDOTAYIM: zendtokentype = 402;
pub const T_CURLY_OPEN: zendtokentype = 401;
pub const T_DOLLAR_OPEN_CURLY_BRACES: zendtokentype = 400;
pub const T_END_HEREDOC: zendtokentype = 399;
pub const T_START_HEREDOC: zendtokentype = 398;
pub const T_WHITESPACE: zendtokentype = 397;
pub const T_CLOSE_TAG: zendtokentype = 396;
pub const T_OPEN_TAG_WITH_ECHO: zendtokentype = 395;
pub const T_OPEN_TAG: zendtokentype = 394;
pub const T_DOC_COMMENT: zendtokentype = 393;
pub const T_COMMENT: zendtokentype = 392;
pub const T_DOUBLE_ARROW: zendtokentype = 391;
pub const T_NULLSAFE_OBJECT_OPERATOR: zendtokentype = 390;
pub const T_OBJECT_OPERATOR: zendtokentype = 389;
pub const T_VOID_CAST: zendtokentype = 388;
pub const T_UNSET_CAST: zendtokentype = 387;
pub const T_BOOL_CAST: zendtokentype = 386;
pub const T_OBJECT_CAST: zendtokentype = 385;
pub const T_ARRAY_CAST: zendtokentype = 384;
pub const T_STRING_CAST: zendtokentype = 383;
pub const T_DOUBLE_CAST: zendtokentype = 382;
pub const T_INT_CAST: zendtokentype = 381;
pub const T_DEC: zendtokentype = 380;
pub const T_INC: zendtokentype = 379;
pub const T_SR: zendtokentype = 378;
pub const T_SL: zendtokentype = 377;
pub const T_SPACESHIP: zendtokentype = 376;
pub const T_IS_GREATER_OR_EQUAL: zendtokentype = 375;
pub const T_IS_SMALLER_OR_EQUAL: zendtokentype = 374;
pub const T_IS_NOT_IDENTICAL: zendtokentype = 373;
pub const T_IS_IDENTICAL: zendtokentype = 372;
pub const T_IS_NOT_EQUAL: zendtokentype = 371;
pub const T_IS_EQUAL: zendtokentype = 370;
pub const T_BOOLEAN_AND: zendtokentype = 369;
pub const T_BOOLEAN_OR: zendtokentype = 368;
pub const T_COALESCE_EQUAL: zendtokentype = 367;
pub const T_SR_EQUAL: zendtokentype = 366;
pub const T_SL_EQUAL: zendtokentype = 365;
pub const T_XOR_EQUAL: zendtokentype = 364;
pub const T_OR_EQUAL: zendtokentype = 363;
pub const T_AND_EQUAL: zendtokentype = 362;
pub const T_MOD_EQUAL: zendtokentype = 361;
pub const T_CONCAT_EQUAL: zendtokentype = 360;
pub const T_DIV_EQUAL: zendtokentype = 359;
pub const T_MUL_EQUAL: zendtokentype = 358;
pub const T_MINUS_EQUAL: zendtokentype = 357;
pub const T_PLUS_EQUAL: zendtokentype = 356;
pub const T_ATTRIBUTE: zendtokentype = 355;
pub const T_NS_C: zendtokentype = 354;
pub const T_PROPERTY_C: zendtokentype = 353;
pub const T_FUNC_C: zendtokentype = 352;
pub const T_METHOD_C: zendtokentype = 351;
pub const T_TRAIT_C: zendtokentype = 350;
pub const T_CLASS_C: zendtokentype = 349;
pub const T_DIR: zendtokentype = 348;
pub const T_FILE: zendtokentype = 347;
pub const T_LINE: zendtokentype = 346;
pub const T_CALLABLE: zendtokentype = 345;
pub const T_ARRAY: zendtokentype = 344;
pub const T_LIST: zendtokentype = 343;
pub const T_NAMESPACE: zendtokentype = 342;
pub const T_IMPLEMENTS: zendtokentype = 341;
pub const T_EXTENDS: zendtokentype = 340;
pub const T_ENUM: zendtokentype = 339;
pub const T_INTERFACE: zendtokentype = 338;
pub const T_TRAIT: zendtokentype = 337;
pub const T_CLASS: zendtokentype = 336;
pub const T_HALT_COMPILER: zendtokentype = 335;
pub const T_EMPTY: zendtokentype = 334;
pub const T_ISSET: zendtokentype = 333;
pub const T_UNSET: zendtokentype = 332;
pub const T_VAR: zendtokentype = 331;
pub const T_READONLY: zendtokentype = 330;
pub const T_PUBLIC_SET: zendtokentype = 329;
pub const T_PROTECTED_SET: zendtokentype = 328;
pub const T_PRIVATE_SET: zendtokentype = 327;
pub const T_PUBLIC: zendtokentype = 326;
pub const T_PROTECTED: zendtokentype = 325;
pub const T_PRIVATE: zendtokentype = 324;
pub const T_FINAL: zendtokentype = 323;
pub const T_ABSTRACT: zendtokentype = 322;
pub const T_STATIC: zendtokentype = 321;
pub const T_GLOBAL: zendtokentype = 320;
pub const T_INSTEADOF: zendtokentype = 319;
pub const T_USE: zendtokentype = 318;
pub const T_THROW: zendtokentype = 317;
pub const T_FINALLY: zendtokentype = 316;
pub const T_CATCH: zendtokentype = 315;
pub const T_TRY: zendtokentype = 314;
pub const T_RETURN: zendtokentype = 313;
pub const T_CONST: zendtokentype = 312;
pub const T_FN: zendtokentype = 311;
pub const T_FUNCTION: zendtokentype = 310;
pub const T_GOTO: zendtokentype = 309;
pub const T_CONTINUE: zendtokentype = 308;
pub const T_BREAK: zendtokentype = 307;
pub const T_MATCH: zendtokentype = 306;
pub const T_DEFAULT: zendtokentype = 305;
pub const T_CASE: zendtokentype = 304;
pub const T_ENDSWITCH: zendtokentype = 303;
pub const T_SWITCH: zendtokentype = 302;
pub const T_AS: zendtokentype = 301;
pub const T_ENDDECLARE: zendtokentype = 300;
pub const T_DECLARE: zendtokentype = 299;
pub const T_ENDFOREACH: zendtokentype = 298;
pub const T_FOREACH: zendtokentype = 297;
pub const T_ENDFOR: zendtokentype = 296;
pub const T_FOR: zendtokentype = 295;
pub const T_ENDWHILE: zendtokentype = 294;
pub const T_WHILE: zendtokentype = 293;
pub const T_DO: zendtokentype = 292;
pub const T_ECHO: zendtokentype = 291;
pub const T_ENDIF: zendtokentype = 290;
pub const T_ELSE: zendtokentype = 289;
pub const T_ELSEIF: zendtokentype = 288;
pub const T_IF: zendtokentype = 287;
pub const T_EXIT: zendtokentype = 286;
pub const T_CLONE: zendtokentype = 285;
pub const T_NEW: zendtokentype = 284;
pub const T_INSTANCEOF: zendtokentype = 283;
pub const T_YIELD_FROM: zendtokentype = 282;
pub const T_YIELD: zendtokentype = 281;
pub const T_PRINT: zendtokentype = 280;
pub const T_LOGICAL_AND: zendtokentype = 279;
pub const T_LOGICAL_XOR: zendtokentype = 278;
pub const T_LOGICAL_OR: zendtokentype = 277;
pub const T_REQUIRE_ONCE: zendtokentype = 276;
pub const T_REQUIRE: zendtokentype = 275;
pub const T_EVAL: zendtokentype = 274;
pub const T_INCLUDE_ONCE: zendtokentype = 273;
pub const T_INCLUDE: zendtokentype = 272;
pub const T_NUM_STRING: zendtokentype = 271;
pub const T_STRING_VARNAME: zendtokentype = 270;
pub const T_CONSTANT_ENCAPSED_STRING: zendtokentype = 269;
pub const T_ENCAPSED_AND_WHITESPACE: zendtokentype = 268;
pub const T_INLINE_HTML: zendtokentype = 267;
pub const T_VARIABLE: zendtokentype = 266;
pub const T_NAME_QUALIFIED: zendtokentype = 265;
pub const T_NAME_RELATIVE: zendtokentype = 264;
pub const T_NAME_FULLY_QUALIFIED: zendtokentype = 263;
pub const T_STRING: zendtokentype = 262;
pub const T_DNUMBER: zendtokentype = 261;
pub const T_LNUMBER: zendtokentype = 260;
pub const T_NOELSE: zendtokentype = 259;
pub const PREC_ARROW_FUNCTION: zendtokentype = 258;
pub const ZENDUNDEF: zendtokentype = 257;
pub const ZENDerror: zendtokentype = 256;
pub const END: zendtokentype = 0;
pub const ZENDEMPTY: zendtokentype = -2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_syntax_highlighter_ini {
    pub highlight_html: *mut ::core::ffi::c_char,
    pub highlight_comment: *mut ::core::ffi::c_char,
    pub highlight_default: *mut ::core::ffi::c_char,
    pub highlight_string: *mut ::core::ffi::c_char,
    pub highlight_keyword: *mut ::core::ffi::c_char,
}
pub type zend_syntax_highlighter_ini = _zend_syntax_highlighter_ini;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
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
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags as ::core::ffi::c_int != 0 as ::core::ffi::c_int
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_html_putc(mut c: ::core::ffi::c_char) {
    match c as ::core::ffi::c_int {
        60 => {
            zend_write.expect("non-null function pointer")(
                b"&lt;\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"&lt;\0" as *const u8 as *const ::core::ffi::c_char),
            );
        }
        62 => {
            zend_write.expect("non-null function pointer")(
                b"&gt;\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"&gt;\0" as *const u8 as *const ::core::ffi::c_char),
            );
        }
        38 => {
            zend_write.expect("non-null function pointer")(
                b"&amp;\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"&amp;\0" as *const u8 as *const ::core::ffi::c_char),
            );
        }
        9 => {
            zend_write.expect("non-null function pointer")(
                b"    \0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"    \0" as *const u8 as *const ::core::ffi::c_char),
            );
        }
        _ => {
            zend_write.expect("non-null function pointer")(&raw mut c, 1 as size_t);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_html_puts(mut s: *const ::core::ffi::c_char, mut len: size_t) {
    let mut ptr: *const ::core::ffi::c_uchar = s as *const ::core::ffi::c_uchar;
    let mut end: *const ::core::ffi::c_uchar = ptr.offset(len as isize);
    let mut filtered: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut filtered_len: size_t = 0;
    if language_scanner_globals.output_filter.is_some() {
        language_scanner_globals
            .output_filter
            .expect("non-null function pointer")(
            &raw mut filtered,
            &raw mut filtered_len,
            ptr,
            len,
        );
        ptr = filtered;
        end = filtered.offset(filtered_len as isize);
    }
    while ptr < end {
        if *ptr as ::core::ffi::c_int == ' ' as i32 {
            loop {
                zend_html_putc(*ptr as ::core::ffi::c_char);
                ptr = ptr.offset(1);
                if !(ptr < end && *ptr as ::core::ffi::c_int == ' ' as i32) {
                    break;
                }
            }
        } else {
            let fresh0 = ptr;
            ptr = ptr.offset(1);
            zend_html_putc(*fresh0 as ::core::ffi::c_char);
        }
    }
    if language_scanner_globals.output_filter.is_some() {
        _efree(filtered as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_highlight(
    mut syntax_highlighter_ini: *mut zend_syntax_highlighter_ini,
) {
    let mut token: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut token_type: ::core::ffi::c_int = 0;
    let mut last_color: *mut ::core::ffi::c_char = (*syntax_highlighter_ini).highlight_html;
    let mut next_color: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    zend_printf.expect("non-null function pointer")(
        b"<pre><code style=\"color: %s\">\0" as *const u8 as *const ::core::ffi::c_char,
        last_color,
    );
    loop {
        token_type = lex_scan(
            &raw mut token,
            ::core::ptr::null_mut::<zend_parser_stack_elem>(),
        );
        if !(token_type != 0) {
            break;
        }
        match token_type {
            267 => {
                next_color = (*syntax_highlighter_ini).highlight_html;
            }
            392 | 393 => {
                next_color = (*syntax_highlighter_ini).highlight_comment;
            }
            394 | 395 | 396 | 346 | 347 | 348 | 350 | 351 | 352 | 353 | 354 | 349 => {
                next_color = (*syntax_highlighter_ini).highlight_default;
            }
            34 | 268 | 269 => {
                next_color = (*syntax_highlighter_ini).highlight_string;
            }
            397 => {
                zend_html_puts(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
            _ => {
                if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_UNDEF {
                    next_color = (*syntax_highlighter_ini).highlight_keyword;
                } else {
                    next_color = (*syntax_highlighter_ini).highlight_default;
                }
            }
        }
        if last_color != next_color {
            if last_color != (*syntax_highlighter_ini).highlight_html {
                zend_printf.expect("non-null function pointer")(
                    b"</span>\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            last_color = next_color;
            if last_color != (*syntax_highlighter_ini).highlight_html {
                zend_printf.expect("non-null function pointer")(
                    b"<span style=\"color: %s\">\0" as *const u8 as *const ::core::ffi::c_char,
                    last_color,
                );
            }
        }
        zend_html_puts(
            language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
            language_scanner_globals.yy_leng as size_t,
        );
        if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_STRING {
            match token_type {
                394 | 395 | 396 | 397 | 392 | 393 => {}
                _ => {
                    zval_ptr_dtor_str(&raw mut token);
                }
            }
        }
        token.u1.type_info = IS_UNDEF as uint32_t;
    }
    if last_color != (*syntax_highlighter_ini).highlight_html {
        zend_printf.expect("non-null function pointer")(
            b"</span>\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    zend_printf.expect("non-null function pointer")(
        b"</code></pre>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    zend_clear_exception();
}
#[no_mangle]
pub unsafe extern "C" fn zend_strip() {
    let mut token: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut token_type: ::core::ffi::c_int = 0;
    let mut prev_space: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        token_type = lex_scan(
            &raw mut token,
            ::core::ptr::null_mut::<zend_parser_stack_elem>(),
        );
        if !(token_type != 0) {
            break;
        }
        match token_type {
            397 => {
                if prev_space == 0 {
                    zend_write.expect("non-null function pointer")(
                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    prev_space = 1 as ::core::ffi::c_int;
                }
            }
            392 | 393 => {}
            399 => {
                zend_write.expect("non-null function pointer")(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                if lex_scan(
                    &raw mut token,
                    ::core::ptr::null_mut::<zend_parser_stack_elem>(),
                ) != T_WHITESPACE as ::core::ffi::c_int
                {
                    zend_write.expect("non-null function pointer")(
                        language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                        language_scanner_globals.yy_leng as size_t,
                    );
                }
                zend_write.expect("non-null function pointer")(
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                prev_space = 1 as ::core::ffi::c_int;
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
            _ => {
                zend_write.expect("non-null function pointer")(
                    language_scanner_globals.yy_text as *mut ::core::ffi::c_char,
                    language_scanner_globals.yy_leng as size_t,
                );
                if zval_get_type(&raw mut token) as ::core::ffi::c_int == IS_STRING {
                    match token_type {
                        394 | 395 | 396 | 397 | 392 | 393 => {}
                        _ => {
                            zval_ptr_dtor_str(&raw mut token);
                        }
                    }
                }
                prev_space = 0 as ::core::ffi::c_int;
                token.u1.type_info = IS_UNDEF as uint32_t;
                continue;
            }
        }
        token.u1.type_info = IS_UNDEF as uint32_t;
    }
    zend_clear_exception();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
