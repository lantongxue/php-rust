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
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}

extern "C" {
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strspn(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
    fn zend_wrong_parameter_error(
        error_code: ::core::ffi::c_int,
        num: uint32_t,
        name: *mut ::core::ffi::c_char,
        expected_type: zend_expected_type,
        arg: *mut zval,
    );
    fn zend_argument_value_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn zend_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: uint32_t,
    ) -> bool;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _estrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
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
    pub u1: C2RustUnnamed_1,
    pub u2: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub union C2RustUnnamed_1 {
    pub type_info: uint32_t,
    pub v: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub type_0: uint8_t,
    pub type_flags: uint8_t,
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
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
    pub ww: C2RustUnnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub w1: uint32_t,
    pub w2: uint32_t,
}
pub type zend_function = _zend_function;
#[derive(Copy, Clone)]
#[repr(C)]
pub union _zend_function {
    pub type_0: uint8_t,
    pub quick_arg_flags: uint32_t,
    pub common: C2RustUnnamed_15,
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
    pub u: C2RustUnnamed_7,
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
    pub u: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub v: C2RustUnnamed_8,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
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
    pub c2rust_unnamed: C2RustUnnamed_14,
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
    pub c2rust_unnamed_0: C2RustUnnamed_13,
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
    pub c2rust_unnamed_1: C2RustUnnamed_12,
    pub trait_names: *mut zend_class_name,
    pub trait_aliases: *mut *mut zend_trait_alias,
    pub trait_precedences: *mut *mut zend_trait_precedence,
    pub attributes: *mut HashTable,
    pub enum_backing_type: uint32_t,
    pub backed_enum_table: *mut HashTable,
    pub doc_comment: *mut zend_string,
    pub info: C2RustUnnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_9 {
    pub user: C2RustUnnamed_11,
    pub internal: C2RustUnnamed_10,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub builtin_functions: *const _zend_function_entry,
    pub module: *mut _zend_module_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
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
pub union C2RustUnnamed_12 {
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
pub union C2RustUnnamed_13 {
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
pub union C2RustUnnamed_14 {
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
pub struct C2RustUnnamed_15 {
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
pub type _zend_expected_type = ::core::ffi::c_uint;
pub const Z_EXPECTED_LAST: _zend_expected_type = 34;
pub const Z_EXPECTED_OBJECT_OR_STRING_OR_NULL: _zend_expected_type = 33;
pub const Z_EXPECTED_OBJECT_OR_STRING: _zend_expected_type = 32;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME_OR_NULL: _zend_expected_type = 31;
pub const Z_EXPECTED_OBJECT_OR_CLASS_NAME: _zend_expected_type = 30;
pub const Z_EXPECTED_STRING_OR_LONG_OR_NULL: _zend_expected_type = 29;
pub const Z_EXPECTED_STRING_OR_LONG: _zend_expected_type = 28;
pub const Z_EXPECTED_ARRAY_OR_STRING_OR_NULL: _zend_expected_type = 27;
pub const Z_EXPECTED_ARRAY_OR_STRING: _zend_expected_type = 26;
pub const Z_EXPECTED_NUMBER_OR_STRING_OR_NULL: _zend_expected_type = 25;
pub const Z_EXPECTED_NUMBER_OR_STRING: _zend_expected_type = 24;
pub const Z_EXPECTED_NUMBER_OR_NULL: _zend_expected_type = 23;
pub const Z_EXPECTED_NUMBER: _zend_expected_type = 22;
pub const Z_EXPECTED_DOUBLE_OR_NULL: _zend_expected_type = 21;
pub const Z_EXPECTED_DOUBLE: _zend_expected_type = 20;
pub const Z_EXPECTED_OBJECT_OR_NULL: _zend_expected_type = 19;
pub const Z_EXPECTED_OBJECT: _zend_expected_type = 18;
pub const Z_EXPECTED_PATH_OR_NULL: _zend_expected_type = 17;
pub const Z_EXPECTED_PATH: _zend_expected_type = 16;
pub const Z_EXPECTED_RESOURCE_OR_NULL: _zend_expected_type = 15;
pub const Z_EXPECTED_RESOURCE: _zend_expected_type = 14;
pub const Z_EXPECTED_FUNC_OR_NULL: _zend_expected_type = 13;
pub const Z_EXPECTED_FUNC: _zend_expected_type = 12;
pub const Z_EXPECTED_ITERABLE_OR_NULL: _zend_expected_type = 11;
pub const Z_EXPECTED_ITERABLE: _zend_expected_type = 10;
pub const Z_EXPECTED_ARRAY_OR_LONG_OR_NULL: _zend_expected_type = 9;
pub const Z_EXPECTED_ARRAY_OR_LONG: _zend_expected_type = 8;
pub const Z_EXPECTED_ARRAY_OR_NULL: _zend_expected_type = 7;
pub const Z_EXPECTED_ARRAY: _zend_expected_type = 6;
pub const Z_EXPECTED_STRING_OR_NULL: _zend_expected_type = 5;
pub const Z_EXPECTED_STRING: _zend_expected_type = 4;
pub const Z_EXPECTED_BOOL_OR_NULL: _zend_expected_type = 3;
pub const Z_EXPECTED_BOOL: _zend_expected_type = 2;
pub const Z_EXPECTED_LONG_OR_NULL: _zend_expected_type = 1;
pub const Z_EXPECTED_LONG: _zend_expected_type = 0;
pub type zend_expected_type = _zend_expected_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct special_forms_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: uint8_t,
    pub order: ::core::ffi::c_int,
}
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const IS_ARRAY_EX: ::core::ffi::c_int = IS_ARRAY
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT
    | IS_TYPE_COLLECTABLE << Z_TYPE_FLAGS_SHIFT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_try_delref(mut p: *mut zend_refcounted_h) {
    let mut current_block_3: u64;
    if (*p).u.type_info & GC_IMMUTABLE as uint32_t == 0 {
        current_block_3 = 18088007599891946824;
    } else {
        current_block_3 = 4644295000439058019;
    }
    match current_block_3 {
        18088007599891946824 => {
            (*p).refcount = (*p).refcount.wrapping_sub(1);
        }
        _ => {}
    };
}
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const ZEND_PARSE_PARAMS_QUIET: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZPP_ERROR_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZPP_ERROR_WRONG_ARG: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str_ex(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
    mut frameless: bool,
) -> bool {
    let mut current_block_10: u64;
    if (zval_get_type(arg) as ::core::ffi::c_int == 6 as ::core::ffi::c_int)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_10 = 18088007599891946824;
    } else {
        current_block_10 = 9188997750422900590;
    }
    match current_block_10 {
        9188997750422900590 => {
            let mut current_block_9: u64;
            if check_null as ::core::ffi::c_int != 0
                && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL
            {
                current_block_9 = 8258075665625361029;
            } else {
                current_block_9 = 4988723283678924448;
            }
            match current_block_9 {
                4988723283678924448 => {
                    let mut current_block_7: u64;
                    if frameless {
                        current_block_7 = 715039052867723359;
                    } else {
                        current_block_7 = 735147466149431745;
                    }
                    match current_block_7 {
                        735147466149431745 => {
                            return zend_parse_arg_str_slow(arg, dest, arg_num);
                        }
                        _ => return zend_flf_parse_arg_str_slow(arg, dest, arg_num),
                    }
                }
                _ => {
                    *dest = ::core::ptr::null_mut::<zend_string>();
                }
            }
        }
        _ => {
            *dest = (*arg).value.str_0 as *mut zend_string;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_str(
    mut arg: *mut zval,
    mut dest: *mut *mut zend_string,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    return zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_parse_arg_string(
    mut arg: *mut zval,
    mut dest: *mut *mut ::core::ffi::c_char,
    mut dest_len: *mut size_t,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    let mut str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut current_block_1: u64;
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 6239978542346980191;
    }
    match current_block_1 {
        6239978542346980191 => {}
        _ => return 0 as ::core::ffi::c_int != 0,
    }
    let mut current_block_8: u64;
    if check_null as ::core::ffi::c_int != 0
        && str.is_null() as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_8 = 14916268686031723178;
    } else {
        current_block_8 = 14155750587950065367;
    }
    match current_block_8 {
        14155750587950065367 => {
            *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
            *dest_len = (*str).len;
        }
        _ => {
            *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
            *dest_len = 0 as size_t;
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_canonicalize_version(
    mut version: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: size_t = strlen(version);
    let mut buf: *mut ::core::ffi::c_char = _safe_emalloc(len, 2 as size_t, 1 as size_t)
        as *mut ::core::ffi::c_char;
    let mut q: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lp: ::core::ffi::c_char = 0;
    let mut lq: ::core::ffi::c_char = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut current_block_2: u64;
    if len == 0 as size_t {
        current_block_2 = 16668937799742929182;
    } else {
        current_block_2 = 12675440807659640239;
    }
    match current_block_2 {
        12675440807659640239 => {}
        _ => {
            *buf = '\0' as i32 as ::core::ffi::c_char;
            return buf;
        }
    }
    p = version;
    q = buf;
    let fresh0 = p;
    p = p.offset(1);
    lp = *fresh0;
    let fresh1 = q;
    q = q.offset(1);
    *fresh1 = lp;
    while *p != 0 {
        lq = *q.offset(-(1 as ::core::ffi::c_int as isize));
        let mut current_block_24: u64;
        if *p as ::core::ffi::c_int == '-' as i32
            || *p as ::core::ffi::c_int == '_' as i32
            || *p as ::core::ffi::c_int == '+' as i32
        {
            current_block_24 = 11006700562992250127;
        } else {
            current_block_24 = 7351195479953500246;
        }
        match current_block_24 {
            7351195479953500246 => {
                let mut current_block_23: u64;
                if *(*__ctype_b_loc())
                    .offset(lp as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                    && lp as ::core::ffi::c_int != '.' as i32
                    && (*(*__ctype_b_loc())
                        .offset(
                            *p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int != 0
                        && *p as ::core::ffi::c_int != '.' as i32)
                    || *(*__ctype_b_loc())
                        .offset(
                            lp as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int != 0
                        && lp as ::core::ffi::c_int != '.' as i32
                        && (*(*__ctype_b_loc())
                            .offset(
                                *p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int == 0
                            && *p as ::core::ffi::c_int != '.' as i32)
                {
                    current_block_23 = 13536709405535804910;
                } else {
                    current_block_23 = 17965632435239708295;
                }
                match current_block_23 {
                    17965632435239708295 => {
                        let mut current_block_22: u64;
                        if *(*__ctype_b_loc())
                            .offset(
                                *p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int == 0
                        {
                            current_block_22 = 9606288038608642794;
                        } else {
                            current_block_22 = 17407779659766490442;
                        }
                        match current_block_22 {
                            17407779659766490442 => {
                                let fresh6 = q;
                                q = q.offset(1);
                                *fresh6 = *p;
                            }
                            _ => {
                                let mut current_block_18: u64;
                                if lq as ::core::ffi::c_int != '.' as i32 {
                                    current_block_18 = 8831408221741692167;
                                } else {
                                    current_block_18 = 8457315219000651999;
                                }
                                match current_block_18 {
                                    8831408221741692167 => {
                                        let fresh5 = q;
                                        q = q.offset(1);
                                        *fresh5 = '.' as i32 as ::core::ffi::c_char;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    _ => {
                        let mut current_block_13: u64;
                        if lq as ::core::ffi::c_int != '.' as i32 {
                            current_block_13 = 12209867499936983673;
                        } else {
                            current_block_13 = 12800627514080957624;
                        }
                        match current_block_13 {
                            12209867499936983673 => {
                                let fresh3 = q;
                                q = q.offset(1);
                                *fresh3 = '.' as i32 as ::core::ffi::c_char;
                            }
                            _ => {}
                        }
                        let fresh4 = q;
                        q = q.offset(1);
                        *fresh4 = *p;
                    }
                }
            }
            _ => {
                let mut current_block_9: u64;
                if lq as ::core::ffi::c_int != '.' as i32 {
                    current_block_9 = 10886091980245723256;
                } else {
                    current_block_9 = 1394248824506584008;
                }
                match current_block_9 {
                    10886091980245723256 => {
                        let fresh2 = q;
                        q = q.offset(1);
                        *fresh2 = '.' as i32 as ::core::ffi::c_char;
                    }
                    _ => {}
                }
            }
        }
        let fresh7 = p;
        p = p.offset(1);
        lp = *fresh7;
    }
    let mut current_block_32: u64;
    if *q.offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int == '.' as i32
    {
        current_block_32 = 10043043949733653460;
    } else {
        current_block_32 = 13472856163611868459;
    }
    match current_block_32 {
        13472856163611868459 => {
            *q = '\0' as i32 as ::core::ffi::c_char;
        }
        _ => {
            *q.offset(-(1 as ::core::ffi::c_int as isize)) = '\0' as i32
                as ::core::ffi::c_char;
        }
    }
    return buf;
}
unsafe extern "C" fn compare_special_version_forms(
    mut form1: *mut ::core::ffi::c_char,
    mut form2: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut found1: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut found2: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut special_forms: [special_forms_t; 11] = [
        special_forms_t {
            name: b"dev\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 0 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"alpha\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 1 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"a\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 1 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"beta\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 2 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"b\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 2 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"RC\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 3 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"rc\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 3 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"#\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 4 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"pl\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 5 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: b"p\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as uint8_t,
            order: 5 as ::core::ffi::c_int,
        },
        special_forms_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as uint8_t,
            order: 0 as ::core::ffi::c_int,
        },
    ];
    let mut pp: *mut special_forms_t = ::core::ptr::null_mut::<special_forms_t>();
    let mut current_block_1: u64;
    pp = &raw mut special_forms as *mut special_forms_t;
    while !pp.is_null() && !(*pp).name.is_null() {
        if strncmp(form1, (*pp).name, (*pp).name_len as size_t)
            == 0 as ::core::ffi::c_int
        {
            current_block_1 = 16658872821858055392;
        } else {
            current_block_1 = 6239978542346980191;
        }
        match current_block_1 {
            6239978542346980191 => {
                pp = pp.offset(1);
            }
            _ => {
                found1 = (*pp).order;
                break;
            }
        }
    }
    let mut current_block_4: u64;
    pp = &raw mut special_forms as *mut special_forms_t;
    while !pp.is_null() && !(*pp).name.is_null() {
        if strncmp(form2, (*pp).name, (*pp).name_len as size_t)
            == 0 as ::core::ffi::c_int
        {
            current_block_4 = 14523784380283086299;
        } else {
            current_block_4 = 2473556513754201174;
        }
        match current_block_4 {
            2473556513754201174 => {
                pp = pp.offset(1);
            }
            _ => {
                found2 = (*pp).order;
                break;
            }
        }
    }
    return if found1 - found2 != 0 {
        if found1 - found2 < 0 as ::core::ffi::c_int {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn compare_numeric_version_forms(
    mut num1: *const ::core::ffi::c_char,
    mut num2: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    while *num1 as ::core::ffi::c_int == '0' as i32 {
        num1 = num1.offset(1);
    }
    while *num2 as ::core::ffi::c_int == '0' as i32 {
        num2 = num2.offset(1);
    }
    let mut len1: size_t = strspn(
        num1,
        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
    ) as size_t;
    let mut len2: size_t = strspn(
        num2,
        b"0123456789\0" as *const u8 as *const ::core::ffi::c_char,
    ) as size_t;
    let mut current_block_7: u64;
    if len1 != len2 {
        current_block_7 = 15619007995458559411;
    } else {
        current_block_7 = 7351195479953500246;
    }
    match current_block_7 {
        7351195479953500246 => {}
        _ => {
            return if len1 == len2 {
                0 as ::core::ffi::c_int
            } else if len1 < len2 {
                -(1 as ::core::ffi::c_int)
            } else {
                1 as ::core::ffi::c_int
            };
        }
    }
    return if memcmp(
        num1 as *const ::core::ffi::c_void,
        num2 as *const ::core::ffi::c_void,
        len1,
    ) != 0
    {
        if memcmp(
            num1 as *const ::core::ffi::c_void,
            num2 as *const ::core::ffi::c_void,
            len1,
        ) < 0 as ::core::ffi::c_int
        {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        }
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn php_version_compare(
    mut orig_ver1: *const ::core::ffi::c_char,
    mut orig_ver2: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ver1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ver2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut compare: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut current_block_5: u64;
    if *orig_ver1 == 0 || *orig_ver2 == 0 {
        current_block_5 = 6239978542346980191;
    } else {
        current_block_5 = 15427931788582360902;
    }
    match current_block_5 {
        15427931788582360902 => {}
        _ => {
            let mut current_block_3: u64;
            if *orig_ver1 == 0 && *orig_ver2 == 0 {
                current_block_3 = 4988723283678924448;
            } else {
                current_block_3 = 14916268686031723178;
            }
            match current_block_3 {
                14916268686031723178 => {
                    return if *orig_ver1 as ::core::ffi::c_int != 0 {
                        1 as ::core::ffi::c_int
                    } else {
                        -(1 as ::core::ffi::c_int)
                    };
                }
                _ => return 0 as ::core::ffi::c_int,
            }
        }
    }
    let mut current_block_10: u64;
    if *orig_ver1.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '#' as i32
    {
        current_block_10 = 6483416627284290920;
    } else {
        current_block_10 = 2473556513754201174;
    }
    match current_block_10 {
        2473556513754201174 => {
            ver1 = php_canonicalize_version(orig_ver1);
        }
        _ => {
            ver1 = _estrdup(orig_ver1);
        }
    }
    let mut current_block_15: u64;
    if *orig_ver2.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '#' as i32
    {
        current_block_15 = 13109137661213826276;
    } else {
        current_block_15 = 2868539653012386629;
    }
    match current_block_15 {
        2868539653012386629 => {
            ver2 = php_canonicalize_version(orig_ver2);
        }
        _ => {
            ver2 = _estrdup(orig_ver2);
        }
    }
    n1 = ver1;
    p1 = n1;
    n2 = ver2;
    p2 = n2;
    while *p1 as ::core::ffi::c_int != 0 && *p2 as ::core::ffi::c_int != 0
        && !n1.is_null() && !n2.is_null()
    {
        let mut current_block_20: u64;
        n1 = strchr(p1, '.' as i32);
        if !n1.is_null() {
            current_block_20 = 12039483399334584727;
        } else {
            current_block_20 = 6009453772311597924;
        }
        match current_block_20 {
            12039483399334584727 => {
                *n1 = '\0' as i32 as ::core::ffi::c_char;
            }
            _ => {}
        }
        let mut current_block_23: u64;
        n2 = strchr(p2, '.' as i32);
        if !n2.is_null() {
            current_block_23 = 6057473163062296781;
        } else {
            current_block_23 = 26972500619410423;
        }
        match current_block_23 {
            6057473163062296781 => {
                *n2 = '\0' as i32 as ::core::ffi::c_char;
            }
            _ => {}
        }
        let mut current_block_35: u64;
        if *(*__ctype_b_loc())
            .offset(*p1 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
            && *(*__ctype_b_loc())
                .offset(*p2 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                    as ::core::ffi::c_int != 0
        {
            current_block_35 = 5601891728916014340;
        } else {
            current_block_35 = 4495394744059808450;
        }
        match current_block_35 {
            4495394744059808450 => {
                let mut current_block_34: u64;
                if *(*__ctype_b_loc())
                    .offset(*p1 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                        as ::core::ffi::c_int == 0
                    && *(*__ctype_b_loc())
                        .offset(
                            *p2 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int == 0
                {
                    current_block_34 = 5634871135123216486;
                } else {
                    current_block_34 = 11307063007268554308;
                }
                match current_block_34 {
                    11307063007268554308 => {
                        let mut current_block_32: u64;
                        if *(*__ctype_b_loc())
                            .offset(
                                *p1 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int != 0
                        {
                            current_block_32 = 16203760046146113240;
                        } else {
                            current_block_32 = 7172762164747879670;
                        }
                        match current_block_32 {
                            7172762164747879670 => {
                                compare = compare_special_version_forms(
                                    p1,
                                    b"#N#\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                );
                            }
                            _ => {
                                compare = compare_special_version_forms(
                                    b"#N#\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    p2,
                                );
                            }
                        }
                    }
                    _ => {
                        compare = compare_special_version_forms(p1, p2);
                    }
                }
            }
            _ => {
                compare = compare_numeric_version_forms(p1, p2);
            }
        }
        if compare != 0 as ::core::ffi::c_int {
            break;
        }
        let mut current_block_38: u64;
        if !n1.is_null() {
            current_block_38 = 18377268871191777778;
        } else {
            current_block_38 = 18153031941552419006;
        }
        match current_block_38 {
            18377268871191777778 => {
                p1 = n1.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {}
        }
        let mut current_block_41: u64;
        if !n2.is_null() {
            current_block_41 = 7333393191927787629;
        } else {
            current_block_41 = 6450636197030046351;
        }
        match current_block_41 {
            7333393191927787629 => {
                p2 = n2.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {}
        }
    }
    let mut current_block_58: u64;
    if compare == 0 as ::core::ffi::c_int {
        current_block_58 = 7659304154607701039;
    } else {
        current_block_58 = 9627623479216730126;
    }
    match current_block_58 {
        7659304154607701039 => {
            let mut current_block_56: u64;
            if !n1.is_null() {
                current_block_56 = 14072441030219150333;
            } else {
                current_block_56 = 13131896068329595644;
            }
            match current_block_56 {
                13131896068329595644 => {
                    let mut current_block_55: u64;
                    if !n2.is_null() {
                        current_block_55 = 1356832168064818221;
                    } else {
                        current_block_55 = 14220266465818359136;
                    }
                    match current_block_55 {
                        1356832168064818221 => {
                            let mut current_block_53: u64;
                            if *(*__ctype_b_loc())
                                .offset(
                                    *p2 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                                ) as ::core::ffi::c_int
                                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int != 0
                            {
                                current_block_53 = 9441801433784995173;
                            } else {
                                current_block_53 = 14447253356787937536;
                            }
                            match current_block_53 {
                                14447253356787937536 => {
                                    compare = php_version_compare(
                                        b"#N#\0" as *const u8 as *const ::core::ffi::c_char,
                                        p2,
                                    );
                                }
                                _ => {
                                    compare = -(1 as ::core::ffi::c_int);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                _ => {
                    let mut current_block_47: u64;
                    if *(*__ctype_b_loc())
                        .offset(
                            *p1 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                        ) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int != 0
                    {
                        current_block_47 = 11743904203796629665;
                    } else {
                        current_block_47 = 15090052786889560393;
                    }
                    match current_block_47 {
                        15090052786889560393 => {
                            compare = php_version_compare(
                                p1,
                                b"#N#\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                        _ => {
                            compare = 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
        }
        _ => {}
    }
    _efree(ver1 as *mut ::core::ffi::c_void);
    _efree(ver2 as *mut ::core::ffi::c_void);
    return compare;
}
#[no_mangle]
pub unsafe extern "C" fn zif_version_compare(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut v1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut v2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut op: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut v1_len: size_t = 0;
    let mut v2_len: size_t = 0;
    let mut compare: ::core::ffi::c_int = 0;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    let mut current_block_100: u64;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        current_block_100 = 5399440093318478209;
    } else {
        current_block_100 = 1054647088692577877;
    }
    match current_block_100 {
        5399440093318478209 => {
            let mut current_block_8: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_8 = 1856101646708284338;
            } else {
                current_block_8 = 12599329904712511516;
            }
            match current_block_8 {
                1856101646708284338 => {
                    zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
                }
                _ => {}
            }
            _error_code = ZPP_ERROR_FAILURE;
        }
        _ => {
            _real_arg = (execute_data as *mut zval)
                .offset(
                    (ZEND_CALL_FRAME_SLOT
                        + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
                );
            _i = _i.wrapping_add(1);
            if _optional {
                current_block_100 = 2370887241019905314;
            } else {
                current_block_100 = 12147880666119273379;
            }
            match current_block_100 {
                2370887241019905314 => {
                    if (_i > _num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_100 = 11995618668192240200;
                    } else {
                        current_block_100 = 12147880666119273379;
                    }
                }
                _ => {}
            }
            match current_block_100 {
                11995618668192240200 => {}
                _ => {
                    _real_arg = _real_arg.offset(1);
                    _arg = _real_arg;
                    if !zend_parse_arg_string(
                        _arg,
                        &raw mut v1,
                        &raw mut v1_len,
                        0 as ::core::ffi::c_int != 0,
                        _i,
                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                    {
                        current_block_100 = 2543120759711851213;
                    } else {
                        current_block_100 = 14447253356787937536;
                    }
                    match current_block_100 {
                        2543120759711851213 => {
                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                            } else {
                                Z_EXPECTED_STRING as ::core::ffi::c_int
                            }) as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                        _ => {
                            _i = _i.wrapping_add(1);
                            if _optional {
                                current_block_100 = 10150597327160359210;
                            } else {
                                current_block_100 = 14220266465818359136;
                            }
                            match current_block_100 {
                                10150597327160359210 => {
                                    if (_i > _num_args) as ::core::ffi::c_int
                                        as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 11995618668192240200;
                                    } else {
                                        current_block_100 = 14220266465818359136;
                                    }
                                }
                                _ => {}
                            }
                            match current_block_100 {
                                11995618668192240200 => {}
                                _ => {
                                    _real_arg = _real_arg.offset(1);
                                    _arg = _real_arg;
                                    if !zend_parse_arg_string(
                                        _arg,
                                        &raw mut v2,
                                        &raw mut v2_len,
                                        0 as ::core::ffi::c_int != 0,
                                        _i,
                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                    {
                                        current_block_100 = 7419121793134201633;
                                    } else {
                                        current_block_100 = 9437375157805982253;
                                    }
                                    match current_block_100 {
                                        9437375157805982253 => {
                                            _optional = 1 as ::core::ffi::c_int != 0;
                                            _i = _i.wrapping_add(1);
                                            if _optional {
                                                current_block_100 = 10809827304263610514;
                                            } else {
                                                current_block_100 = 7318352876044315808;
                                            }
                                            match current_block_100 {
                                                10809827304263610514 => {
                                                    if (_i > _num_args) as ::core::ffi::c_int
                                                        as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_100 = 11995618668192240200;
                                                    } else {
                                                        current_block_100 = 7318352876044315808;
                                                    }
                                                }
                                                _ => {}
                                            }
                                            match current_block_100 {
                                                11995618668192240200 => {}
                                                _ => {
                                                    _real_arg = _real_arg.offset(1);
                                                    _arg = _real_arg;
                                                    if !zend_parse_arg_str(
                                                        _arg,
                                                        &raw mut op,
                                                        1 as ::core::ffi::c_int != 0,
                                                        _i,
                                                    ) as ::core::ffi::c_int as ::core::ffi::c_long != 0
                                                    {
                                                        current_block_100 = 10301740260014665685;
                                                    } else {
                                                        current_block_100 = 11995618668192240200;
                                                    }
                                                    match current_block_100 {
                                                        11995618668192240200 => {}
                                                        _ => {
                                                            _expected_type = (if 1 as ::core::ffi::c_int != 0 {
                                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                                            } else {
                                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                                            }) as zend_expected_type;
                                                            _error_code = ZPP_ERROR_WRONG_ARG;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _ => {
                                            _expected_type = (if 0 as ::core::ffi::c_int != 0 {
                                                Z_EXPECTED_STRING_OR_NULL as ::core::ffi::c_int
                                            } else {
                                                Z_EXPECTED_STRING as ::core::ffi::c_int
                                            }) as zend_expected_type;
                                            _error_code = ZPP_ERROR_WRONG_ARG;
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
    let mut current_block_106: u64;
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        current_block_106 = 9521147444787763968;
    } else {
        current_block_106 = 16593409533420678784;
    }
    match current_block_106 {
        16593409533420678784 => {}
        _ => {
            let mut current_block_103: u64;
            if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
                current_block_103 = 14155412868135599428;
            } else {
                current_block_103 = 5846959088466685742;
            }
            match current_block_103 {
                14155412868135599428 => {
                    zend_wrong_parameter_error(
                        _error_code,
                        _i,
                        _error,
                        _expected_type,
                        _arg,
                    );
                }
                _ => {}
            }
            return;
        }
    }
    compare = php_version_compare(v1, v2);
    let mut current_block_118: u64;
    if op.is_null() {
        current_block_118 = 11674240781755647963;
    } else {
        current_block_118 = 1013506999122146761;
    }
    match current_block_118 {
        1013506999122146761 => {}
        _ => {
            let mut __z_2: *mut zval = return_value;
            (*__z_2).value.lval = compare as zend_long;
            (*__z_2).u1.type_info = IS_LONG as uint32_t;
            return;
        }
    }
    let mut current_block_126: u64;
    if zend_string_equals_cstr(
        op,
        b"<\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"lt\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_126 = 14027225908442187354;
    } else {
        current_block_126 = 10241167629170301496;
    }
    match current_block_126 {
        10241167629170301496 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == -(1 as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_134: u64;
    if zend_string_equals_cstr(
        op,
        b"<=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"le\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_134 = 16696653877814833746;
    } else {
        current_block_134 = 5590933039760577279;
    }
    match current_block_134 {
        5590933039760577279 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != 1 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_142: u64;
    if zend_string_equals_cstr(
        op,
        b">\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"gt\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_142 = 12625034345703806147;
    } else {
        current_block_142 = 17394276730598727748;
    }
    match current_block_142 {
        17394276730598727748 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == 1 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_150: u64;
    if zend_string_equals_cstr(
        op,
        b">=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"ge\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_150 = 14579489411542934868;
    } else {
        current_block_150 = 939350892795860671;
    }
    match current_block_150 {
        939350892795860671 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != -(1 as ::core::ffi::c_int) {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_158: u64;
    if zend_string_equals_cstr(
        op,
        b"==\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"=\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"eq\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_158 = 10570719081292997246;
    } else {
        current_block_158 = 13895078145312174667;
    }
    match current_block_158 {
        13895078145312174667 => {}
        _ => {
            (*return_value).u1.type_info = (if compare == 0 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    let mut current_block_166: u64;
    if zend_string_equals_cstr(
        op,
        b"!=\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
            .wrapping_sub(1 as size_t),
    ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"<>\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
        || zend_string_equals_cstr(
            op,
            b"ne\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) as ::core::ffi::c_int != 0
    {
        current_block_166 = 14957879348977399331;
    } else {
        current_block_166 = 5393508166988163885;
    }
    match current_block_166 {
        5393508166988163885 => {}
        _ => {
            (*return_value).u1.type_info = (if compare != 0 as ::core::ffi::c_int {
                IS_TRUE
            } else {
                IS_FALSE
            }) as uint32_t;
            return;
        }
    }
    zend_argument_value_error(
        3 as uint32_t,
        b"must be a valid comparison operator\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
