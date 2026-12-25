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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_ini_string(
        name: *const ::core::ffi::c_char,
        name_length: size_t,
        orig: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    static mut compiler_globals: _zend_compiler_globals;
    static mut language_scanner_globals: zend_php_scanner_globals;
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
    pub u: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_4 {
    pub type_info: uint32_t,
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
    pub c2rust_unnamed: C2RustUnnamed_5,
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
pub union C2RustUnnamed_5 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_declarables {
    pub ticks: zend_long,
}
pub type zend_declarables = _zend_declarables;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_file_context {
    pub declarables: zend_declarables,
    pub current_namespace: *mut zend_string,
    pub in_namespace: bool,
    pub has_bracketed_namespaces: bool,
    pub imports: *mut HashTable,
    pub imports_function: *mut HashTable,
    pub imports_const: *mut HashTable,
    pub seen_symbols: HashTable,
}
pub type zend_file_context = _zend_file_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_brk_cont_element {
    pub start: ::core::ffi::c_int,
    pub cont: ::core::ffi::c_int,
    pub brk: ::core::ffi::c_int,
    pub parent: ::core::ffi::c_int,
    pub is_switch: bool,
}
pub type zend_brk_cont_element = _zend_brk_cont_element;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oparray_context {
    pub prev: *mut _zend_oparray_context,
    pub op_array: *mut zend_op_array,
    pub opcodes_size: uint32_t,
    pub vars_size: ::core::ffi::c_int,
    pub literals_size: ::core::ffi::c_int,
    pub fast_call_var: uint32_t,
    pub try_catch_offset: uint32_t,
    pub current_brk_cont: ::core::ffi::c_int,
    pub last_brk_cont: ::core::ffi::c_int,
    pub brk_cont_array: *mut zend_brk_cont_element,
    pub labels: *mut HashTable,
    pub active_property_info_name: *mut zend_string,
    pub active_property_hook_kind: zend_property_hook_kind,
    pub in_jmp_frameless_branch: bool,
    pub has_assigned_to_http_response_header: bool,
}
pub type zend_oparray_context = _zend_oparray_context;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_compiler_globals {
    pub loop_var_stack: zend_stack,
    pub active_class_entry: *mut zend_class_entry,
    pub compiled_filename: *mut zend_string,
    pub zend_lineno: ::core::ffi::c_int,
    pub active_op_array: *mut zend_op_array,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub auto_globals: *mut HashTable,
    pub parse_error: uint8_t,
    pub in_compilation: bool,
    pub short_tags: bool,
    pub unclean_shutdown: bool,
    pub ini_parser_unbuffered_errors: bool,
    pub open_files: zend_llist,
    pub ini_parser_param: *mut _zend_ini_parser_param,
    pub skip_shebang: bool,
    pub increment_lineno: bool,
    pub variable_width_locale: bool,
    pub ascii_compatible_locale: bool,
    pub doc_comment: *mut zend_string,
    pub extra_fn_flags: uint32_t,
    pub compiler_options: uint32_t,
    pub context: zend_oparray_context,
    pub file_context: zend_file_context,
    pub arena: *mut zend_arena,
    pub interned_strings: HashTable,
    pub script_encoding_list: *mut *const zend_encoding,
    pub script_encoding_list_size: size_t,
    pub multibyte: bool,
    pub detect_unicode: bool,
    pub encoding_declared: bool,
    pub interned_strings_fallible: bool,
    pub ast: *mut zend_ast,
    pub ast_arena: *mut zend_arena,
    pub delayed_oplines_stack: zend_stack,
    pub memoized_exprs: *mut HashTable,
    pub memoize_mode: zend_memoize_mode,
    pub map_ptr_real_base: *mut ::core::ffi::c_void,
    pub map_ptr_base: *mut ::core::ffi::c_void,
    pub map_ptr_size: size_t,
    pub map_ptr_last: size_t,
    pub delayed_variance_obligations: *mut HashTable,
    pub delayed_autoloads: *mut HashTable,
    pub unlinked_uses: *mut HashTable,
    pub current_linking_class: *mut zend_class_entry,
    pub rtd_key_counter: uint32_t,
    pub internal_run_time_cache: *mut ::core::ffi::c_void,
    pub internal_run_time_cache_size: uint32_t,
    pub short_circuiting_opnums: zend_stack,
}
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
pub type zend_memoize_mode = ::core::ffi::c_uint;
pub const ZEND_MEMOIZE_FETCH: zend_memoize_mode = 2;
pub const ZEND_MEMOIZE_COMPILE: zend_memoize_mode = 1;
pub const ZEND_MEMOIZE_NONE: zend_memoize_mode = 0;
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
}
pub type zend_encoding = _zend_encoding;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ini_parser_param {
    pub ini_parser_cb: zend_ini_parser_cb_t,
    pub arg: *mut ::core::ffi::c_void,
}
pub type zend_ini_parser_cb_t = Option<
    unsafe extern "C" fn(
        *mut zval,
        *mut zval,
        *mut zval,
        ::core::ffi::c_int,
        *mut ::core::ffi::c_void,
    ) -> (),
>;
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
pub type zend_encoding_fetcher =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *const zend_encoding>;
pub type zend_encoding_name_getter =
    Option<unsafe extern "C" fn(*const zend_encoding) -> *const ::core::ffi::c_char>;
pub type zend_encoding_lexer_compatibility_checker =
    Option<unsafe extern "C" fn(*const zend_encoding) -> bool>;
pub type zend_encoding_detector = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_uchar,
        size_t,
        *mut *const zend_encoding,
        size_t,
    ) -> *const zend_encoding,
>;
pub type zend_encoding_converter = Option<
    unsafe extern "C" fn(
        *mut *mut ::core::ffi::c_uchar,
        *mut size_t,
        *const ::core::ffi::c_uchar,
        size_t,
        *const zend_encoding,
        *const zend_encoding,
    ) -> size_t,
>;
pub type zend_encoding_list_parser = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        size_t,
        *mut *mut *const zend_encoding,
        *mut size_t,
        bool,
    ) -> zend_result,
>;
pub type zend_encoding_internal_encoding_getter =
    Option<unsafe extern "C" fn() -> *const zend_encoding>;
pub type zend_encoding_internal_encoding_setter =
    Option<unsafe extern "C" fn(*const zend_encoding) -> zend_result>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_multibyte_functions {
    pub provider_name: *const ::core::ffi::c_char,
    pub encoding_fetcher: zend_encoding_fetcher,
    pub encoding_name_getter: zend_encoding_name_getter,
    pub lexer_compatibility_checker: zend_encoding_lexer_compatibility_checker,
    pub encoding_detector: zend_encoding_detector,
    pub encoding_converter: zend_encoding_converter,
    pub encoding_list_parser: zend_encoding_list_parser,
    pub internal_encoding_getter: zend_encoding_internal_encoding_getter,
    pub internal_encoding_setter: zend_encoding_internal_encoding_setter,
}
pub type zend_multibyte_functions = _zend_multibyte_functions;
unsafe extern "C" fn dummy_encoding_fetcher(
    mut encoding_name: *const ::core::ffi::c_char,
) -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
unsafe extern "C" fn dummy_encoding_name_getter(
    mut encoding: *const zend_encoding,
) -> *const ::core::ffi::c_char {
    return encoding as *const ::core::ffi::c_char;
}
unsafe extern "C" fn dummy_encoding_lexer_compatibility_checker(
    mut encoding: *const zend_encoding,
) -> bool {
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn dummy_encoding_detector(
    mut string: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut list: *mut *const zend_encoding,
    mut list_size: size_t,
) -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
unsafe extern "C" fn dummy_encoding_converter(
    mut to: *mut *mut ::core::ffi::c_uchar,
    mut to_length: *mut size_t,
    mut from: *const ::core::ffi::c_uchar,
    mut from_length: size_t,
    mut encoding_to: *const zend_encoding,
    mut encoding_from: *const zend_encoding,
) -> size_t {
    return -(1 as ::core::ffi::c_int) as size_t;
}
unsafe extern "C" fn dummy_encoding_list_parser(
    mut encoding_list: *const ::core::ffi::c_char,
    mut encoding_list_len: size_t,
    mut return_list: *mut *mut *const zend_encoding,
    mut return_size: *mut size_t,
    mut persistent: bool,
) -> zend_result {
    *return_list = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(0 as size_t)
    } else if 0 != 0 {
        if 0 as ::core::ffi::c_int <= 8 as ::core::ffi::c_int {
            _emalloc_8()
        } else if 0 as ::core::ffi::c_int <= 16 as ::core::ffi::c_int {
            _emalloc_16()
        } else if 0 as ::core::ffi::c_int <= 24 as ::core::ffi::c_int {
            _emalloc_24()
        } else if 0 as ::core::ffi::c_int <= 32 as ::core::ffi::c_int {
            _emalloc_32()
        } else if 0 as ::core::ffi::c_int <= 40 as ::core::ffi::c_int {
            _emalloc_40()
        } else if 0 as ::core::ffi::c_int <= 48 as ::core::ffi::c_int {
            _emalloc_48()
        } else if 0 as ::core::ffi::c_int <= 56 as ::core::ffi::c_int {
            _emalloc_56()
        } else if 0 as ::core::ffi::c_int <= 64 as ::core::ffi::c_int {
            _emalloc_64()
        } else if 0 as ::core::ffi::c_int <= 80 as ::core::ffi::c_int {
            _emalloc_80()
        } else if 0 as ::core::ffi::c_int <= 96 as ::core::ffi::c_int {
            _emalloc_96()
        } else if 0 as ::core::ffi::c_int <= 112 as ::core::ffi::c_int {
            _emalloc_112()
        } else if 0 as ::core::ffi::c_int <= 128 as ::core::ffi::c_int {
            _emalloc_128()
        } else if 0 as ::core::ffi::c_int <= 160 as ::core::ffi::c_int {
            _emalloc_160()
        } else if 0 as ::core::ffi::c_int <= 192 as ::core::ffi::c_int {
            _emalloc_192()
        } else if 0 as ::core::ffi::c_int <= 224 as ::core::ffi::c_int {
            _emalloc_224()
        } else if 0 as ::core::ffi::c_int <= 256 as ::core::ffi::c_int {
            _emalloc_256()
        } else if 0 as ::core::ffi::c_int <= 320 as ::core::ffi::c_int {
            _emalloc_320()
        } else if 0 as ::core::ffi::c_int <= 384 as ::core::ffi::c_int {
            _emalloc_384()
        } else if 0 as ::core::ffi::c_int <= 448 as ::core::ffi::c_int {
            _emalloc_448()
        } else if 0 as ::core::ffi::c_int <= 512 as ::core::ffi::c_int {
            _emalloc_512()
        } else if 0 as ::core::ffi::c_int <= 640 as ::core::ffi::c_int {
            _emalloc_640()
        } else if 0 as ::core::ffi::c_int <= 768 as ::core::ffi::c_int {
            _emalloc_768()
        } else if 0 as ::core::ffi::c_int <= 896 as ::core::ffi::c_int {
            _emalloc_896()
        } else if 0 as ::core::ffi::c_int <= 1024 as ::core::ffi::c_int {
            _emalloc_1024()
        } else if 0 as ::core::ffi::c_int <= 1280 as ::core::ffi::c_int {
            _emalloc_1280()
        } else if 0 as ::core::ffi::c_int <= 1536 as ::core::ffi::c_int {
            _emalloc_1536()
        } else if 0 as ::core::ffi::c_int <= 1792 as ::core::ffi::c_int {
            _emalloc_1792()
        } else if 0 as ::core::ffi::c_int <= 2048 as ::core::ffi::c_int {
            _emalloc_2048()
        } else if 0 as ::core::ffi::c_int <= 2560 as ::core::ffi::c_int {
            _emalloc_2560()
        } else if 0 as ::core::ffi::c_int <= 3072 as ::core::ffi::c_int {
            _emalloc_3072()
        } else if 0 as size_t <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(0 as size_t)
        } else {
            _emalloc_huge(0 as size_t)
        }
    } else {
        _emalloc(0 as size_t)
    }) as *mut *const zend_encoding;
    *return_size = 0 as size_t;
    return SUCCESS;
}
unsafe extern "C" fn dummy_internal_encoding_getter() -> *const zend_encoding {
    return ::core::ptr::null::<zend_encoding>();
}
unsafe extern "C" fn dummy_internal_encoding_setter(
    mut encoding: *const zend_encoding,
) -> zend_result {
    return FAILURE;
}
static mut multibyte_functions_dummy: zend_multibyte_functions = _zend_multibyte_functions {
    provider_name: ::core::ptr::null::<::core::ffi::c_char>(),
    encoding_fetcher: None,
    encoding_name_getter: None,
    lexer_compatibility_checker: None,
    encoding_detector: None,
    encoding_converter: None,
    encoding_list_parser: None,
    internal_encoding_getter: None,
    internal_encoding_setter: None,
};
static mut multibyte_functions: zend_multibyte_functions = unsafe {
    _zend_multibyte_functions {
        provider_name: ::core::ptr::null::<::core::ffi::c_char>(),
        encoding_fetcher: Some(
            dummy_encoding_fetcher
                as unsafe extern "C" fn(*const ::core::ffi::c_char) -> *const zend_encoding,
        ),
        encoding_name_getter: Some(
            dummy_encoding_name_getter
                as unsafe extern "C" fn(*const zend_encoding) -> *const ::core::ffi::c_char,
        ),
        lexer_compatibility_checker: Some(
            dummy_encoding_lexer_compatibility_checker
                as unsafe extern "C" fn(*const zend_encoding) -> bool,
        ),
        encoding_detector: Some(
            dummy_encoding_detector
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    size_t,
                    *mut *const zend_encoding,
                    size_t,
                ) -> *const zend_encoding,
        ),
        encoding_converter: Some(
            dummy_encoding_converter
                as unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_uchar,
                    *mut size_t,
                    *const ::core::ffi::c_uchar,
                    size_t,
                    *const zend_encoding,
                    *const zend_encoding,
                ) -> size_t,
        ),
        encoding_list_parser: Some(
            dummy_encoding_list_parser
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_char,
                    size_t,
                    *mut *mut *const zend_encoding,
                    *mut size_t,
                    bool,
                ) -> zend_result,
        ),
        internal_encoding_getter: Some(
            dummy_internal_encoding_getter as unsafe extern "C" fn() -> *const zend_encoding,
        ),
        internal_encoding_setter: Some(
            dummy_internal_encoding_setter
                as unsafe extern "C" fn(*const zend_encoding) -> zend_result,
        ),
    }
};
#[no_mangle]
pub static mut zend_multibyte_encoding_utf32be: *const zend_encoding =
    b"UTF-32BE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding;
#[no_mangle]
pub static mut zend_multibyte_encoding_utf32le: *const zend_encoding =
    b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding;
#[no_mangle]
pub static mut zend_multibyte_encoding_utf16be: *const zend_encoding =
    b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding;
#[no_mangle]
pub static mut zend_multibyte_encoding_utf16le: *const zend_encoding =
    b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding;
#[no_mangle]
pub static mut zend_multibyte_encoding_utf8: *const zend_encoding =
    b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char as *const zend_encoding;
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_set_functions(
    mut functions: *const zend_multibyte_functions,
) -> zend_result {
    zend_multibyte_encoding_utf32be = (*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-32BE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::ptr_is_absent(zend_multibyte_encoding_utf32be.is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf32le = (*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-32LE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::ptr_is_absent(zend_multibyte_encoding_utf32le.is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf16be = (*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::ptr_is_absent(zend_multibyte_encoding_utf16be.is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf16le = (*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if crate::zend_type_core::ptr_is_absent(zend_multibyte_encoding_utf16le.is_null()) {
        return FAILURE;
    }
    zend_multibyte_encoding_utf8 = (*functions)
        .encoding_fetcher
        .expect("non-null function pointer")(
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
    );
    if crate::zend_type_core::ptr_is_absent(zend_multibyte_encoding_utf8.is_null()) {
        return FAILURE;
    }
    multibyte_functions_dummy = multibyte_functions;
    multibyte_functions = *functions;
    let mut value: *const ::core::ffi::c_char = zend_ini_string(
        b"zend.script_encoding\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as size_t).wrapping_sub(1 as size_t),
        0 as ::core::ffi::c_int,
    );
    zend_multibyte_set_script_encoding_by_string(value, strlen(value));
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_restore_functions() {
    multibyte_functions = multibyte_functions_dummy;
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_get_functions() -> *const zend_multibyte_functions {
    return if crate::zend_type_core::ptr_is_present(multibyte_functions.provider_name.is_null()) {
        &raw mut multibyte_functions
    } else {
        ::core::ptr::null_mut::<zend_multibyte_functions>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_fetch_encoding(
    mut name: *const ::core::ffi::c_char,
) -> *const zend_encoding {
    return multibyte_functions
        .encoding_fetcher
        .expect("non-null function pointer")(name);
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_get_encoding_name(
    mut encoding: *const zend_encoding,
) -> *const ::core::ffi::c_char {
    return multibyte_functions
        .encoding_name_getter
        .expect("non-null function pointer")(encoding);
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_check_lexer_compatibility(
    mut encoding: *const zend_encoding,
) -> ::core::ffi::c_int {
    return multibyte_functions
        .lexer_compatibility_checker
        .expect("non-null function pointer")(encoding) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_encoding_detector(
    mut string: *const ::core::ffi::c_uchar,
    mut length: size_t,
    mut list: *mut *const zend_encoding,
    mut list_size: size_t,
) -> *const zend_encoding {
    return multibyte_functions
        .encoding_detector
        .expect("non-null function pointer")(string, length, list, list_size);
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_encoding_converter(
    mut to: *mut *mut ::core::ffi::c_uchar,
    mut to_length: *mut size_t,
    mut from: *const ::core::ffi::c_uchar,
    mut from_length: size_t,
    mut encoding_to: *const zend_encoding,
    mut encoding_from: *const zend_encoding,
) -> size_t {
    return multibyte_functions
        .encoding_converter
        .expect("non-null function pointer")(
        to,
        to_length,
        from,
        from_length,
        encoding_to,
        encoding_from,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_parse_encoding_list(
    mut encoding_list: *const ::core::ffi::c_char,
    mut encoding_list_len: size_t,
    mut return_list: *mut *mut *const zend_encoding,
    mut return_size: *mut size_t,
    mut persistent: bool,
) -> zend_result {
    return multibyte_functions
        .encoding_list_parser
        .expect("non-null function pointer")(
        encoding_list,
        encoding_list_len,
        return_list,
        return_size,
        persistent,
    );
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_get_internal_encoding() -> *const zend_encoding {
    return multibyte_functions
        .internal_encoding_getter
        .expect("non-null function pointer")();
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_get_script_encoding() -> *const zend_encoding {
    return language_scanner_globals.script_encoding;
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_set_script_encoding(
    mut encoding_list: *mut *const zend_encoding,
    mut encoding_list_size: size_t,
) -> zend_result {
    if crate::zend_type_core::ptr_is_present(compiler_globals.script_encoding_list.is_null()) {
        free(
            compiler_globals.script_encoding_list as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
        );
    }
    compiler_globals.script_encoding_list = encoding_list;
    compiler_globals.script_encoding_list_size = encoding_list_size;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_set_internal_encoding(
    mut encoding: *const zend_encoding,
) -> zend_result {
    return multibyte_functions
        .internal_encoding_setter
        .expect("non-null function pointer")(encoding);
}
#[no_mangle]
pub unsafe extern "C" fn zend_multibyte_set_script_encoding_by_string(
    mut new_value: *const ::core::ffi::c_char,
    mut new_value_length: size_t,
) -> zend_result {
    let mut list: *mut *const zend_encoding = ::core::ptr::null_mut::<*const zend_encoding>();
    let mut size: size_t = 0 as size_t;
    if crate::zend_type_core::ptr_is_absent(new_value.is_null()) {
        zend_multibyte_set_script_encoding(
            ::core::ptr::null_mut::<*const zend_encoding>(),
            0 as size_t,
        );
        return SUCCESS;
    }
    if FAILURE as ::core::ffi::c_int
        == zend_multibyte_parse_encoding_list(
            new_value,
            new_value_length,
            &raw mut list,
            &raw mut size,
            1 as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    if crate::zend_type_core::value_is_zero(size) {
        if 1 as ::core::ffi::c_int != 0 {
            free(list as *mut ::core::ffi::c_void);
        } else {
            _efree(list as *mut ::core::ffi::c_void);
        };
        return FAILURE;
    }
    if FAILURE as ::core::ffi::c_int
        == zend_multibyte_set_script_encoding(list, size) as ::core::ffi::c_int
    {
        return FAILURE;
    }
    return SUCCESS;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
