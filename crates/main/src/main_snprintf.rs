// Reuse round 4's hand-written SysV VaListImpl (zend_API.rs)
// instead of a local copy; stable Rust has no VaListImpl and
// no VaList::arg / VaList::as_va_list (E0599).
use crate::zend_API::VaListImpl;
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn vasprintf(
        __ptr: *mut *mut ::core::ffi::c_char,
        __f: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_freedtoa(s: *mut ::core::ffi::c_char);
    fn zend_dtoa(
        _d: ::core::ffi::c_double,
        mode: ::core::ffi::c_int,
        ndigits: ::core::ffi::c_int,
        decpt: *mut ::core::ffi::c_int,
        sign: *mut bool,
        rve: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn localeconv() -> *mut lconv;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type ssize_t = isize;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type intmax_t = ::libc::intmax_t;
pub type uintmax_t = ::libc::uintmax_t;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type ptrdiff_t = isize;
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
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_15 = 8;
pub const _ISpunct: C2RustUnnamed_15 = 4;
pub const _IScntrl: C2RustUnnamed_15 = 2;
pub const _ISblank: C2RustUnnamed_15 = 1;
pub const _ISgraph: C2RustUnnamed_15 = 32768;
pub const _ISprint: C2RustUnnamed_15 = 16384;
pub const _ISspace: C2RustUnnamed_15 = 8192;
pub const _ISxdigit: C2RustUnnamed_15 = 4096;
pub const _ISdigit: C2RustUnnamed_15 = 2048;
pub const _ISalpha: C2RustUnnamed_15 = 1024;
pub const _ISlower: C2RustUnnamed_15 = 512;
pub const _ISupper: C2RustUnnamed_15 = 256;
pub type buffy = buf_area;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct buf_area {
    pub buf_end: *mut ::core::ffi::c_char,
    pub nextb: *mut ::core::ffi::c_char,
}
pub const LEFT: C2RustUnnamed_16 = 0;
pub type C2RustUnnamed_16 = ::core::ffi::c_uint;
pub const RIGHT: C2RustUnnamed_16 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lconv {
    pub decimal_point: *mut ::core::ffi::c_char,
    pub thousands_sep: *mut ::core::ffi::c_char,
    pub grouping: *mut ::core::ffi::c_char,
    pub int_curr_symbol: *mut ::core::ffi::c_char,
    pub currency_symbol: *mut ::core::ffi::c_char,
    pub mon_decimal_point: *mut ::core::ffi::c_char,
    pub mon_thousands_sep: *mut ::core::ffi::c_char,
    pub mon_grouping: *mut ::core::ffi::c_char,
    pub positive_sign: *mut ::core::ffi::c_char,
    pub negative_sign: *mut ::core::ffi::c_char,
    pub int_frac_digits: ::core::ffi::c_char,
    pub frac_digits: ::core::ffi::c_char,
    pub p_cs_precedes: ::core::ffi::c_char,
    pub p_sep_by_space: ::core::ffi::c_char,
    pub n_cs_precedes: ::core::ffi::c_char,
    pub n_sep_by_space: ::core::ffi::c_char,
    pub p_sign_posn: ::core::ffi::c_char,
    pub n_sign_posn: ::core::ffi::c_char,
    pub int_p_cs_precedes: ::core::ffi::c_char,
    pub int_p_sep_by_space: ::core::ffi::c_char,
    pub int_n_cs_precedes: ::core::ffi::c_char,
    pub int_n_sep_by_space: ::core::ffi::c_char,
    pub int_p_sign_posn: ::core::ffi::c_char,
    pub int_n_sign_posn: ::core::ffi::c_char,
}
pub const LM_STD: length_modifier_e = 0;
pub const LM_LONG_DOUBLE: length_modifier_e = 6;
pub type length_modifier_e = ::core::ffi::c_uint;
pub const LM_LONG: length_modifier_e = 5;
pub const LM_SIZE_T: length_modifier_e = 4;
pub const LM_LONG_LONG: length_modifier_e = 3;
pub const LM_PTRDIFF_T: length_modifier_e = 2;
pub const LM_INTMAX_T: length_modifier_e = 1;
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
#[inline(always)]
unsafe extern "C" fn zend_string_release_ex(mut s: *mut zend_string, mut persistent: bool) {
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
#[inline(always)]
unsafe extern "C" fn zval_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return (*op).value.str_0 as *mut zend_string;
    } else {
        *tmp = zval_get_string_func(op);
        return *tmp;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_tmp_string_release(mut tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_string_release_ex(tmp as *mut zend_string, 0 as ::core::ffi::c_int != 0);
    }
}
unsafe extern "C" fn __cvt(
    mut value: ::core::ffi::c_double,
    mut ndigit: ::core::ffi::c_int,
    mut decpt: *mut ::core::ffi::c_int,
    mut sign: *mut bool,
    mut fmode: ::core::ffi::c_int,
    mut pad: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut rve: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut siz: size_t = 0;
    if ndigit < 0 as ::core::ffi::c_int {
        siz = (-ndigit + 1 as ::core::ffi::c_int) as size_t;
    } else {
        siz = (ndigit + 1 as ::core::ffi::c_int) as size_t;
    }
    if value == 0.0f64 {
        *decpt = 1 as ::core::ffi::c_int - fmode;
        *sign = 0 as ::core::ffi::c_int != 0;
        s = malloc(if php_zend_type_core::value_is_nonzero(ndigit) { siz } else { 2 as size_t }) as *mut ::core::ffi::c_char;
        rve = s;
        if php_zend_type_core::ptr_is_absent(rve.is_null()) {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let fresh34 = rve;
        rve = rve.offset(1);
        *fresh34 = '0' as i32 as ::core::ffi::c_char;
        *rve = '\0' as i32 as ::core::ffi::c_char;
        if php_zend_type_core::value_is_zero(ndigit) {
            return s;
        }
    } else {
        p = zend_dtoa(
            value,
            fmode + 2 as ::core::ffi::c_int,
            ndigit,
            decpt,
            sign,
            &raw mut rve,
        );
        if *decpt == 9999 as ::core::ffi::c_int {
            *decpt = 0 as ::core::ffi::c_int;
            c = *p;
            zend_freedtoa(p);
            return strdup(if c as ::core::ffi::c_int == 'I' as i32 {
                b"INF\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"NAN\0" as *const u8 as *const ::core::ffi::c_char
            });
        }
        if php_zend_type_core::value_is_nonzero(pad) && php_zend_type_core::value_is_nonzero(fmode) {
            siz = siz.wrapping_add(*decpt as size_t);
        }
        s = malloc(siz.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(s.is_null()) {
            zend_freedtoa(p);
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        strlcpy(s, p, siz);
        rve = s.offset(rve.offset_from(p) as ::core::ffi::c_long as isize);
        zend_freedtoa(p);
    }
    if php_zend_type_core::value_is_nonzero(pad) {
        siz = siz.wrapping_sub(rve.offset_from(s) as ::core::ffi::c_long as size_t);
        loop {
            siz = siz.wrapping_sub(1);
            if !(php_zend_type_core::value_is_nonzero(siz)) {
                break;
            }
            let fresh35 = rve;
            rve = rve.offset(1);
            *fresh35 = '0' as i32 as ::core::ffi::c_char;
        }
        *rve = '\0' as i32 as ::core::ffi::c_char;
    }
    return s;
}
#[inline]
unsafe extern "C" fn php_ecvt(
    mut value: ::core::ffi::c_double,
    mut ndigit: ::core::ffi::c_int,
    mut decpt: *mut ::core::ffi::c_int,
    mut sign: *mut bool,
) -> *mut ::core::ffi::c_char {
    return __cvt(
        value,
        ndigit,
        decpt,
        sign,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
#[inline]
unsafe extern "C" fn php_fcvt(
    mut value: ::core::ffi::c_double,
    mut ndigit: ::core::ffi::c_int,
    mut decpt: *mut ::core::ffi::c_int,
    mut sign: *mut bool,
) -> *mut ::core::ffi::c_char {
    return __cvt(
        value,
        ndigit,
        decpt,
        sign,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
}
pub const NUL: ::core::ffi::c_int = '\0' as i32;
pub const S_NULL: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"(null)\0") };
pub const S_NULL_LEN: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const FLOAT_DIGITS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EXPONENT_LENGTH: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn ap_php_conv_10(
    mut num: int64_t,
    mut is_unsigned: bool,
    mut is_negative: *mut bool,
    mut buf_end: *mut ::core::ffi::c_char,
    mut len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = buf_end;
    let mut magnitude: uint64_t = 0;
    if is_unsigned {
        magnitude = num as uint64_t;
        *is_negative = false_0 != 0;
    } else {
        *is_negative = php_zend_type_core::value_is_negative(num);
        if *is_negative {
            let mut t: int64_t = num + 1 as int64_t;
            magnitude = (-t as uint64_t).wrapping_add(1 as uint64_t);
        } else {
            magnitude = num as uint64_t;
        }
    }
    loop {
        let mut new_magnitude: uint64_t = magnitude.wrapping_div(10 as uint64_t);
        p = p.offset(-1);
        *p = magnitude
            .wrapping_sub(new_magnitude.wrapping_mul(10 as uint64_t))
            .wrapping_add('0' as i32 as uint64_t) as ::core::ffi::c_char;
        magnitude = new_magnitude;
        if !(php_zend_type_core::value_is_nonzero(magnitude)) {
            break;
        }
    }
    *len = buf_end.offset_from(p) as ::core::ffi::c_long as size_t;
    return p;
}
pub const NDIG: ::core::ffi::c_int = 320 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_conv_fp(
    mut format: ::core::ffi::c_char,
    mut num: ::core::ffi::c_double,
    mut add_dp: bool,
    mut precision: ::core::ffi::c_int,
    mut dec_point: ::core::ffi::c_char,
    mut is_negative: *mut bool,
    mut buf: *mut ::core::ffi::c_char,
    mut len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = buf;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p_orig: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut decimal_point: ::core::ffi::c_int = 0;
    if precision >= NDIG - 1 as ::core::ffi::c_int {
        precision = NDIG - 2 as ::core::ffi::c_int;
    }
    if format as ::core::ffi::c_int == 'F' as i32 {
        p = php_fcvt(num, precision, &raw mut decimal_point, is_negative);
        p_orig = p;
    } else {
        p = php_ecvt(
            num,
            precision + 1 as ::core::ffi::c_int,
            &raw mut decimal_point,
            is_negative,
        );
        p_orig = p;
    }
    if *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        *len = strlen(p);
        memcpy(
            buf as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            (*len).wrapping_add(1 as size_t),
        );
        *is_negative = false_0 != 0;
        free(p_orig as *mut ::core::ffi::c_void);
        return buf;
    }
    if format as ::core::ffi::c_int == 'F' as i32 {
        if decimal_point <= 0 as ::core::ffi::c_int {
            if num != 0 as ::core::ffi::c_int as ::core::ffi::c_double
                || precision > 0 as ::core::ffi::c_int
            {
                let fresh11 = s;
                s = s.offset(1);
                *fresh11 = '0' as i32 as ::core::ffi::c_char;
                if precision > 0 as ::core::ffi::c_int {
                    let fresh12 = s;
                    s = s.offset(1);
                    *fresh12 = dec_point;
                    loop {
                        let fresh13 = decimal_point;
                        decimal_point = decimal_point + 1;
                        if !(fresh13 < 0 as ::core::ffi::c_int) {
                            break;
                        }
                        let fresh14 = s;
                        s = s.offset(1);
                        *fresh14 = '0' as i32 as ::core::ffi::c_char;
                    }
                } else if add_dp {
                    let fresh15 = s;
                    s = s.offset(1);
                    *fresh15 = dec_point;
                }
            }
        } else {
            let mut addz: ::core::ffi::c_int = if decimal_point >= NDIG {
                decimal_point - NDIG + 1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            };
            decimal_point -= addz;
            loop {
                let fresh16 = decimal_point;
                decimal_point = decimal_point - 1;
                if !(fresh16 > 0 as ::core::ffi::c_int) {
                    break;
                }
                let fresh17 = p;
                p = p.offset(1);
                let fresh18 = s;
                s = s.offset(1);
                *fresh18 = *fresh17;
            }
            loop {
                let fresh19 = addz;
                addz = addz - 1;
                if !(fresh19 > 0 as ::core::ffi::c_int) {
                    break;
                }
                let fresh20 = s;
                s = s.offset(1);
                *fresh20 = '0' as i32 as ::core::ffi::c_char;
            }
            if precision > 0 as ::core::ffi::c_int || php_zend_type_core::value_is_nonzero(add_dp as ::core::ffi::c_int) {
                let fresh21 = s;
                s = s.offset(1);
                *fresh21 = dec_point;
            }
        }
    } else {
        let fresh22 = p;
        p = p.offset(1);
        let fresh23 = s;
        s = s.offset(1);
        *fresh23 = *fresh22;
        if precision > 0 as ::core::ffi::c_int || php_zend_type_core::value_is_nonzero(add_dp as ::core::ffi::c_int) {
            let fresh24 = s;
            s = s.offset(1);
            *fresh24 = '.' as i32 as ::core::ffi::c_char;
        }
    }
    while *p != 0 {
        let fresh25 = p;
        p = p.offset(1);
        let fresh26 = s;
        s = s.offset(1);
        *fresh26 = *fresh25;
    }
    if format as ::core::ffi::c_int != 'F' as i32 {
        let mut temp: [::core::ffi::c_char; 10] = [0; 10];
        let mut t_len: size_t = 0;
        let mut exponent_is_negative: bool = false;
        let fresh27 = s;
        s = s.offset(1);
        *fresh27 = format;
        decimal_point -= 1;
        if decimal_point != 0 as ::core::ffi::c_int {
            p = ap_php_conv_10(
                decimal_point as int64_t,
                false_0 != 0,
                &raw mut exponent_is_negative,
                (&raw mut temp as *mut ::core::ffi::c_char).offset(EXPONENT_LENGTH as isize)
                    as *mut ::core::ffi::c_char,
                &raw mut t_len,
            );
            let fresh28 = s;
            s = s.offset(1);
            *fresh28 = (if php_zend_type_core::value_is_nonzero(exponent_is_negative as ::core::ffi::c_int) {
                '-' as i32
            } else {
                '+' as i32
            }) as ::core::ffi::c_char;
            loop {
                let fresh29 = t_len;
                t_len = t_len.wrapping_sub(1);
                if !(php_zend_type_core::value_is_nonzero(fresh29)) {
                    break;
                }
                let fresh30 = p;
                p = p.offset(1);
                let fresh31 = s;
                s = s.offset(1);
                *fresh31 = *fresh30;
            }
        } else {
            let fresh32 = s;
            s = s.offset(1);
            *fresh32 = '+' as i32 as ::core::ffi::c_char;
            let fresh33 = s;
            s = s.offset(1);
            *fresh33 = '0' as i32 as ::core::ffi::c_char;
        }
    }
    *len = s.offset_from(buf) as ::core::ffi::c_long as size_t;
    free(p_orig as *mut ::core::ffi::c_void);
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_conv_p2(
    mut num: uint64_t,
    mut nbits: ::core::ffi::c_int,
    mut format: ::core::ffi::c_char,
    mut buf_end: *mut ::core::ffi::c_char,
    mut len: *mut size_t,
) -> *mut ::core::ffi::c_char {
    let mut mask: ::core::ffi::c_int =
        ((1 as ::core::ffi::c_int) << nbits) - 1 as ::core::ffi::c_int;
    let mut p: *mut ::core::ffi::c_char = buf_end;
    static mut low_digits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789abcdef\0")
    };
    static mut upper_digits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789ABCDEF\0")
    };
    let mut digits: *const ::core::ffi::c_char = if format as ::core::ffi::c_int == 'X' as i32 {
        &raw const upper_digits as *const ::core::ffi::c_char
    } else {
        &raw const low_digits as *const ::core::ffi::c_char
    };
    loop {
        p = p.offset(-1);
        *p = *digits.offset((num & mask as uint64_t) as isize);
        num >>= nbits;
        if !(php_zend_type_core::value_is_nonzero(num)) {
            break;
        }
    }
    *len = buf_end.offset_from(p) as ::core::ffi::c_long as size_t;
    return p;
}
pub const NUM_BUF_SIZE: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
unsafe extern "C" fn format_converter(
    mut odp: *mut buffy,
    mut fmt: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> size_t {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut current_block: u64;
    let mut sp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cc: size_t = 0 as size_t;
    let mut i: size_t = 0;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s_len: size_t = 0;
    let mut min_width: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut precision: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut adjust: C2RustUnnamed_16 = LEFT;
    let mut pad_char: ::core::ffi::c_char = 0;
    let mut prefix_char: ::core::ffi::c_char = 0;
    let mut fp_num: ::core::ffi::c_double = 0.;
    let mut i_num: int64_t = 0 as ::core::ffi::c_int as int64_t;
    let mut ui_num: uint64_t = 0;
    let mut num_buf: [::core::ffi::c_char; 2048] = [0; 2048];
    let mut char_buf: [::core::ffi::c_char; 2] = [0; 2];
    let mut lconv: *mut lconv = ::core::ptr::null_mut::<lconv>();
    let mut modifier: length_modifier_e = LM_STD;
    let mut alternate_form: bool = false;
    let mut print_sign: bool = false;
    let mut print_blank: bool = false;
    let mut adjust_precision: bool = false;
    let mut adjust_width: bool = false;
    let mut is_negative: bool = false;
    sp = (*odp).nextb;
    bep = (*odp).buf_end;
    while *fmt != 0 {
        if *fmt as ::core::ffi::c_int != '%' as i32 {
            if sp < bep {
                let fresh0 = sp;
                sp = sp.offset(1);
                *fresh0 = *fmt;
            }
            cc = cc.wrapping_add(1);
        } else {
            let mut tmp_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            adjust = RIGHT;
            print_blank = false_0 != 0;
            print_sign = print_blank;
            alternate_form = print_sign;
            pad_char = ' ' as i32 as ::core::ffi::c_char;
            prefix_char = NUL as ::core::ffi::c_char;
            fmt = fmt.offset(1);
            if *fmt as ::core::ffi::c_uchar as ::core::ffi::c_int & !(0x7f as ::core::ffi::c_int)
                == 0 as ::core::ffi::c_int
                && *(*__ctype_b_loc())
                    .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISlower as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
            {
                loop {
                    if *fmt as ::core::ffi::c_int == '-' as i32 {
                        adjust = LEFT;
                    } else if *fmt as ::core::ffi::c_int == '+' as i32 {
                        print_sign = true_0 != 0;
                    } else if *fmt as ::core::ffi::c_int == '#' as i32 {
                        alternate_form = true_0 != 0;
                    } else if *fmt as ::core::ffi::c_int == ' ' as i32 {
                        print_blank = true_0 != 0;
                    } else {
                        if !(*fmt as ::core::ffi::c_int == '0' as i32) {
                            break;
                        }
                        pad_char = '0' as i32 as ::core::ffi::c_char;
                    }
                    fmt = fmt.offset(1);
                }
                if *(*__ctype_b_loc())
                    .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
                {
                    let fresh1 = fmt;
                    fmt = fmt.offset(1);
                    min_width = *fresh1 as ::core::ffi::c_int - '0' as i32;
                    while *(*__ctype_b_loc())
                        .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        min_width *= 10 as ::core::ffi::c_int;
                        let fresh2 = fmt;
                        fmt = fmt.offset(1);
                        min_width += *fresh2 as ::core::ffi::c_int - '0' as i32;
                    }
                    adjust_width = true_0 != 0;
                } else if *fmt as ::core::ffi::c_int == '*' as i32 {
                    min_width = ap.arg::<::core::ffi::c_int>();
                    fmt = fmt.offset(1);
                    adjust_width = true_0 != 0;
                    if min_width < 0 as ::core::ffi::c_int {
                        adjust = LEFT;
                        min_width = -min_width;
                    }
                } else {
                    adjust_width = false_0 != 0;
                }
                if *fmt as ::core::ffi::c_int == '.' as i32 {
                    adjust_precision = true_0 != 0;
                    fmt = fmt.offset(1);
                    if *(*__ctype_b_loc())
                        .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        let fresh3 = fmt;
                        fmt = fmt.offset(1);
                        precision = *fresh3 as ::core::ffi::c_int - '0' as i32;
                        while *(*__ctype_b_loc())
                            .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                as ::core::ffi::c_int
                            != 0
                        {
                            precision *= 10 as ::core::ffi::c_int;
                            let fresh4 = fmt;
                            fmt = fmt.offset(1);
                            precision += *fresh4 as ::core::ffi::c_int - '0' as i32;
                        }
                    } else if *fmt as ::core::ffi::c_int == '*' as i32 {
                        precision = ap.arg::<::core::ffi::c_int>();
                        fmt = fmt.offset(1);
                        if precision < -(1 as ::core::ffi::c_int) {
                            precision = -(1 as ::core::ffi::c_int);
                        }
                    } else {
                        precision = 0 as ::core::ffi::c_int;
                    }
                } else {
                    adjust_precision = false_0 != 0;
                }
            } else {
                adjust_width = false_0 != 0;
                adjust_precision = adjust_width;
            }
            let mut current_block_85: u64;
            match *fmt as ::core::ffi::c_int {
                76 => {
                    fmt = fmt.offset(1);
                    modifier = LM_LONG_DOUBLE;
                    current_block_85 = 16789764818708874114;
                }
                108 => {
                    fmt = fmt.offset(1);
                    if *fmt as ::core::ffi::c_int == 'l' as i32 {
                        fmt = fmt.offset(1);
                        modifier = LM_LONG_LONG;
                    } else {
                        modifier = LM_LONG;
                    }
                    current_block_85 = 16789764818708874114;
                }
                122 => {
                    fmt = fmt.offset(1);
                    modifier = LM_SIZE_T;
                    current_block_85 = 16789764818708874114;
                }
                106 => {
                    fmt = fmt.offset(1);
                    modifier = LM_INTMAX_T;
                    current_block_85 = 16789764818708874114;
                }
                116 => {
                    fmt = fmt.offset(1);
                    modifier = LM_PTRDIFF_T;
                    current_block_85 = 16789764818708874114;
                }
                112 => {
                    let mut __next: ::core::ffi::c_char =
                        *fmt.offset(1 as ::core::ffi::c_int as isize);
                    if 'd' as i32 == __next as ::core::ffi::c_int
                        || 'u' as i32 == __next as ::core::ffi::c_int
                        || 'x' as i32 == __next as ::core::ffi::c_int
                        || 'o' as i32 == __next as ::core::ffi::c_int
                    {
                        zend_error_noreturn(
                            E_CORE_ERROR,
                            b"printf \"p\" modifier is no longer supported, use ZEND_LONG_FMT\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    modifier = LM_STD;
                    current_block_85 = 16789764818708874114;
                }
                104 => {
                    fmt = fmt.offset(1);
                    if *fmt as ::core::ffi::c_int == 'h' as i32 {
                        fmt = fmt.offset(1);
                    }
                    current_block_85 = 5791487615672835927;
                }
                _ => {
                    current_block_85 = 5791487615672835927;
                }
            }
            match current_block_85 {
                5791487615672835927 => {
                    modifier = LM_STD;
                }
                _ => {}
            }
            match *fmt as ::core::ffi::c_int {
                90 => {
                    let mut zvp: *mut zval = ap.arg::<*mut zval>();
                    let mut str: *mut zend_string =
                        zval_get_tmp_string(zvp as *mut zval, &raw mut tmp_str);
                    s_len = (*str).len;
                    s = &raw mut (*str).val as *mut ::core::ffi::c_char;
                    if php_zend_type_core::value_is_nonzero(adjust_precision as ::core::ffi::c_int) && (precision as size_t) < s_len
                    {
                        s_len = precision as size_t;
                    }
                    current_block = 8919772728699958341;
                }
                117 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 1414176878389281243;
                    }
                    5 => {
                        current_block = 3740936409316039481;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                    4 => {
                        current_block = 13586254688011440287;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                    3 => {
                        current_block = 5249434725375126034;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                    1 => {
                        current_block = 15713503464722215638;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                    2 => {
                        current_block = 10178328871344676640;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                    _ => {
                        current_block = 9061678747556576955;
                        match current_block {
                            9061678747556576955 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            13586254688011440287 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            5249434725375126034 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            15713503464722215638 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10178328871344676640 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 11927274639422097680;
                    }
                },
                100 | 105 => {
                    current_block = 11927274639422097680;
                }
                111 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 1414176878389281243;
                    }
                    5 => {
                        current_block = 17663036744702229650;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                    4 => {
                        current_block = 11870091462321056311;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                    3 => {
                        current_block = 15234149254110686648;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                    1 => {
                        current_block = 6210544395095689339;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                    2 => {
                        current_block = 17227733734216725458;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                    _ => {
                        current_block = 10223804350651933787;
                        match current_block {
                            10223804350651933787 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11870091462321056311 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            15234149254110686648 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            6210544395095689339 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            17227733734216725458 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            3 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                            && *s as ::core::ffi::c_int != '0' as i32
                        {
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(1);
                        }
                        current_block = 8919772728699958341;
                    }
                },
                120 | 88 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 1414176878389281243;
                    }
                    5 => {
                        current_block = 3991124765486521991;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                    4 => {
                        current_block = 7766998897504599166;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                    3 => {
                        current_block = 2008107956782286137;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                    1 => {
                        current_block = 12177538678969002885;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                    2 => {
                        current_block = 14219483773011551016;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                    _ => {
                        current_block = 619929448791341625;
                        match current_block {
                            619929448791341625 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            7766998897504599166 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            2008107956782286137 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            12177538678969002885 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            14219483773011551016 => {
                                ui_num = ap.arg::<ptrdiff_t>() as uint64_t;
                            }
                            _ => {
                                ui_num = ap.arg::<::core::ffi::c_ulong>() as uint64_t;
                            }
                        }
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            *fmt,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if adjust_precision {
                            while s_len < precision as size_t {
                                s = s.offset(-1);
                                *s = '0' as i32 as ::core::ffi::c_char;
                                s_len = s_len.wrapping_add(1);
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int) && php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = *fmt;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                        current_block = 8919772728699958341;
                    }
                },
                115 => {
                    s = ap.arg::<*mut ::core::ffi::c_char>();
                    if php_zend_type_core::ptr_is_present(s.is_null()) {
                        s_len = strlen(s);
                        if php_zend_type_core::value_is_nonzero(adjust_precision as ::core::ffi::c_int)
                            && (precision as size_t) < s_len
                        {
                            s_len = precision as size_t;
                        }
                    } else {
                        s = S_NULL.as_ptr() as *mut ::core::ffi::c_char;
                        s_len = S_NULL_LEN as size_t;
                    }
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 8919772728699958341;
                }
                102 | 70 | 101 | 69 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 5848293253720088033;
                        match current_block {
                            8164067403798644364 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"NAN\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else if if fp_num.is_infinite() {
                            if fp_num.is_sign_positive() {
                                1
                            } else {
                                -1
                            }
                        } else {
                            0
                        } != 0
                        {
                            s = b"INF\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else {
                            if php_zend_type_core::ptr_is_absent(lconv.is_null()) {
                                lconv = localeconv();
                            }
                            s = php_conv_fp(
                                (if *fmt as ::core::ffi::c_int == 'f' as i32 {
                                    'F' as i32
                                } else {
                                    *fmt as ::core::ffi::c_int
                                }) as ::core::ffi::c_char,
                                fp_num,
                                alternate_form,
                                if adjust_precision as ::core::ffi::c_int == false_0 {
                                    FLOAT_DIGITS
                                } else {
                                    precision
                                },
                                (if *fmt as ::core::ffi::c_int == 'f' as i32 {
                                    *(*lconv).decimal_point as ::core::ffi::c_int
                                } else {
                                    '.' as i32
                                }) as ::core::ffi::c_char,
                                &raw mut is_negative,
                                (&raw mut num_buf as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                                &raw mut s_len,
                            );
                            if is_negative {
                                prefix_char = '-' as i32 as ::core::ffi::c_char;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 8919772728699958341;
                    }
                    0 => {
                        current_block = 8164067403798644364;
                        match current_block {
                            8164067403798644364 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"NAN\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else if if fp_num.is_infinite() {
                            if fp_num.is_sign_positive() {
                                1
                            } else {
                                -1
                            }
                        } else {
                            0
                        } != 0
                        {
                            s = b"INF\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else {
                            if php_zend_type_core::ptr_is_absent(lconv.is_null()) {
                                lconv = localeconv();
                            }
                            s = php_conv_fp(
                                (if *fmt as ::core::ffi::c_int == 'f' as i32 {
                                    'F' as i32
                                } else {
                                    *fmt as ::core::ffi::c_int
                                }) as ::core::ffi::c_char,
                                fp_num,
                                alternate_form,
                                if adjust_precision as ::core::ffi::c_int == false_0 {
                                    FLOAT_DIGITS
                                } else {
                                    precision
                                },
                                (if *fmt as ::core::ffi::c_int == 'f' as i32 {
                                    *(*lconv).decimal_point as ::core::ffi::c_int
                                } else {
                                    '.' as i32
                                }) as ::core::ffi::c_char,
                                &raw mut is_negative,
                                (&raw mut num_buf as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                                &raw mut s_len,
                            );
                            if is_negative {
                                prefix_char = '-' as i32 as ::core::ffi::c_char;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 8919772728699958341;
                    }
                    _ => {
                        current_block = 1414176878389281243;
                    }
                },
                103 | 107 | 71 | 72 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 1805082040323718414;
                        match current_block {
                            3369363476006613050 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"NAN\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else if if fp_num.is_infinite() {
                            if fp_num.is_sign_positive() {
                                1
                            } else {
                                -1
                            }
                        } else {
                            0
                        } != 0
                        {
                            if fp_num > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                                s = b"INF\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char;
                                s_len = 3 as size_t;
                            } else {
                                s = b"-INF\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char;
                                s_len = 4 as size_t;
                            }
                        } else {
                            if adjust_precision as ::core::ffi::c_int == false_0 {
                                precision = FLOAT_DIGITS;
                            } else if precision == 0 as ::core::ffi::c_int {
                                precision = 1 as ::core::ffi::c_int;
                            }
                            if php_zend_type_core::ptr_is_absent(lconv.is_null()) {
                                lconv = localeconv();
                            }
                            s = zend_gcvt(
                                fp_num,
                                precision,
                                (if *fmt as ::core::ffi::c_int == 'H' as i32
                                    || *fmt as ::core::ffi::c_int == 'k' as i32
                                {
                                    '.' as i32
                                } else {
                                    *(*lconv).decimal_point as ::core::ffi::c_int
                                }) as ::core::ffi::c_char,
                                (if *fmt as ::core::ffi::c_int == 'G' as i32
                                    || *fmt as ::core::ffi::c_int == 'H' as i32
                                {
                                    'E' as i32
                                } else {
                                    'e' as i32
                                }) as ::core::ffi::c_char,
                                (&raw mut num_buf as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                            );
                            if *s as ::core::ffi::c_int == '-' as i32 {
                                let fresh5 = s;
                                s = s.offset(1);
                                prefix_char = *fresh5;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                            s_len = strlen(s);
                            if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                                && strchr(s, '.' as i32).is_null()
                            {
                                let fresh6 = s_len;
                                s_len = s_len.wrapping_add(1);
                                *s.offset(fresh6 as isize) = '.' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 8919772728699958341;
                    }
                    0 => {
                        current_block = 3369363476006613050;
                        match current_block {
                            3369363476006613050 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"NAN\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            s_len = 3 as size_t;
                        } else if if fp_num.is_infinite() {
                            if fp_num.is_sign_positive() {
                                1
                            } else {
                                -1
                            }
                        } else {
                            0
                        } != 0
                        {
                            if fp_num > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                                s = b"INF\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char;
                                s_len = 3 as size_t;
                            } else {
                                s = b"-INF\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char;
                                s_len = 4 as size_t;
                            }
                        } else {
                            if adjust_precision as ::core::ffi::c_int == false_0 {
                                precision = FLOAT_DIGITS;
                            } else if precision == 0 as ::core::ffi::c_int {
                                precision = 1 as ::core::ffi::c_int;
                            }
                            if php_zend_type_core::ptr_is_absent(lconv.is_null()) {
                                lconv = localeconv();
                            }
                            s = zend_gcvt(
                                fp_num,
                                precision,
                                (if *fmt as ::core::ffi::c_int == 'H' as i32
                                    || *fmt as ::core::ffi::c_int == 'k' as i32
                                {
                                    '.' as i32
                                } else {
                                    *(*lconv).decimal_point as ::core::ffi::c_int
                                }) as ::core::ffi::c_char,
                                (if *fmt as ::core::ffi::c_int == 'G' as i32
                                    || *fmt as ::core::ffi::c_int == 'H' as i32
                                {
                                    'E' as i32
                                } else {
                                    'e' as i32
                                }) as ::core::ffi::c_char,
                                (&raw mut num_buf as *mut ::core::ffi::c_char)
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_char,
                            );
                            if *s as ::core::ffi::c_int == '-' as i32 {
                                let fresh5 = s;
                                s = s.offset(1);
                                prefix_char = *fresh5;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                            s_len = strlen(s);
                            if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                                && strchr(s, '.' as i32).is_null()
                            {
                                let fresh6 = s_len;
                                s_len = s_len.wrapping_add(1);
                                *s.offset(fresh6 as isize) = '.' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 8919772728699958341;
                    }
                    _ => {
                        current_block = 1414176878389281243;
                    }
                },
                99 => {
                    char_buf[0 as ::core::ffi::c_int as usize] =
                        ap.arg::<::core::ffi::c_int>() as ::core::ffi::c_char;
                    s = (&raw mut char_buf as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char;
                    s_len = 1 as size_t;
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 8919772728699958341;
                }
                37 => {
                    char_buf[0 as ::core::ffi::c_int as usize] = '%' as i32 as ::core::ffi::c_char;
                    s = (&raw mut char_buf as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char;
                    s_len = 1 as size_t;
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 8919772728699958341;
                }
                110 => {
                    *ap.arg::<*mut ::core::ffi::c_int>() = cc as ::core::ffi::c_int;
                    current_block = 15642689213757901839;
                }
                112 => {
                    if ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize
                        <= ::core::mem::size_of::<uint64_t>() as usize
                    {
                        ui_num = ap.arg::<*mut ::core::ffi::c_char>() as size_t as uint64_t;
                        s = ap_php_conv_p2(
                            ui_num,
                            4 as ::core::ffi::c_int,
                            'x' as i32 as ::core::ffi::c_char,
                            (&raw mut num_buf as *mut ::core::ffi::c_char)
                                .offset(NUM_BUF_SIZE as isize)
                                as *mut ::core::ffi::c_char,
                            &raw mut s_len,
                        );
                        if php_zend_type_core::value_is_nonzero(ui_num) {
                            s = s.offset(-1);
                            *s = 'x' as i32 as ::core::ffi::c_char;
                            s = s.offset(-1);
                            *s = '0' as i32 as ::core::ffi::c_char;
                            s_len = s_len.wrapping_add(2 as size_t);
                        }
                    } else {
                        s = b"%p\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                        s_len = 2 as size_t;
                    }
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 8919772728699958341;
                }
                NUL => {
                    continue;
                }
                _ => {
                    current_block = 3565704259952894844;
                }
            }
            match current_block {
                15642689213757901839 => {}
                _ => {
                    match current_block {
                        11927274639422097680 => {
                            if *fmt as ::core::ffi::c_int != 'u' as i32 {
                                match modifier as ::core::ffi::c_uint {
                                    6 => {
                                        current_block = 1414176878389281243;
                                    }
                                    5 => {
                                        current_block = 17202064637153947694;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                    4 => {
                                        current_block = 1671356502286796952;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                    3 => {
                                        current_block = 6684029764138691500;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                    1 => {
                                        current_block = 13959126716011101134;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                    2 => {
                                        current_block = 7766729516847534832;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                    _ => {
                                        current_block = 559654818062734635;
                                        match current_block {
                                            559654818062734635 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            1671356502286796952 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            6684029764138691500 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            13959126716011101134 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            7766729516847534832 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 10041771570435381152;
                                    }
                                }
                            } else {
                                current_block = 10041771570435381152;
                            }
                            match current_block {
                                1414176878389281243 => {}
                                _ => {
                                    s = ap_php_conv_10(
                                        i_num,
                                        *fmt as ::core::ffi::c_int == 'u' as i32,
                                        &raw mut is_negative,
                                        (&raw mut num_buf as *mut ::core::ffi::c_char)
                                            .offset(NUM_BUF_SIZE as isize)
                                            as *mut ::core::ffi::c_char,
                                        &raw mut s_len,
                                    );
                                    if adjust_precision {
                                        while s_len < precision as size_t {
                                            s = s.offset(-1);
                                            *s = '0' as i32 as ::core::ffi::c_char;
                                            s_len = s_len.wrapping_add(1);
                                        }
                                    }
                                    if *fmt as ::core::ffi::c_int != 'u' as i32 {
                                        if is_negative {
                                            prefix_char = '-' as i32 as ::core::ffi::c_char;
                                        } else if print_sign {
                                            prefix_char = '+' as i32 as ::core::ffi::c_char;
                                        } else if print_blank {
                                            prefix_char = ' ' as i32 as ::core::ffi::c_char;
                                        }
                                    }
                                    current_block = 8919772728699958341;
                                }
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        1414176878389281243 => {
                            zend_error(
                                E_ERROR,
                                b"Illegal length modifier specified '%c' in s[np]printf call\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                *fmt as ::core::ffi::c_int,
                            );
                            current_block = 3565704259952894844;
                        }
                        _ => {}
                    }
                    match current_block {
                        3565704259952894844 => {
                            char_buf[0 as ::core::ffi::c_int as usize] =
                                '%' as i32 as ::core::ffi::c_char;
                            char_buf[1 as ::core::ffi::c_int as usize] = *fmt;
                            s = &raw mut char_buf as *mut ::core::ffi::c_char;
                            s_len = 2 as size_t;
                            pad_char = ' ' as i32 as ::core::ffi::c_char;
                        }
                        _ => {}
                    }
                    if prefix_char as ::core::ffi::c_int != NUL {
                        s = s.offset(-1);
                        *s = prefix_char;
                        s_len = s_len.wrapping_add(1);
                    }
                    if php_zend_type_core::value_is_nonzero(adjust_width as ::core::ffi::c_int)
                        && adjust as ::core::ffi::c_uint
                            == RIGHT as ::core::ffi::c_int as ::core::ffi::c_uint
                        && min_width as size_t > s_len
                    {
                        if pad_char as ::core::ffi::c_int == '0' as i32
                            && prefix_char as ::core::ffi::c_int != NUL
                        {
                            if sp < bep {
                                let fresh7 = sp;
                                sp = sp.offset(1);
                                *fresh7 = *s;
                            }
                            cc = cc.wrapping_add(1);
                            s = s.offset(1);
                            s_len = s_len.wrapping_sub(1);
                            min_width -= 1;
                        }
                        loop {
                            if sp < bep {
                                let fresh8 = sp;
                                sp = sp.offset(1);
                                *fresh8 = pad_char;
                            }
                            cc = cc.wrapping_add(1);
                            min_width -= 1;
                            if !(min_width as size_t > s_len) {
                                break;
                            }
                        }
                    }
                    i = s_len;
                    while php_zend_type_core::value_is_nonzero(i) {
                        if sp < bep {
                            let fresh9 = sp;
                            sp = sp.offset(1);
                            *fresh9 = *s;
                        }
                        cc = cc.wrapping_add(1);
                        s = s.offset(1);
                        i = i.wrapping_sub(1);
                    }
                    if php_zend_type_core::value_is_nonzero(adjust_width as ::core::ffi::c_int)
                        && adjust as ::core::ffi::c_uint
                            == LEFT as ::core::ffi::c_int as ::core::ffi::c_uint
                        && min_width as size_t > s_len
                    {
                        loop {
                            if sp < bep {
                                let fresh10 = sp;
                                sp = sp.offset(1);
                                *fresh10 = pad_char;
                            }
                            cc = cc.wrapping_add(1);
                            min_width -= 1;
                            if !(min_width as size_t > s_len) {
                                break;
                            }
                        }
                    }
                    zend_tmp_string_release(tmp_str);
                }
            }
        }
        fmt = fmt.offset(1);
    }
    (*odp).nextb = sp;
    return cc;
}
unsafe extern "C" fn strx_printv(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> size_t {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut od: buffy = buf_area {
        buf_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        nextb: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut cc: size_t = 0;
    if php_zend_type_core::value_is_zero(len) {
        od.buf_end = !(0 as ::core::ffi::c_int) as *mut ::core::ffi::c_char;
        od.nextb = !(0 as ::core::ffi::c_int) as *mut ::core::ffi::c_char;
    } else {
        od.buf_end = buf.offset(len.wrapping_sub(1 as size_t) as isize) as *mut ::core::ffi::c_char;
        od.nextb = buf;
    }
    cc = format_converter(&raw mut od, format, ap.as_va_list());
    if php_zend_type_core::value_is_nonzero(len) && od.nextb <= od.buf_end {
        *od.nextb = '\0' as i32 as ::core::ffi::c_char;
    }
    return cc;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_slprintf(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut cc: size_t = 0;
    let mut ap: VaListImpl;
    ap = VaListImpl::from_va_list(args.clone());
    cc = strx_printv(buf, len, format, ap.as_va_list());
    if cc >= len {
        cc = len.wrapping_sub(1 as size_t);
        *buf.offset(cc as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    return cc as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_vslprintf(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut cc: size_t = strx_printv(buf, len, format, ap.as_va_list());
    if cc >= len {
        cc = len.wrapping_sub(1 as size_t);
        *buf.offset(cc as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    return cc as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_snprintf(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut cc: size_t = 0;
    let mut ap: VaListImpl;
    ap = VaListImpl::from_va_list(args.clone());
    cc = strx_printv(buf, len, format, ap.as_va_list());
    return cc as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_vsnprintf(
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut cc: size_t = strx_printv(buf, len, format, ap.as_va_list());
    return cc as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_vasprintf(
    mut buf: *mut *mut ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> ::core::ffi::c_int {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut ap2: VaListImpl;
    let mut cc: ::core::ffi::c_int = 0;
    ap2 = ap.clone();
    cc = ap_php_vsnprintf(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as size_t,
        format,
        ap2.as_va_list(),
    );
    *buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if cc >= 0 as ::core::ffi::c_int {
        cc += 1;
        *buf = malloc(cc as size_t) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present((*buf).is_null()) {
            cc = ap_php_vsnprintf(*buf, cc as size_t, format, ap.as_va_list());
            if cc < 0 as ::core::ffi::c_int {
                free(*buf as *mut ::core::ffi::c_void);
                *buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
        }
    }
    return cc;
}
#[no_mangle]
pub unsafe extern "C" fn ap_php_asprintf(
    mut buf: *mut *mut ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> ::core::ffi::c_int {
    let mut cc: ::core::ffi::c_int = 0;
    let mut ap: VaListImpl;
    ap = VaListImpl::from_va_list(args.clone());
    cc = vasprintf(buf, format, ap.as_va_list());
    return cc;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
