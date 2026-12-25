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
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
    fn zend_error(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...);
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn php_conv_fp(
        format: ::core::ffi::c_char,
        num: ::core::ffi::c_double,
        add_dp: bool,
        precision: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        is_negative: *mut bool,
        buf: *mut ::core::ffi::c_char,
        len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn ap_php_conv_10(
        num: int64_t,
        is_unsigned: bool,
        is_negative: *mut bool,
        buf_end: *mut ::core::ffi::c_char,
        len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn ap_php_conv_p2(
        num: uint64_t,
        nbits: ::core::ffi::c_int,
        format: ::core::ffi::c_char,
        buf_end: *mut ::core::ffi::c_char,
        len: *mut size_t,
    ) -> *mut ::core::ffi::c_char;
    fn localeconv() -> *mut lconv;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    fn _smart_string_alloc(str: *mut smart_string, len: size_t);
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_string {
    pub c: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub a: size_t,
}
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
pub type length_modifier_e = ::core::ffi::c_uint;
pub const LM_LONG_DOUBLE: length_modifier_e = 6;
pub const LM_LONG: length_modifier_e = 5;
pub const LM_SIZE_T: length_modifier_e = 4;
pub const LM_LONG_LONG: length_modifier_e = 3;
pub const LM_PTRDIFF_T: length_modifier_e = 2;
pub const LM_INTMAX_T: length_modifier_e = 1;
pub const LM_STD: length_modifier_e = 0;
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
pub const ZEND_DOUBLE_MAX_LENGTH: ::core::ffi::c_int =
    3 as ::core::ffi::c_int + DBL_MANT_DIG - DBL_MIN_EXP;
#[inline(always)]
unsafe extern "C" fn zend_strnlen(mut s: *const ::core::ffi::c_char, mut maxlen: size_t) -> size_t {
    return strnlen(s, maxlen);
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
pub const NUL: ::core::ffi::c_int = '\0' as i32;
pub const S_NULL: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"(null)\0") };
pub const S_NULL_LEN: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const FLOAT_DIGITS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const NUM_BUF_SIZE: ::core::ffi::c_int = ZEND_DOUBLE_MAX_LENGTH;
unsafe extern "C" fn xbuf_format_converter(
    mut xbuf: *mut ::core::ffi::c_void,
    mut is_char: bool,
    mut fmt: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) {
    let mut ap = VaListImpl::from_va_list(ap);

    let mut current_block: u64;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s_len: size_t = 0;
    let mut min_width: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut precision: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut adjust: C2RustUnnamed_16 = LEFT;
    let mut pad_char: ::core::ffi::c_char = 0;
    let mut prefix_char: ::core::ffi::c_char = 0;
    let mut fp_num: ::core::ffi::c_double = 0.;
    let mut i_num: int64_t = 0 as ::core::ffi::c_int as int64_t;
    let mut ui_num: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
    let mut num_buf: [::core::ffi::c_char; 1077] = [0; 1077];
    let mut char_buf: [::core::ffi::c_char; 2] = [0; 2];
    let mut lconv: *mut lconv = ::core::ptr::null_mut::<lconv>();
    let mut modifier: length_modifier_e = LM_STD;
    let mut alternate_form: bool = false;
    let mut print_sign: bool = false;
    let mut print_blank: bool = false;
    let mut adjust_precision: bool = false;
    let mut adjust_width: bool = false;
    let mut is_negative: bool = false;
    while *fmt != 0 {
        if *fmt as ::core::ffi::c_int != '%' as i32 {
            if is_char {
                smart_string_appendc_ex(
                    xbuf as *mut smart_string,
                    *fmt,
                    0 as ::core::ffi::c_int != 0,
                );
            } else {
                smart_str_appendc(xbuf as *mut smart_str, *fmt);
            }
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
                    let fresh0 = fmt;
                    fmt = fmt.offset(1);
                    min_width = *fresh0 as ::core::ffi::c_int - '0' as i32;
                    while *(*__ctype_b_loc())
                        .offset(*fmt as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                    {
                        min_width *= 10 as ::core::ffi::c_int;
                        let fresh1 = fmt;
                        fmt = fmt.offset(1);
                        min_width += *fresh1 as ::core::ffi::c_int - '0' as i32;
                        if !(min_width >= INT_MAX / 10 as ::core::ffi::c_int) {
                            continue;
                        }
                        loop {
                            let fresh2 = fmt;
                            fmt = fmt.offset(1);
                            if !(*(*__ctype_b_loc()).offset(
                                *fresh2 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                            ) as ::core::ffi::c_int
                                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                    as ::core::ffi::c_int
                                != 0)
                            {
                                break;
                            }
                        }
                        break;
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
                            if !(precision >= INT_MAX / 10 as ::core::ffi::c_int) {
                                continue;
                            }
                            loop {
                                let fresh5 = fmt;
                                fmt = fmt.offset(1);
                                if !(*(*__ctype_b_loc()).offset(
                                    *fresh5 as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
                                ) as ::core::ffi::c_int
                                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                                        as ::core::ffi::c_int
                                    != 0)
                                {
                                    break;
                                }
                            }
                            break;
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
            let mut current_block_89: u64;
            match *fmt as ::core::ffi::c_int {
                76 => {
                    fmt = fmt.offset(1);
                    modifier = LM_LONG_DOUBLE;
                    current_block_89 = 17995254032144898061;
                }
                108 => {
                    fmt = fmt.offset(1);
                    if *fmt as ::core::ffi::c_int == 'l' as i32 {
                        fmt = fmt.offset(1);
                        modifier = LM_LONG_LONG;
                    } else {
                        modifier = LM_LONG;
                    }
                    current_block_89 = 17995254032144898061;
                }
                122 => {
                    fmt = fmt.offset(1);
                    modifier = LM_SIZE_T;
                    current_block_89 = 17995254032144898061;
                }
                106 => {
                    fmt = fmt.offset(1);
                    modifier = LM_INTMAX_T;
                    current_block_89 = 17995254032144898061;
                }
                116 => {
                    fmt = fmt.offset(1);
                    modifier = LM_PTRDIFF_T;
                    current_block_89 = 17995254032144898061;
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
                    current_block_89 = 17995254032144898061;
                }
                104 => {
                    fmt = fmt.offset(1);
                    if *fmt as ::core::ffi::c_int == 'h' as i32 {
                        fmt = fmt.offset(1);
                    }
                    current_block_89 = 14470019174900403866;
                }
                _ => {
                    current_block_89 = 14470019174900403866;
                }
            }
            match current_block_89 {
                14470019174900403866 => {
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
                    current_block = 7348614267943210136;
                }
                83 => {
                    let mut str_0: *mut zend_string = ap.arg::<*mut zend_string>();
                    s_len = (*str_0).len;
                    s = &raw mut (*str_0).val as *mut ::core::ffi::c_char;
                    if php_zend_type_core::value_is_nonzero(adjust_precision as ::core::ffi::c_int) && (precision as size_t) < s_len
                    {
                        s_len = precision as size_t;
                    }
                    current_block = 7348614267943210136;
                }
                117 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 10997093565135682098;
                    }
                    5 => {
                        current_block = 15845435031165235414;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                    4 => {
                        current_block = 278937400283413708;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                    3 => {
                        current_block = 14995787043715239948;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                    1 => {
                        current_block = 4455092211720598693;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                    2 => {
                        current_block = 10182208790318882764;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                    _ => {
                        current_block = 13748764813274277612;
                        match current_block {
                            13748764813274277612 => {
                                i_num = ap.arg::<::core::ffi::c_uint>() as int64_t;
                            }
                            278937400283413708 => {
                                i_num = ap.arg::<size_t>() as int64_t;
                            }
                            14995787043715239948 => {
                                i_num = ap.arg::<::core::ffi::c_ulonglong>() as int64_t;
                            }
                            4455092211720598693 => {
                                i_num = ap.arg::<uintmax_t>() as int64_t;
                            }
                            10182208790318882764 => {
                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                            }
                            _ => {
                                i_num = ap.arg::<::core::ffi::c_ulong>() as int64_t;
                            }
                        }
                        current_block = 2654789556458940117;
                    }
                },
                100 | 105 => {
                    current_block = 2654789556458940117;
                }
                111 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 10997093565135682098;
                    }
                    5 => {
                        current_block = 8091934656541450511;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                    4 => {
                        current_block = 11247039301538116370;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                    3 => {
                        current_block = 13914122353492019223;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                    1 => {
                        current_block = 8055208206472531222;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                    2 => {
                        current_block = 8175953936672432904;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                    _ => {
                        current_block = 9013354280723037643;
                        match current_block {
                            9013354280723037643 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            11247039301538116370 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            13914122353492019223 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            8055208206472531222 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            8175953936672432904 => {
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
                        current_block = 7348614267943210136;
                    }
                },
                120 | 88 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 10997093565135682098;
                    }
                    5 => {
                        current_block = 10908281973997622313;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                    4 => {
                        current_block = 10557704629706872365;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                    3 => {
                        current_block = 10780894320342023012;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                    1 => {
                        current_block = 10169995496972861575;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                    2 => {
                        current_block = 4318450529653570229;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                    _ => {
                        current_block = 17683333133549291426;
                        match current_block {
                            17683333133549291426 => {
                                ui_num = ap.arg::<::core::ffi::c_uint>() as uint64_t;
                            }
                            10557704629706872365 => {
                                ui_num = ap.arg::<size_t>() as uint64_t;
                            }
                            10780894320342023012 => {
                                ui_num = ap.arg::<::core::ffi::c_ulonglong>() as uint64_t;
                            }
                            10169995496972861575 => {
                                ui_num = ap.arg::<uintmax_t>() as uint64_t;
                            }
                            4318450529653570229 => {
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
                        current_block = 7348614267943210136;
                    }
                },
                115 => {
                    s = ap.arg::<*mut ::core::ffi::c_char>();
                    if php_zend_type_core::ptr_is_present(s.is_null()) {
                        if !adjust_precision {
                            s_len = strlen(s);
                        } else {
                            s_len = zend_strnlen(s, precision as size_t);
                        }
                    } else {
                        s = S_NULL.as_ptr() as *mut ::core::ffi::c_char;
                        s_len = S_NULL_LEN as size_t;
                    }
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 7348614267943210136;
                }
                102 | 70 | 101 | 69 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 14468469071631523393;
                        match current_block {
                            13359921959551849012 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"nan\0" as *const u8 as *const ::core::ffi::c_char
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
                            s = b"inf\0" as *const u8 as *const ::core::ffi::c_char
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
                        current_block = 7348614267943210136;
                    }
                    0 => {
                        current_block = 13359921959551849012;
                        match current_block {
                            13359921959551849012 => {
                                fp_num = ap.arg::<::core::ffi::c_double>();
                            }
                            _ => {
                                fp_num = ap.arg_long_double();
                            }
                        }
                        if php_zend_type_core::value_is_nonzero(fp_num.is_nan() as i32) {
                            s = b"nan\0" as *const u8 as *const ::core::ffi::c_char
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
                            s = b"inf\0" as *const u8 as *const ::core::ffi::c_char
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
                        current_block = 7348614267943210136;
                    }
                    _ => {
                        current_block = 10997093565135682098;
                    }
                },
                103 | 107 | 71 | 72 => match modifier as ::core::ffi::c_uint {
                    6 => {
                        current_block = 213477134234126198;
                        match current_block {
                            6040435772497158530 => {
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
                                let fresh6 = s;
                                s = s.offset(1);
                                prefix_char = *fresh6;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                            s_len = strlen(s);
                            if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                                && strchr(s, '.' as i32).is_null()
                            {
                                let fresh7 = s_len;
                                s_len = s_len.wrapping_add(1);
                                *s.offset(fresh7 as isize) = '.' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 7348614267943210136;
                    }
                    0 => {
                        current_block = 6040435772497158530;
                        match current_block {
                            6040435772497158530 => {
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
                                let fresh6 = s;
                                s = s.offset(1);
                                prefix_char = *fresh6;
                            } else if print_sign {
                                prefix_char = '+' as i32 as ::core::ffi::c_char;
                            } else if print_blank {
                                prefix_char = ' ' as i32 as ::core::ffi::c_char;
                            }
                            s_len = strlen(s);
                            if php_zend_type_core::value_is_nonzero(alternate_form as ::core::ffi::c_int)
                                && strchr(s, '.' as i32).is_null()
                            {
                                let fresh7 = s_len;
                                s_len = s_len.wrapping_add(1);
                                *s.offset(fresh7 as isize) = '.' as i32 as ::core::ffi::c_char;
                            }
                        }
                        current_block = 7348614267943210136;
                    }
                    _ => {
                        current_block = 10997093565135682098;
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
                    current_block = 7348614267943210136;
                }
                37 => {
                    char_buf[0 as ::core::ffi::c_int as usize] = '%' as i32 as ::core::ffi::c_char;
                    s = (&raw mut char_buf as *mut ::core::ffi::c_char)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char;
                    s_len = 1 as size_t;
                    pad_char = ' ' as i32 as ::core::ffi::c_char;
                    current_block = 7348614267943210136;
                }
                110 => {
                    *ap.arg::<*mut ::core::ffi::c_int>() = if php_zend_type_core::value_is_nonzero(is_char as ::core::ffi::c_int) {
                        (*(xbuf as *mut smart_string)).len as ::core::ffi::c_int
                    } else {
                        (*(*(xbuf as *mut smart_str)).s).len as ::core::ffi::c_int
                    };
                    current_block = 1072021411631928089;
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
                    current_block = 7348614267943210136;
                }
                NUL => {
                    continue;
                }
                _ => {
                    current_block = 7996638063430002257;
                }
            }
            match current_block {
                1072021411631928089 => {}
                _ => {
                    match current_block {
                        2654789556458940117 => {
                            if *fmt as ::core::ffi::c_int != 'u' as i32 {
                                match modifier as ::core::ffi::c_uint {
                                    6 => {
                                        current_block = 10997093565135682098;
                                    }
                                    5 => {
                                        current_block = 17032000368352546509;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                    4 => {
                                        current_block = 14457308378375960368;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                    3 => {
                                        current_block = 16866858920142560547;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                    1 => {
                                        current_block = 2295665020514290506;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                    2 => {
                                        current_block = 5392672573049929941;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                    _ => {
                                        current_block = 5693773034643798688;
                                        match current_block {
                                            5693773034643798688 => {
                                                i_num = ap.arg::<::core::ffi::c_int>() as int64_t;
                                            }
                                            14457308378375960368 => {
                                                i_num = ap.arg::<ssize_t>() as int64_t;
                                            }
                                            16866858920142560547 => {
                                                i_num =
                                                    ap.arg::<::core::ffi::c_longlong>() as int64_t;
                                            }
                                            2295665020514290506 => {
                                                i_num = ap.arg::<intmax_t>() as int64_t;
                                            }
                                            5392672573049929941 => {
                                                i_num = ap.arg::<ptrdiff_t>() as int64_t;
                                            }
                                            _ => {
                                                i_num = ap.arg::<::core::ffi::c_long>() as int64_t;
                                            }
                                        }
                                        current_block = 5590933039760577279;
                                    }
                                }
                            } else {
                                current_block = 5590933039760577279;
                            }
                            match current_block {
                                10997093565135682098 => {}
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
                                    current_block = 7348614267943210136;
                                }
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        10997093565135682098 => {
                            zend_error(
                                E_ERROR,
                                b"Illegal length modifier specified '%c' in s[np]printf call\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                *fmt as ::core::ffi::c_int,
                            );
                            current_block = 7996638063430002257;
                        }
                        _ => {}
                    }
                    match current_block {
                        7996638063430002257 => {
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
                            if is_char {
                                smart_string_appendc_ex(
                                    xbuf as *mut smart_string,
                                    *s,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            } else {
                                smart_str_appendc(xbuf as *mut smart_str, *s);
                            }
                            s = s.offset(1);
                            s_len = s_len.wrapping_sub(1);
                            min_width -= 1;
                        }
                        if is_char {
                            smart_string_alloc(
                                xbuf as *mut smart_string,
                                (min_width as size_t).wrapping_sub(s_len),
                                0 as ::core::ffi::c_int != 0,
                            );
                            memset(
                                (*(xbuf as *mut smart_string))
                                    .c
                                    .offset((*(xbuf as *mut smart_string)).len as isize)
                                    as *mut ::core::ffi::c_void,
                                pad_char as ::core::ffi::c_int,
                                (min_width as size_t).wrapping_sub(s_len),
                            );
                            let ref mut fresh8 = (*(xbuf as *mut smart_string)).len;
                            *fresh8 =
                                (*fresh8).wrapping_add((min_width as size_t).wrapping_sub(s_len));
                        } else {
                            smart_str_alloc(
                                xbuf as *mut smart_str,
                                (min_width as size_t).wrapping_sub(s_len),
                                0 as ::core::ffi::c_int != 0,
                            );
                            memset(
                                (&raw mut (*(*(xbuf as *mut smart_str)).s).val
                                    as *mut ::core::ffi::c_char)
                                    .offset((*(*(xbuf as *mut smart_str)).s).len as isize)
                                    as *mut ::core::ffi::c_void,
                                pad_char as ::core::ffi::c_int,
                                (min_width as size_t).wrapping_sub(s_len),
                            );
                            let ref mut fresh9 = (*(*(xbuf as *mut smart_str)).s).len;
                            *fresh9 =
                                (*fresh9).wrapping_add((min_width as size_t).wrapping_sub(s_len));
                        }
                    }
                    if is_char {
                        smart_string_appendl_ex(
                            xbuf as *mut smart_string,
                            s,
                            s_len,
                            0 as ::core::ffi::c_int != 0,
                        );
                    } else {
                        smart_str_appendl(xbuf as *mut smart_str, s, s_len);
                    }
                    if php_zend_type_core::value_is_nonzero(adjust_width as ::core::ffi::c_int)
                        && adjust as ::core::ffi::c_uint
                            == LEFT as ::core::ffi::c_int as ::core::ffi::c_uint
                        && min_width as size_t > s_len
                    {
                        if is_char {
                            smart_string_alloc(
                                xbuf as *mut smart_string,
                                (min_width as size_t).wrapping_sub(s_len),
                                0 as ::core::ffi::c_int != 0,
                            );
                            memset(
                                (*(xbuf as *mut smart_string))
                                    .c
                                    .offset((*(xbuf as *mut smart_string)).len as isize)
                                    as *mut ::core::ffi::c_void,
                                pad_char as ::core::ffi::c_int,
                                (min_width as size_t).wrapping_sub(s_len),
                            );
                            let ref mut fresh10 = (*(xbuf as *mut smart_string)).len;
                            *fresh10 =
                                (*fresh10).wrapping_add((min_width as size_t).wrapping_sub(s_len));
                        } else {
                            smart_str_alloc(
                                xbuf as *mut smart_str,
                                (min_width as size_t).wrapping_sub(s_len),
                                0 as ::core::ffi::c_int != 0,
                            );
                            memset(
                                (&raw mut (*(*(xbuf as *mut smart_str)).s).val
                                    as *mut ::core::ffi::c_char)
                                    .offset((*(*(xbuf as *mut smart_str)).s).len as isize)
                                    as *mut ::core::ffi::c_void,
                                pad_char as ::core::ffi::c_int,
                                (min_width as size_t).wrapping_sub(s_len),
                            );
                            let ref mut fresh11 = (*(*(xbuf as *mut smart_str)).s).len;
                            *fresh11 =
                                (*fresh11).wrapping_add((min_width as size_t).wrapping_sub(s_len));
                        }
                    }
                    zend_tmp_string_release(tmp_str);
                }
            }
        }
        fmt = fmt.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn php_printf_to_smart_string(
    mut buf: *mut smart_string,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) {
    let mut ap = VaListImpl::from_va_list(ap);

    xbuf_format_converter(
        buf as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int != 0,
        format,
        ap.as_va_list(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn php_printf_to_smart_str(
    mut buf: *mut smart_str,
    mut format: *const ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) {
    let mut ap = VaListImpl::from_va_list(ap);

    xbuf_format_converter(
        buf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int != 0,
        format,
        ap.as_va_list(),
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_falloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> size_t {
    let mut current_block_11: u64;
    if php_zend_type_core::ptr_is_absent((*str).s.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        current_block_11 = 3939132795098822283;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 3939132795098822283;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        3939132795098822283 => {
            if persistent {
                let mut success: bool = smart_str_frealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            } else {
                let mut success_0: bool = smart_str_ferealloc(str, len, fallible);
                if (if 0 != 0 {
                    fallible as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                }) != 0
                    && !success_0
                {
                    return -(1 as ::core::ffi::c_int) as size_t;
                }
            }
        }
        _ => {}
    }
    return len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_alloc(
    mut str: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    let mut result: size_t = smart_str_falloc(str, len, persistent, false_0 != 0);
    return result;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc_ex(
    mut dest: *mut smart_str,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_str_alloc(dest, 1 as size_t, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1 as size_t) as isize) = ch;
    (*(*dest).s).len = new_len;
}
#[inline(always)]
unsafe extern "C" fn smart_str_fappendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> bool {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return false_0 != 0;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize)
            as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    return true_0 != 0;
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl_ex(
    mut dest: *mut smart_str,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    smart_str_fappendl_ex(dest, str, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendl(
    mut dest: *mut smart_str,
    mut src: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    smart_str_appendl_ex(dest, src, length, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_appendc(mut dest: *mut smart_str, mut ch: ::core::ffi::c_char) {
    smart_str_appendc_ex(dest, ch, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    if php_zend_type_core::ptr_is_absent((*str).c.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (len >= (*str).a.wrapping_sub((*str).len)) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        if persistent {
            _smart_string_alloc_persistent(str, len);
        } else {
            _smart_string_alloc(str, len);
        }
    }
    return (*str).len.wrapping_add(len);
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendc_ex(
    mut dest: *mut smart_string,
    mut ch: ::core::ffi::c_char,
    mut persistent: bool,
) {
    (*dest).len = smart_string_alloc(dest, 1 as size_t, persistent);
    *(*dest)
        .c
        .offset((*dest).len.wrapping_sub(1 as size_t) as isize) = ch;
}
#[inline(always)]
unsafe extern "C" fn smart_string_appendl_ex(
    mut dest: *mut smart_string,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    let mut new_len: size_t = smart_string_alloc(dest, len, persistent);
    memcpy(
        (*dest).c.offset((*dest).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*dest).len = new_len;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_long;
pub const DBL_MANT_DIG: ::core::ffi::c_int = __DBL_MANT_DIG__;
pub const DBL_MIN_EXP: ::core::ffi::c_int = __DBL_MIN_EXP__;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __DBL_MANT_DIG__: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const __DBL_MIN_EXP__: ::core::ffi::c_int = -(1021 as ::core::ffi::c_int);
