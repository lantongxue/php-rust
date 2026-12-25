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
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _zend_hash_init(
        ht: *mut HashTable,
        nSize: uint32_t,
        pDestructor: dtor_func_t,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zend_get_resource_handle(module_name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn zend_array_type_info(zv: *const zval) -> uint32_t;
    fn zend_get_return_info_from_signature_only(
        func: *const zend_function,
        script: *const zend_script,
        ce: *mut *mut zend_class_entry,
        ce_is_instanceof: *mut bool,
        use_tentative_return_info: bool,
    ) -> uint32_t;
    static mut zend_string_init_interned: zend_string_init_interned_func_t;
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
pub type zend_string_init_interned_func_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut zend_string>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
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

// Hand-written bitfield accessor (round 10): is_instanceof is bit 1
// of the storage byte (bit 0 is has_range); see zend_ssa.h.
impl _zend_ssa_var_info {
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
pub type func_info_t = _func_info_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _func_info_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: ::core::ffi::c_uint,
    pub info: uint32_t,
    pub info_func: info_func_t,
}
pub type info_func_t =
    Option<unsafe extern "C" fn(*const zend_call_info, *const zend_ssa) -> uint32_t>;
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
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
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
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
pub const ZEND_SSA_TSSA: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
unsafe extern "C" fn zend_range_info(
    mut call_info: *const zend_call_info,
    mut ssa: *const zend_ssa,
) -> uint32_t {
    if !(*call_info).send_unpack
        && ((*call_info).num_args == 2 as ::core::ffi::c_int
            || (*call_info).num_args == 3 as ::core::ffi::c_int)
        && crate::zend_type_core::ptr_is_present(ssa.is_null())
        && crate::zend_type_core::flags_are_clear((*ssa).cfg.flags, ZEND_SSA_TSSA as uint32_t)
    {
        let mut op_array: *mut zend_op_array = (*call_info).caller_op_array;
        let mut t1: uint32_t = _ssa_op1_info(
            op_array,
            ssa,
            (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                .offset(0 as ::core::ffi::c_int as isize))
            .opline,
            if crate::zend_type_core::ptr_is_present((*ssa).ops.is_null()) {
                (*ssa).ops.offset(
                    (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                        .offset(0 as ::core::ffi::c_int as isize))
                    .opline
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) as *mut zend_ssa_op
            } else {
                ::core::ptr::null_mut::<zend_ssa_op>()
            },
        );
        let mut t2: uint32_t = _ssa_op1_info(
            op_array,
            ssa,
            (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                .offset(1 as ::core::ffi::c_int as isize))
            .opline,
            if crate::zend_type_core::ptr_is_present((*ssa).ops.is_null()) {
                (*ssa).ops.offset(
                    (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                        .offset(1 as ::core::ffi::c_int as isize))
                    .opline
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                        as isize,
                ) as *mut zend_ssa_op
            } else {
                ::core::ptr::null_mut::<zend_ssa_op>()
            },
        );
        let mut t3: uint32_t = 0 as uint32_t;
        let mut tmp: uint32_t = (MAY_BE_RC1 | MAY_BE_ARRAY) as uint32_t;
        if (*call_info).num_args == 3 as ::core::ffi::c_int {
            t3 = _ssa_op1_info(
                op_array,
                ssa,
                (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                    .offset(2 as ::core::ffi::c_int as isize))
                .opline,
                if crate::zend_type_core::ptr_is_present((*ssa).ops.is_null()) {
                    (*ssa).ops.offset(
                        (*(&raw const (*call_info).arg_info as *const zend_send_arg_info)
                            .offset(2 as ::core::ffi::c_int as isize))
                        .opline
                        .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as isize,
                    ) as *mut zend_ssa_op
                } else {
                    ::core::ptr::null_mut::<zend_ssa_op>()
                },
            );
        }
        if crate::zend_type_core::flags_any_set(t1, MAY_BE_STRING as uint32_t) && crate::zend_type_core::flags_any_set(t2, MAY_BE_STRING as uint32_t) {
            tmp |= (MAY_BE_ARRAY_OF_LONG | MAY_BE_ARRAY_OF_DOUBLE | MAY_BE_ARRAY_OF_STRING)
                as uint32_t;
        }
        if t1 & (MAY_BE_DOUBLE | MAY_BE_STRING) as uint32_t != 0
            || t2 & (MAY_BE_DOUBLE | MAY_BE_STRING) as uint32_t != 0
            || t3 & (MAY_BE_DOUBLE | MAY_BE_STRING) as uint32_t != 0
        {
            tmp |= MAY_BE_ARRAY_OF_DOUBLE as uint32_t;
        }
        if t1 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) as uint32_t != 0
            && t2 & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) as uint32_t != 0
        {
            tmp |= MAY_BE_ARRAY_OF_LONG as uint32_t;
        }
        if crate::zend_type_core::flags_any_set(tmp, MAY_BE_ARRAY_OF_ANY as uint32_t) {
            tmp |= MAY_BE_ARRAY_PACKED as uint32_t;
        }
        return tmp;
    } else {
        return (MAY_BE_RC1
            | MAY_BE_ARRAY
            | MAY_BE_ARRAY_EMPTY
            | MAY_BE_ARRAY_PACKED
            | MAY_BE_ARRAY_OF_LONG
            | MAY_BE_ARRAY_OF_DOUBLE
            | MAY_BE_ARRAY_OF_STRING) as uint32_t;
    };
}
static mut old_func_infos: [func_info_t; 1] = [_func_info_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    info: 0,
    info_func: None,
}; 1];
static mut func_info: HashTable = _zend_array {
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
#[no_mangle]
pub static mut zend_func_info_rid: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn zend_get_internal_func_info(
    mut callee_func: *const zend_function,
    mut call_info: *const zend_call_info,
    mut ssa: *const zend_ssa,
) -> uint32_t {
    if crate::zend_type_core::ptr_is_present((*callee_func).common.scope.is_null()) {
        return 0 as uint32_t;
    }
    let mut name: *mut zend_string = (*callee_func).common.function_name as *mut zend_string;
    if crate::zend_type_core::ptr_is_absent(name.is_null()) {
        return 0 as uint32_t;
    }
    let mut zv: *mut zval = zend_hash_find_known_hash(&raw mut func_info, name);
    if crate::zend_type_core::ptr_is_absent(zv.is_null()) {
        return 0 as uint32_t;
    }
    let mut info: *mut func_info_t = (*zv).value.ptr as *mut func_info_t;
    if (*info).info_func.is_some() {
        return if crate::zend_type_core::ptr_is_present(call_info.is_null()) {
            (*info).info_func.expect("non-null function pointer")(call_info, ssa)
        } else {
            0 as uint32_t
        };
    } else {
        let mut ret: uint32_t = (*info).info;
        if crate::zend_type_core::flags_any_set(ret, MAY_BE_ARRAY as uint32_t) {
            ret |= MAY_BE_ARRAY_EMPTY as uint32_t;
        }
        return ret;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_get_func_info(
    mut call_info: *const zend_call_info,
    mut ssa: *const zend_ssa,
    mut ce: *mut *mut zend_class_entry,
    mut ce_is_instanceof: *mut bool,
) -> uint32_t {
    let mut ret: uint32_t = 0 as uint32_t;
    let mut callee_func: *const zend_function = (*call_info).callee_func;
    *ce = ::core::ptr::null_mut::<zend_class_entry>();
    *ce_is_instanceof = 0 as ::core::ffi::c_int != 0;
    if (*callee_func).type_0 as ::core::ffi::c_int == ZEND_INTERNAL_FUNCTION {
        let mut internal_ret: uint32_t = zend_get_internal_func_info(callee_func, call_info, ssa);
        if crate::zend_type_core::value_is_nonzero(internal_ret) {
            return internal_ret;
        }
        ret = zend_get_return_info_from_signature_only(
            callee_func,
            ::core::ptr::null::<zend_script>(),
            ce,
            ce_is_instanceof,
            !(*call_info).is_prototype,
        );
    } else {
        if !(*call_info).is_prototype {
            let mut info: *mut zend_func_info = (*(callee_func as *mut zend_op_array)).reserved
                [zend_func_info_rid as usize]
                as *mut zend_func_info;
            if crate::zend_type_core::ptr_is_present(info.is_null()) {
                ret = (*info).return_info.type_0;
                *ce = (*info).return_info.ce;
                *ce_is_instanceof = (*info).return_info.is_instanceof();
            }
        }
        if crate::zend_type_core::value_is_zero(ret) {
            ret = zend_get_return_info_from_signature_only(
                callee_func,
                ::core::ptr::null::<zend_script>(),
                ce,
                ce_is_instanceof,
                !(*call_info).is_prototype,
            );
            if crate::zend_type_core::value_is_nonzero((*call_info).is_prototype as ::core::ffi::c_int)
                && ret & !MAY_BE_REF as uint32_t != 0
            {
                ret |= MAY_BE_REF as uint32_t;
                *ce = ::core::ptr::null_mut::<zend_class_entry>();
            }
        }
    }
    return ret;
}
unsafe extern "C" fn zend_func_info_add(mut func_infos_0: *const func_info_t, mut n: size_t) {
    let mut i: size_t = 0 as size_t;
    while i < n {
        let mut key: *mut zend_string = zend_string_init_interned
            .expect("non-null function pointer")(
            (*func_infos_0.offset(i as isize)).name,
            (*func_infos_0.offset(i as isize)).name_len as size_t,
            1 as ::core::ffi::c_int != 0,
        ) as *mut zend_string;
        if zend_hash_add_ptr(
            &raw mut func_info,
            key as *mut zend_string,
            func_infos_0.offset(i as isize) as *const func_info_t as *mut *mut ::core::ffi::c_void
                as *mut ::core::ffi::c_void,
        )
        .is_null()
        {
            fprintf(
                stderr,
                b"ERROR: Duplicate function info for \"%s\"\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*func_infos_0.offset(i as isize)).name,
            );
        }
        zend_string_release_ex(key as *mut zend_string, 1 as ::core::ffi::c_int != 0);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_func_info_startup() -> zend_result {
    if zend_func_info_rid == -(1 as ::core::ffi::c_int) {
        zend_func_info_rid = zend_get_resource_handle(
            b"Zend Optimizer\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if zend_func_info_rid < 0 as ::core::ffi::c_int {
            return FAILURE;
        }
        _zend_hash_init(
            &raw mut func_info,
            (::core::mem::size_of::<[func_info_t; 1]>() as usize)
                .wrapping_div(::core::mem::size_of::<func_info_t>() as usize)
                .wrapping_add(
                    (::core::mem::size_of::<[func_info_t; 522]>() as usize)
                        .wrapping_div(::core::mem::size_of::<func_info_t>() as usize),
                ) as uint32_t,
            None,
            1 as ::core::ffi::c_int != 0,
        );
        zend_func_info_add(
            &raw const old_func_infos as *const func_info_t,
            (::core::mem::size_of::<[func_info_t; 1]>() as size_t)
                .wrapping_div(::core::mem::size_of::<func_info_t>() as size_t),
        );
        zend_func_info_add(
            &raw const func_infos as *const func_info_t,
            (::core::mem::size_of::<[func_info_t; 522]>() as size_t)
                .wrapping_div(::core::mem::size_of::<func_info_t>() as size_t),
        );
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_func_info_shutdown() -> zend_result {
    if zend_func_info_rid != -(1 as ::core::ffi::c_int) {
        zend_hash_destroy(&raw mut func_info);
        zend_func_info_rid = -(1 as ::core::ffi::c_int);
    }
    return SUCCESS;
}
#[inline(always)]
unsafe extern "C" fn _const_op_type(mut zv: *const zval) -> uint32_t {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
        return MAY_BE_RC1 as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return zend_array_type_info(zv);
    } else {
        let mut tmp: uint32_t =
            ((1 as ::core::ffi::c_int) << zval_get_type(zv) as ::core::ffi::c_int) as uint32_t;
        if crate::zend_type_core::value_is_nonzero((*zv).u1.v.type_flags as ::core::ffi::c_int) {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn get_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
) -> uint32_t {
    if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) && ssa_var_num >= 0 as ::core::ffi::c_int {
        return (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0;
    } else {
        return (MAY_BE_UNDEF | MAY_BE_RC1) as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_REF as uint32_t
            | MAY_BE_INDIRECT as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t
            | MAY_BE_ARRAY_OF_REF as uint32_t;
    };
}
#[inline(always)]
unsafe extern "C" fn _ssa_op1_info(
    mut op_array: *const zend_op_array,
    mut ssa: *const zend_ssa,
    mut opline: *const zend_op,
    mut ssa_op: *const zend_ssa_op,
) -> uint32_t {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        return _const_op_type(
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
                (opline as *mut ::core::ffi::c_char)
                    .offset((*opline).op1.constant as int32_t as isize) as *mut zval
            } else {
                (*op_array).literals.offset((*opline).op1.constant as isize)
            },
        );
    } else {
        return get_ssa_var_info(
            ssa,
            if crate::zend_type_core::ptr_is_present((*ssa).var_info.is_null()) {
                (*ssa_op).op1_use
            } else {
                -(1 as ::core::ffi::c_int)
            },
        );
    };
}
static mut func_infos: [func_info_t; 522] = [_func_info_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    info: 0,
    info_func: None,
}; 522];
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
pub const MAY_BE_ARRAY_OF_LONG: ::core::ffi::c_int = MAY_BE_LONG << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_DOUBLE: ::core::ffi::c_int = MAY_BE_DOUBLE << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_ARRAY_OF_STRING: ::core::ffi::c_int = MAY_BE_STRING << MAY_BE_ARRAY_SHIFT;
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
pub const MAY_BE_INDIRECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
unsafe extern "C" fn run_static_initializers() {
    func_infos = [
        _func_info_t {
            name: b"zend_version\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"func_get_args\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_class_vars\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_class_methods\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_included_files\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"set_error_handler\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"set_exception_handler\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_declared_classes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_declared_traits\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_declared_interfaces\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_defined_functions\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_defined_vars\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_resource_type\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_loaded_extensions\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_defined_constants\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"debug_backtrace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_extension_funcs\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gc_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcadd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcsub\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcmul\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcdiv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcmod\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcdivmod\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcpowmod\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcpow\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcsqrt\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcfloor\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcceil\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bcround\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bzopen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bzerror\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"cal_from_jd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"cal_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_copy_handle\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_escape\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_unescape\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_file_create\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_multi_info_read\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_multi_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_multi_strerror\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_share_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_share_strerror\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_share_init_persistent\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_strerror\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"curl_version\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmdate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strftime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmstrftime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"localtime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getdate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_create\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_create_immutable\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_create_from_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_create_immutable_from_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_parse\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_parse_from_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_get_last_errors\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_timezone_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_diff\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_open\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_name_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_name_from_abbr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_transitions_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_location_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_identifiers_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_abbreviations_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"timezone_version_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_interval_create_from_date_string\0" as *const u8
                as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_interval_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_default_timezone_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_sunrise\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_sunset\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"date_sun_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dba_key_split\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dba_handlers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dba_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"enchant_broker_list_dicts\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"enchant_broker_describe\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"enchant_dict_suggest\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"enchant_dict_describe\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"exif_tagname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"exif_read_data\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"exif_thumbnail\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"finfo_open\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"finfo_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"finfo_buffer\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mime_content_type\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"filter_input_array\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"filter_var_array\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"filter_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ftp_raw\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ftp_nlist\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ftp_rawlist\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ftp_mlsd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gd_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatetruecolor\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagerotate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromstring\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromgif\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromxbm\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromwbmp\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromgd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromgd2\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefromgd2part\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecreatefrombmp\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecolorsforindex\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagegetclip\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecrop\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagecropauto\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imagescale\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imageaffine\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imageaffinematrixget\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imageaffinematrixconcat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"imageresolution\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"textdomain\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bindtextdomain\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmp_div_qr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmp_sqrtrem\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmp_rootrem\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gmp_gcdext\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_hmac\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_hmac_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_final\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_copy\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_algos\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_hmac_algos\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_pbkdf2\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hash_hkdf\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv_substr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv_mime_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv_mime_decode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv_mime_decode_headers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iconv_get_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"intlcal_get_available_locales\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"datefmt_localtime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"locale_get_keywords\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"msgfmt_parse\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"msgfmt_parse_message\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"resourcebundle_locales\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"transliterator_list_ids\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"json_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"json_last_error_msg\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ldap_get_entries\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ldap_get_attributes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ldap_get_values_len\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ldap_explode_dn\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"libxml_get_errors\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_language\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_internal_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_http_input\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_http_output\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_detect_order\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_substitute_character\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_preferred_mime_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strstr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strrchr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_stristr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strrichr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_substr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strcut\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_convert_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_convert_case\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strtoupper\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_strtolower\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_detect_encoding\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_list_encodings\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_encoding_aliases\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_decode_mimeheader\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_convert_kana\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_convert_variables\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_encode_numericentity\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_decode_numericentity\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mb_get_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_affected_rows\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_character_set_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_connect\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_connect_error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_error_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_field\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_fields\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_field_direct\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_lengths\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_all\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_array\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_fetch_row\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_connection_stats\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_client_stats\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_charset\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_client_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_links_stats\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_host_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_server_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_get_warnings\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_insert_id\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_num_rows\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_prepare\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_query\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_real_escape_string\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_reap_async_query\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_affected_rows\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_error_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_get_result\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_get_warnings\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_init\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_insert_id\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_num_rows\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_result_metadata\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stmt_sqlstate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_sqlstate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_stat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_store_result\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"mysqli_use_result\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"opcache_get_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"opcache_get_configuration\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_x509_parse\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_csr_get_subject\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_pkey_get_details\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_get_md_methods\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_get_cipher_methods\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"openssl_get_cert_locations\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pcntl_signal_get_handler\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"preg_replace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"preg_filter\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"preg_replace_callback\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"preg_split\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"preg_grep\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pdo_drivers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_dbname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_options\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_port\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_tty\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_host\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_version\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_jit\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_parameter_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_query\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_query_params\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_prepare\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_execute\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_field_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_field_type_oid\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_result\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_row\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_array\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_all\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_fetch_all_columns\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_last_oid\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_lo_create\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_lo_open\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_lo_read\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_lo_import\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_copy_to\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_escape_string\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_escape_bytea\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_unescape_bytea\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_escape_literal\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_escape_identifier\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_result_error\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_result_error_field\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_get_result\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_result_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_get_notify\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_socket\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_meta_data\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_convert\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_insert\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_update\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_delete\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pg_select\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_uname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_times\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_getgrnam\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_getgrgid\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_getpwnam\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"posix_getpwuid\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"random_bytes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_module_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_save_path\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_create_id\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_get_cookie_params\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"session_cache_limiter\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"socket_get_option\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"socket_export_stream\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"socket_addrinfo_lookup\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"socket_addrinfo_explain\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sodium_crypto_kx_client_session_keys\0" as *const u8
                as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sodium_crypto_kx_server_session_keys\0" as *const u8
                as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"class_implements\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"class_parents\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"class_uses\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"spl_classes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"spl_object_hash\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ob_get_flush\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ob_get_clean\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ob_list_handlers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ob_get_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"compact\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_fill\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_fill_keys\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_keys\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_values\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_count_values\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_column\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_reverse\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_flip\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_change_key_case\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_intersect_key\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_intersect_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_uintersect_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_diff_key\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_diff_ukey\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_udiff\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_diff_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_diff_uassoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_udiff_assoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_udiff_uassoc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"array_rand\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"base64_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"base64_decode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"long2ip\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getenv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getopt\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"time_nanosleep\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_current_user\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_cfg_var\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"error_get_last\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"highlight_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"php_strip_whitespace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"highlight_string\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ini_get_all\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"set_include_path\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"print_r\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getservbyport\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getprotobynumber\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"parse_ini_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"parse_ini_string\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sys_getloadavg\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_browser\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"crypt\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strptime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gethostname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gethostbyaddr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gethostbyname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gethostbynamel\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"md5\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"md5_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sha1\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sha1_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"inet_ntop\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"inet_pton\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"metaphone\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"headers_list\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"htmlspecialchars\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"htmlentities\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_html_translation_table\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"bin2hex\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hex2bin\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"nl_langinfo\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"wordwrap\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"explode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strtok\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"basename\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dirname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pathinfo\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stristr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strstr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strrchr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"chunk_split\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"substr_replace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"quotemeta\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"chr\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ucwords\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strrev\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stripcslashes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stripslashes\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_replace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_ireplace\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"hebrev\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strip_tags\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_getcsv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_repeat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"count_chars\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"localeconv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sscanf\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_rot13\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_shuffle\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_word_count\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"str_split\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"strpbrk\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"utf8_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"utf8_decode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"opendir\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dir\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getcwd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"readdir\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"scandir\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"glob\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"exec\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"system\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"escapeshellcmd\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"escapeshellarg\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"shell_exec\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_meta_tags\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"popen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fgets\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fread\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fopen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fscanf\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fstat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"tempnam\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"tmpfile\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"file_get_contents\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fgetcsv\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"realpath\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sys_get_temp_dir\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"filetype\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"lstat\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"realpath_cache_get\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"sprintf\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"vsprintf\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"fsockopen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pfsockopen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"http_build_query\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"request_parse_body\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"image_type_to_mime_type\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"image_type_to_extension\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getimagesize\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getimagesizefromstring\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"phpversion\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"php_sapi_name\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"php_uname\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"php_ini_scanned_files\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"php_ini_loaded_file\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iptcembed\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"iptcparse\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"readlink\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"decbin\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"decoct\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"dechex\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"base_convert\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"number_format\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"microtime\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gettimeofday\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"getrusage\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"pack\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"unpack\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"password_get_info\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"password_hash\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"proc_open\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"proc_get_status\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"quoted_printable_decode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"quoted_printable_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"soundex\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_context_create\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_context_get_params\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_context_get_options\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_context_get_default\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_context_set_default\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_filter_prepend\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_filter_append\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_socket_client\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_socket_server\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_socket_accept\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_socket_recvfrom\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_socket_pair\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_contents\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_meta_data\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_line\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_resolve_include_path\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_wrappers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_transports\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"uniqid\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"parse_url\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"urlencode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"urldecode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"rawurlencode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"rawurldecode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"get_headers\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | (1 as ::core::ffi::c_int) << 23 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_bucket_make_writeable\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_bucket_new\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"stream_get_filters\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int)) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"convert_uuencode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"convert_uudecode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"var_export\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"serialize\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1 | (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"xml_error_string\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"xml_parser_get_option\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zend_test_create_throwing_resource\0" as *const u8
                as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 35]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zip_open\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zip_read\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: MAY_BE_RC1 as uint32_t
                | MAY_BE_RCN as uint32_t
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                    as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"ob_gzhandler\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zlib_get_coding_type\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzfile\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int
                    | ((1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int
                        | (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int)
                    | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                        << 10 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzopen\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zlib_encode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"zlib_decode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzdeflate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzencode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzcompress\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzinflate\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzdecode\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
        _func_info_t {
            name: b"gzuncompress\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
            info: (MAY_BE_RC1
                | ((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int
                    | (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as uint32_t,
            info_func: None,
        },
    ];
    old_func_infos = [_func_info_t {
        name: b"range\0" as *const u8 as *const ::core::ffi::c_char,
        name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as ::core::ffi::c_uint,
        info: 0 as uint32_t,
        info_func: Some(
            zend_range_info
                as unsafe extern "C" fn(*const zend_call_info, *const zend_ssa) -> uint32_t,
        ),
    }];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
