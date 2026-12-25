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
pub struct _zend_strtod_bigint {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_fiber_context {
    _private: [u8; 0],
}

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn zend_std_get_properties(object: *mut zend_object) -> *mut HashTable;
    fn zend_get_recursion_guard(zobj: *mut zend_object) -> *mut uint32_t;
    fn zend_get_properties_for(obj: *mut zval, purpose: zend_prop_purpose) -> *mut HashTable;
    fn zend_read_property_ex(
        scope: *mut zend_class_entry,
        object: *mut zend_object,
        name: *mut zend_string,
        silent: bool,
        rv: *mut zval,
    ) -> *mut zval;
    fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: size_t,
    ) -> *mut zval;
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    fn zend_gcvt(
        value: ::core::ffi::c_double,
        ndigit: ::core::ffi::c_int,
        dec_point: ::core::ffi::c_char,
        exponent: ::core::ffi::c_char,
        buf: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: size_t,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> uint8_t;
    static mut executor_globals: zend_executor_globals;
    static mut core_globals: _php_core_globals;
    fn php_next_utf8_char(
        str: *const ::core::ffi::c_uchar,
        str_len: size_t,
        cursor: *mut size_t,
        status: *mut zend_result,
    ) -> ::core::ffi::c_uint;
    fn smart_str_ferealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    fn smart_str_frealloc(str: *mut smart_str, len: size_t, fallible: bool) -> bool;
    static mut php_json_serializable_ce: *mut zend_class_entry;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_atomic_bool_s {
    pub value: bool,
}
pub type zend_atomic_bool = zend_atomic_bool_s;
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
pub type HashPosition = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _HashTableIterator {
    pub ht: *mut HashTable,
    pub pos: HashPosition,
    pub next_copy: uint32_t,
}
pub type HashTableIterator = _HashTableIterator;
pub type _zend_oom_state = ::core::ffi::c_uint;
pub const ZEND_OOM_STATE_HANDLED: _zend_oom_state = 3;
pub const ZEND_OOM_STATE_HANDLING: _zend_oom_state = 2;
pub const ZEND_OOM_STATE_PENDING: _zend_oom_state = 1;
pub const ZEND_OOM_STATE_NONE: _zend_oom_state = 0;
pub type zend_oom_state = _zend_oom_state;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_oom_info {
    pub state: zend_oom_state,
    pub lineno: uint32_t,
    pub message: *mut zend_string,
    pub filename: *mut zend_string,
}
pub type zend_oom_info = _zend_oom_info;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smart_str {
    pub s: *mut zend_string,
    pub a: size_t,
}
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type C2RustUnnamed_15 = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: C2RustUnnamed_15 = 1;
pub const ZEND_PROPERTY_HOOK_GET: C2RustUnnamed_15 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_lazy_objects_store {
    pub infos: HashTable,
}
pub type zend_lazy_objects_store = _zend_lazy_objects_store;
pub type zend_strtod_bigint = _zend_strtod_bigint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_strtod_state {
    pub freelist: [*mut zend_strtod_bigint; 8],
    pub p5s: *mut zend_strtod_bigint,
    pub result: *mut ::core::ffi::c_char,
}
pub type zend_strtod_state = _zend_strtod_state;
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type zend_stack = _zend_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_stack {
    pub size: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_executor_globals {
    pub uninitialized_zval: zval,
    pub error_zval: zval,
    pub symtable_cache: [*mut zend_array; 32],
    pub symtable_cache_limit: *mut *mut zend_array,
    pub symtable_cache_ptr: *mut *mut zend_array,
    pub symbol_table: zend_array,
    pub included_files: HashTable,
    pub bailout: *mut sigjmp_buf,
    pub error_reporting: ::core::ffi::c_int,
    pub fatal_error_backtrace_on: bool,
    pub last_fatal_error_backtrace: zval,
    pub exit_status: ::core::ffi::c_int,
    pub function_table: *mut HashTable,
    pub class_table: *mut HashTable,
    pub zend_constants: *mut HashTable,
    pub vm_stack_top: *mut zval,
    pub vm_stack_end: *mut zval,
    pub vm_stack: zend_vm_stack,
    pub vm_stack_page_size: size_t,
    pub current_execute_data: *mut _zend_execute_data,
    pub fake_scope: *const zend_class_entry,
    pub jit_trace_num: uint32_t,
    pub current_observed_frame: *mut zend_execute_data,
    pub ticks_count: ::core::ffi::c_int,
    pub precision: zend_long,
    pub persistent_constants_count: uint32_t,
    pub persistent_functions_count: uint32_t,
    pub persistent_classes_count: uint32_t,
    pub no_extensions: bool,
    pub full_tables_cleanup: bool,
    pub vm_interrupt: zend_atomic_bool,
    pub timed_out: zend_atomic_bool,
    pub in_autoload: *mut HashTable,
    pub hard_timeout: zend_long,
    pub stack_base: *mut ::core::ffi::c_void,
    pub stack_limit: *mut ::core::ffi::c_void,
    pub regular_list: HashTable,
    pub persistent_list: HashTable,
    pub user_error_handler_error_reporting: ::core::ffi::c_int,
    pub exception_ignore_args: bool,
    pub user_error_handler: zval,
    pub user_exception_handler: zval,
    pub user_error_handlers_error_reporting: zend_stack,
    pub user_error_handlers: zend_stack,
    pub user_exception_handlers: zend_stack,
    pub exception_class: *mut zend_class_entry,
    pub error_handling: zend_error_handling_t,
    pub capture_warnings_during_sccp: ::core::ffi::c_int,
    pub timeout_seconds: zend_long,
    pub ini_directives: *mut HashTable,
    pub modified_ini_directives: *mut HashTable,
    pub error_reporting_ini_entry: *mut zend_ini_entry,
    pub objects_store: zend_objects_store,
    pub lazy_objects_store: zend_lazy_objects_store,
    pub exception: *mut zend_object,
    pub prev_exception: *mut zend_object,
    pub opline_before_exception: *const zend_op,
    pub exception_op: [zend_op; 3],
    pub current_module: *mut _zend_module_entry,
    pub active: bool,
    pub flags: uint8_t,
    pub assertions: zend_long,
    pub ht_iterators_count: uint32_t,
    pub ht_iterators_used: uint32_t,
    pub ht_iterators: *mut HashTableIterator,
    pub ht_iterators_slots: [HashTableIterator; 16],
    pub saved_fpu_cw_ptr: *mut ::core::ffi::c_void,
    pub trampoline: zend_function,
    pub call_trampoline_op: zend_op,
    pub weakrefs: HashTable,
    pub exception_string_param_max_len: zend_long,
    pub get_gc_buffer: zend_get_gc_buffer,
    pub main_fiber_context: *mut zend_fiber_context,
    pub current_fiber_context: *mut zend_fiber_context,
    pub active_fiber: *mut zend_fiber,
    pub fiber_stack_size: size_t,
    pub record_errors: bool,
    pub num_errors: uint32_t,
    pub errors: *mut *mut zend_error_info,
    pub filename_override: *mut zend_string,
    pub lineno_override: zend_long,
    pub call_stack: zend_call_stack,
    pub max_allowed_stack_size: zend_long,
    pub reserved_stack_size: zend_ulong,
    pub strtod_state: zend_strtod_state,
    pub reserved: [*mut ::core::ffi::c_void; 6],
    pub delayed_oom: zend_oom_info,
}
pub type zend_call_stack = _zend_call_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_call_stack {
    pub base: *mut ::core::ffi::c_void,
    pub max_size: size_t,
}
pub type zend_fiber = _zend_fiber;
pub type zend_fiber_context = _zend_fiber_context;
pub type zend_objects_store = _zend_objects_store;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_objects_store {
    pub object_buckets: *mut *mut zend_object,
    pub top: uint32_t,
    pub size: uint32_t,
    pub free_list_head: ::core::ffi::c_int,
}
pub type zend_vm_stack = *mut _zend_vm_stack;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_vm_stack {
    pub top: *mut zval,
    pub end: *mut zval,
    pub prev: zend_vm_stack,
}
pub type zend_executor_globals = _zend_executor_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_core_globals {
    pub output_buffering: zend_long,
    pub implicit_flush: bool,
    pub enable_dl: bool,
    pub display_errors: uint8_t,
    pub display_startup_errors: bool,
    pub log_errors: bool,
    pub ignore_repeated_errors: bool,
    pub ignore_repeated_source: bool,
    pub report_memleaks: bool,
    pub output_handler: *mut ::core::ffi::c_char,
    pub unserialize_callback_func: *mut ::core::ffi::c_char,
    pub serialize_precision: zend_long,
    pub memory_limit: zend_long,
    pub max_memory_limit: zend_long,
    pub max_input_time: zend_long,
    pub error_log: *mut ::core::ffi::c_char,
    pub doc_root: *mut ::core::ffi::c_char,
    pub user_dir: *mut ::core::ffi::c_char,
    pub include_path: *mut ::core::ffi::c_char,
    pub open_basedir: *mut ::core::ffi::c_char,
    pub open_basedir_modified: bool,
    pub extension_dir: *mut ::core::ffi::c_char,
    pub php_binary: *mut ::core::ffi::c_char,
    pub sys_temp_dir: *mut ::core::ffi::c_char,
    pub upload_tmp_dir: *mut ::core::ffi::c_char,
    pub upload_max_filesize: zend_long,
    pub error_append_string: *mut ::core::ffi::c_char,
    pub error_prepend_string: *mut ::core::ffi::c_char,
    pub auto_prepend_file: *mut ::core::ffi::c_char,
    pub auto_append_file: *mut ::core::ffi::c_char,
    pub input_encoding: *mut ::core::ffi::c_char,
    pub internal_encoding: *mut ::core::ffi::c_char,
    pub output_encoding: *mut ::core::ffi::c_char,
    pub arg_separator: arg_separators,
    pub variables_order: *mut ::core::ffi::c_char,
    pub rfc1867_protected_variables: HashTable,
    pub connection_status: ::core::ffi::c_short,
    pub ignore_user_abort: bool,
    pub header_is_being_sent: ::core::ffi::c_uchar,
    pub tick_functions: zend_llist,
    pub http_globals: [zval; 6],
    pub expose_php: bool,
    pub register_argc_argv: bool,
    pub auto_globals_jit: bool,
    pub html_errors: bool,
    pub xmlrpc_errors: bool,
    pub docref_root: *mut ::core::ffi::c_char,
    pub docref_ext: *mut ::core::ffi::c_char,
    pub xmlrpc_error_number: zend_long,
    pub activated_auto_globals: [bool; 8],
    pub modules_activated: bool,
    pub file_uploads: bool,
    pub during_request_startup: bool,
    pub allow_url_fopen: bool,
    pub enable_post_data_reading: bool,
    pub report_zend_debug: bool,
    pub last_error_type: ::core::ffi::c_int,
    pub last_error_lineno: ::core::ffi::c_int,
    pub last_error_message: *mut zend_string,
    pub last_error_file: *mut zend_string,
    pub php_sys_temp_dir: *mut ::core::ffi::c_char,
    pub max_input_nesting_level: zend_long,
    pub max_input_vars: zend_long,
    pub user_ini_filename: *mut ::core::ffi::c_char,
    pub user_ini_cache_ttl: zend_long,
    pub request_order: *mut ::core::ffi::c_char,
    pub mail_log: *mut ::core::ffi::c_char,
    pub mail_cr_lf_mode: *mut zend_string,
    pub mail_x_header: bool,
    pub mail_mixed_lf_and_crlf: bool,
    pub in_error_log: bool,
    pub allow_url_include: bool,
    pub in_user_include: bool,
    pub have_called_openlog: bool,
    pub syslog_facility: zend_long,
    pub syslog_ident: *mut ::core::ffi::c_char,
    pub syslog_filter: zend_long,
    pub error_log_mode: zend_long,
}
pub type arg_separators = _arg_separators;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _arg_separators {
    pub output: *mut zend_string,
    pub input: *mut zend_string,
}
pub type php_json_error_code = ::core::ffi::c_uint;
pub const PHP_JSON_ERROR_NON_BACKED_ENUM: php_json_error_code = 11;
pub const PHP_JSON_ERROR_UTF16: php_json_error_code = 10;
pub const PHP_JSON_ERROR_INVALID_PROPERTY_NAME: php_json_error_code = 9;
pub const PHP_JSON_ERROR_UNSUPPORTED_TYPE: php_json_error_code = 8;
pub const PHP_JSON_ERROR_INF_OR_NAN: php_json_error_code = 7;
pub const PHP_JSON_ERROR_RECURSION: php_json_error_code = 6;
pub const PHP_JSON_ERROR_UTF8: php_json_error_code = 5;
pub const PHP_JSON_ERROR_SYNTAX: php_json_error_code = 4;
pub const PHP_JSON_ERROR_CTRL_CHAR: php_json_error_code = 3;
pub const PHP_JSON_ERROR_STATE_MISMATCH: php_json_error_code = 2;
pub const PHP_JSON_ERROR_DEPTH: php_json_error_code = 1;
pub const PHP_JSON_ERROR_NONE: php_json_error_code = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _php_json_encoder {
    pub depth: ::core::ffi::c_int,
    pub max_depth: ::core::ffi::c_int,
    pub error_code: php_json_error_code,
}
pub type php_json_encoder = _php_json_encoder;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_OBJECT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const ZEND_GUARD_RECURSION_JSON: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_PROTECTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_OBJ_LAZY_UNINITIALIZED: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const IS_OBJ_LAZY_PROXY: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_gc_addref(mut p: *mut zend_refcounted_h) -> uint32_t {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    return (*p).refcount;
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
pub const ZEND_ACC_VIRTUAL: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const ZEND_ACC_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_object_is_lazy(mut obj: *const zend_object) -> bool {
    return (*obj).extra_flags
        & (IS_OBJ_LAZY_UNINITIALIZED as uint32_t | IS_OBJ_LAZY_PROXY as uint32_t)
        != 0;
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_array_release(mut array: *mut zend_array) {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_array_destroy(array as *mut HashTable);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_hash_str_find_ptr(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
}
#[inline(always)]
unsafe extern "C" fn zend_array_is_list(mut array: *const zend_array) -> bool {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(array as *const HashTable) == 0 as uint32_t {
        return 1 as ::core::ffi::c_int != 0;
    }
    if php_zend_type_core::flags_any_set((*array).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return 1 as ::core::ffi::c_int != 0;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if php_zend_type_core::ptr_is_present(str_idx.is_null()) || {
                    let fresh1 = expected_idx;
                    expected_idx = expected_idx.wrapping_add(1);
                    num_idx != fresh1
                } {
                    return 0 as ::core::ffi::c_int != 0;
                }
            }
            _p = _p.offset(1);
        }
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
pub const ZEND_DOUBLE_MAX_LENGTH: ::core::ffi::c_int =
    3 as ::core::ffi::c_int + DBL_MANT_DIG - DBL_MIN_EXP;
#[inline(always)]
unsafe extern "C" fn instanceof_function(
    mut instance_ce: *const zend_class_entry,
    mut ce: *const zend_class_entry,
) -> bool {
    return instance_ce == ce
        || php_zend_type_core::value_is_nonzero(instanceof_function_slow(instance_ce, ce) as ::core::ffi::c_int);
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string_ex(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
    mut oflow_info: *mut ::core::ffi::c_int,
    mut trailing_data: *mut bool,
) -> uint8_t {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0 as uint8_t;
    }
    return _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    );
}
#[inline(always)]
unsafe extern "C" fn is_numeric_string(
    mut str: *const ::core::ffi::c_char,
    mut length: size_t,
    mut lval: *mut zend_long,
    mut dval: *mut ::core::ffi::c_double,
    mut allow_errors: bool,
) -> uint8_t {
    return is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<bool>(),
    );
}
#[inline(always)]
unsafe extern "C" fn zend_print_ulong_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_ulong,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
#[inline(always)]
unsafe extern "C" fn zend_print_long_to_buf(
    mut buf: *mut ::core::ffi::c_char,
    mut num: zend_long,
) -> *mut ::core::ffi::c_char {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    return res;
}
// `zend_call_stack_position` failed to translate (Unimplemented builtin
// `__builtin_frame_address`). Private stub, same as round 3's
// `zend_object_handlers.rs` / round 6's `ext_standard_array.rs` / round
// 8's `zend_call_stack.rs`: the address of a stack slot is a faithful
// stand-in (round 1 already defines the `pub` version in zend_hash.rs;
// a second exported one would be a duplicate symbol). The caller is
// `zend_call_stack_overflowed` (the encoder's recursion guard).
unsafe extern "C" fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}

#[inline(always)]
unsafe extern "C" fn zend_call_stack_overflowed(mut stack_limit: *mut ::core::ffi::c_void) -> bool {
    return zend_call_stack_position() as uintptr_t <= stack_limit as uintptr_t;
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
        current_block_11 = 12747584562864207647;
    } else {
        len = len.wrapping_add((*(*str).s).len);
        if (len >= (*str).a) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            current_block_11 = 12747584562864207647;
        } else {
            current_block_11 = 11050875288958768710;
        }
    }
    match current_block_11 {
        12747584562864207647 => {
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
unsafe extern "C" fn smart_str_fextend_ex(
    mut dest: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut ::core::ffi::c_char {
    let mut new_len: size_t = smart_str_falloc(dest, len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && new_len == -(1 as ::core::ffi::c_int) as size_t
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut ret: *mut ::core::ffi::c_char =
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char).offset((*(*dest).s).len as isize);
    (*(*dest).s).len = new_len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn smart_str_extend_ex(
    mut dest: *mut smart_str,
    mut len: size_t,
    mut persistent: bool,
) -> *mut ::core::ffi::c_char {
    return smart_str_fextend_ex(dest, len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn smart_str_extend(
    mut dest: *mut smart_str,
    mut length: size_t,
) -> *mut ::core::ffi::c_char {
    return smart_str_extend_ex(dest, length, false_0 != 0);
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
unsafe extern "C" fn smart_str_append_long_ex(
    mut dest: *mut smart_str,
    mut num: zend_long,
    mut persistent: bool,
) {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_long_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize)
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
}
#[inline(always)]
unsafe extern "C" fn smart_str_append_long(mut dest: *mut smart_str, mut num: zend_long) {
    smart_str_append_long_ex(dest, num, false_0 != 0);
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
pub const PHP_JSON_HEX_TAG: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const PHP_JSON_HEX_AMP: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const PHP_JSON_HEX_APOS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const PHP_JSON_HEX_QUOT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const PHP_JSON_FORCE_OBJECT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const PHP_JSON_NUMERIC_CHECK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const PHP_JSON_UNESCAPED_SLASHES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const PHP_JSON_PRETTY_PRINT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const PHP_JSON_UNESCAPED_UNICODE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const PHP_JSON_PARTIAL_OUTPUT_ON_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int;
pub const PHP_JSON_PRESERVE_ZERO_FRACTION: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int;
pub const PHP_JSON_UNESCAPED_LINE_TERMINATORS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const PHP_JSON_INVALID_UTF8_IGNORE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const PHP_JSON_INVALID_UTF8_SUBSTITUTE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 21 as ::core::ffi::c_int;
static mut digits: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789abcdef\0")
};
#[inline(always)]
unsafe extern "C" fn php_json_check_stack_limit() -> bool {
    return zend_call_stack_overflowed(executor_globals.stack_limit);
}
#[inline]
unsafe extern "C" fn php_json_pretty_print_char(
    mut buf: *mut smart_str,
    mut options: ::core::ffi::c_int,
    mut c: ::core::ffi::c_char,
) {
    if php_zend_type_core::flags_any_set(options, PHP_JSON_PRETTY_PRINT) {
        smart_str_appendc(buf, c);
    }
}
#[inline]
unsafe extern "C" fn php_json_pretty_print_indent(
    mut buf: *mut smart_str,
    mut options: ::core::ffi::c_int,
    mut encoder: *const php_json_encoder,
) {
    if php_zend_type_core::flags_any_set(options, PHP_JSON_PRETTY_PRINT) {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*encoder).depth {
            smart_str_appendl(
                buf,
                b"    \0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            );
            i += 1;
        }
    }
}
#[inline]
unsafe extern "C" fn php_json_is_valid_double(mut d: ::core::ffi::c_double) -> bool {
    return if d.is_infinite() {
        if d.is_sign_positive() {
            1
        } else {
            -1
        }
    } else {
        0
    } == 0
        && php_zend_type_core::value_is_zero(d.is_nan() as i32);
}
#[inline]
unsafe extern "C" fn php_json_encode_double(
    mut buf: *mut smart_str,
    mut d: ::core::ffi::c_double,
    mut options: ::core::ffi::c_int,
) {
    let mut len: size_t = 0;
    let mut num: [::core::ffi::c_char; 1077] = [0; 1077];
    zend_gcvt(
        d,
        core_globals.serialize_precision as ::core::ffi::c_int,
        '.' as i32 as ::core::ffi::c_char,
        'e' as i32 as ::core::ffi::c_char,
        &raw mut num as *mut ::core::ffi::c_char,
    );
    len = strlen(&raw mut num as *mut ::core::ffi::c_char);
    if php_zend_type_core::flags_any_set(options, PHP_JSON_PRESERVE_ZERO_FRACTION)
        && strchr(&raw mut num as *mut ::core::ffi::c_char, '.' as i32).is_null()
        && len < (ZEND_DOUBLE_MAX_LENGTH - 2 as ::core::ffi::c_int) as size_t
    {
        let fresh2 = len;
        len = len.wrapping_add(1);
        num[fresh2 as usize] = '.' as i32 as ::core::ffi::c_char;
        let fresh3 = len;
        len = len.wrapping_add(1);
        num[fresh3 as usize] = '0' as i32 as ::core::ffi::c_char;
        num[len as usize] = '\0' as i32 as ::core::ffi::c_char;
    }
    smart_str_appendl(buf, &raw mut num as *mut ::core::ffi::c_char, len);
}
unsafe extern "C" fn php_json_encode_array(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut options: ::core::ffi::c_int,
    mut encoder: *mut php_json_encoder,
) -> zend_result {
    let mut encode_as_object: bool = php_zend_type_core::flags_any_set(options, PHP_JSON_FORCE_OBJECT);
    let mut need_comma: bool = false_0 != 0;
    let mut myht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut prop_ht: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut recursion_rc: *mut zend_refcounted = ::core::ptr::null_mut::<zend_refcounted>();
    if php_json_check_stack_limit() {
        (*encoder).error_code = PHP_JSON_ERROR_DEPTH;
        if php_zend_type_core::flags_any_set(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
            smart_str_appendl(
                buf,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            );
        }
        return FAILURE;
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_ARRAY {
        myht = (*val).value.arr as *mut HashTable;
        recursion_rc = myht as *mut zend_refcounted;
        prop_ht = ::core::ptr::null_mut::<HashTable>();
        encode_as_object = encode_as_object as ::core::ffi::c_int != 0 || !zend_array_is_list(myht);
    } else if (*(*val).value.obj).properties.is_null()
        && (*(*(*val).value.obj).handlers).get_properties_for.is_none()
        && (*(*(*val).value.obj).handlers).get_properties
            == Some(
                zend_std_get_properties as unsafe extern "C" fn(*mut zend_object) -> *mut HashTable,
            )
        && (*(*(*val).value.obj).ce).num_hooked_props == 0 as uint32_t
        && !zend_object_is_lazy((*val).value.obj)
    {
        let mut obj: *mut zend_object = (*val).value.obj as *mut zend_object;
        let mut ce: *const zend_class_entry = (*obj).ce;
        if php_zend_type_core::flags_any_set(zval_gc_flags((*obj).gc.u.type_info), GC_PROTECTED as uint32_t) {
            (*encoder).error_code = PHP_JSON_ERROR_RECURSION;
            smart_str_appendl(
                buf,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            );
            return FAILURE;
        }
        if php_zend_type_core::ptr_is_present(obj.is_null()) {
            if php_zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                (*obj).gc.u.type_info |= (((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
        }
        smart_str_appendc(buf, '{' as i32 as ::core::ffi::c_char);
        (*encoder).depth += 1;
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < (*ce).default_properties_count {
            let mut prop_info: *mut zend_property_info =
                *(*ce).properties_info_table.offset(i as isize) as *mut zend_property_info;
            if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                if !(*(&raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == '\0' as i32
                    && (*(*prop_info).name).len > 0 as size_t)
                {
                    let mut prop: *mut zval = (obj as *mut ::core::ffi::c_char)
                        .offset((*prop_info).offset as isize)
                        as *mut zval;
                    if !(zval_get_type(prop) as ::core::ffi::c_int == IS_UNDEF) {
                        if need_comma {
                            smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
                        } else {
                            need_comma = 1 as ::core::ffi::c_int != 0;
                        }
                        php_json_pretty_print_char(
                            buf,
                            options,
                            '\n' as i32 as ::core::ffi::c_char,
                        );
                        php_json_pretty_print_indent(buf, options, encoder);
                        if php_json_escape_string(
                            buf,
                            &raw mut (*(*prop_info).name).val as *mut ::core::ffi::c_char,
                            (*(*prop_info).name).len,
                            options & !PHP_JSON_NUMERIC_CHECK,
                            encoder,
                        ) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                        {
                            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                                || php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR)
                            {
                                if php_zend_type_core::ptr_is_present(obj.is_null()) {
                                    if php_zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                                    {
                                        (*obj).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                                            << 5 as ::core::ffi::c_int)
                                            << GC_FLAGS_SHIFT)
                                            as uint32_t;
                                    }
                                }
                                return FAILURE;
                            }
                            if php_zend_type_core::ptr_is_present((*buf).s.is_null()) {
                                (*(*buf).s).len = (*(*buf).s).len.wrapping_sub(4 as size_t);
                                smart_str_appendl(
                                    buf,
                                    b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
                                    2 as size_t,
                                );
                            }
                        }
                        smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
                        php_json_pretty_print_char(buf, options, ' ' as i32 as ::core::ffi::c_char);
                        if php_json_encode_zval(buf, prop, options, encoder) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                            && php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR)
                        {
                            if php_zend_type_core::ptr_is_present(obj.is_null()) {
                                if php_zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                                {
                                    (*obj).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                                        << 5 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                            }
                            return FAILURE;
                        }
                    }
                }
            }
            i += 1;
        }
        if php_zend_type_core::ptr_is_present(obj.is_null()) {
            if php_zend_type_core::flags_are_clear(zval_gc_flags((*obj).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
                (*obj).gc.u.type_info &= !(((1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int)
                    << GC_FLAGS_SHIFT) as uint32_t;
            }
        }
        if (*encoder).depth > (*encoder).max_depth {
            (*encoder).error_code = PHP_JSON_ERROR_DEPTH;
            if php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
                return FAILURE;
            }
        }
        (*encoder).depth -= 1;
        if need_comma {
            php_json_pretty_print_char(buf, options, '\n' as i32 as ::core::ffi::c_char);
            php_json_pretty_print_indent(buf, options, encoder);
        }
        smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
        return SUCCESS;
    } else {
        let mut obj_0: *mut zend_object = (*val).value.obj as *mut zend_object;
        myht = zend_get_properties_for(val as *mut zval, ZEND_PROP_PURPOSE_JSON);
        prop_ht = myht;
        if (*(*obj_0).ce).num_hooked_props == 0 as uint32_t {
            recursion_rc = prop_ht as *mut zend_refcounted;
        } else {
            recursion_rc = obj_0 as *mut zend_refcounted;
        }
        encode_as_object = true_0 != 0;
    }
    if php_zend_type_core::ptr_is_present(recursion_rc.is_null())
        && php_zend_type_core::flags_any_set(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_PROTECTED as uint32_t)
    {
        (*encoder).error_code = PHP_JSON_ERROR_RECURSION;
        smart_str_appendl(
            buf,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        );
        if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
            zend_array_release(prop_ht as *mut zend_array);
        }
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(recursion_rc.is_null()) {
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
            (*recursion_rc).gc.u.type_info |= (((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if !encode_as_object {
        smart_str_appendc(buf, '[' as i32 as ::core::ffi::c_char);
    } else {
        smart_str_appendc(buf, '{' as i32 as ::core::ffi::c_char);
    }
    (*encoder).depth += 1;
    let mut i_0: uint32_t = if php_zend_type_core::ptr_is_present(myht.is_null()) {
        zend_hash_num_elements(myht)
    } else {
        0 as uint32_t
    };
    if php_zend_type_core::value_is_positive(i_0) {
        let mut key: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        let mut data: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut index: zend_ulong = 0;
        let mut __ht: *const HashTable = myht;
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
        let mut current_block_264: u64;
        while php_zend_type_core::value_is_positive(_count) {
            let mut _z: *mut zval = __z;
            if php_zend_type_core::flags_any_set((*__ht).u.flags, HASH_FLAG_PACKED as uint32_t) {
                __z = __z.offset(1);
                __h = _idx as zend_ulong;
                _idx = _idx.wrapping_add(1);
            } else {
                let mut _p: *mut Bucket = __z as *mut Bucket;
                __z = &raw mut (*_p.offset(1 as ::core::ffi::c_int as isize)).val as *mut zval;
                __h = (*_p).h;
                __key = (*_p).key as *mut zend_string;
                if 1 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                index = __h;
                key = __key;
                data = _z;
                let mut tmp: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                tmp.u1.type_info = IS_UNDEF as uint32_t;
                if !encode_as_object {
                    if need_comma {
                        smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
                    } else {
                        need_comma = 1 as ::core::ffi::c_int != 0;
                    }
                    php_json_pretty_print_char(buf, options, '\n' as i32 as ::core::ffi::c_char);
                    php_json_pretty_print_indent(buf, options, encoder);
                    current_block_264 = 17723783950272744135;
                } else {
                    if php_zend_type_core::ptr_is_present(key.is_null()) {
                        if *(&raw mut (*key).val as *mut ::core::ffi::c_char)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            == '\0' as i32
                            && php_zend_type_core::value_is_positive((*key).len)
                            && zval_get_type(val) as ::core::ffi::c_int == IS_OBJECT
                        {
                            current_block_264 = 10945915984064580713;
                        } else {
                            if (zval_get_type(data) as ::core::ffi::c_int
                                == 13 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                let mut prop_info_0: *mut zend_property_info =
                                    (*data).value.ptr as *mut zend_property_info;
                                if php_zend_type_core::flags_any_set((*prop_info_0).flags, ZEND_ACC_VIRTUAL as uint32_t)
                                    && (*(*prop_info_0).hooks.offset(
                                        ZEND_PROPERTY_HOOK_GET as ::core::ffi::c_int as isize,
                                    ))
                                    .is_null()
                                {
                                    current_block_264 = 10945915984064580713;
                                } else {
                                    data = zend_read_property_ex(
                                        (*prop_info_0).ce,
                                        (*val).value.obj as *mut zend_object,
                                        (*prop_info_0).name,
                                        true_0 != 0,
                                        &raw mut tmp,
                                    );
                                    if php_zend_type_core::ptr_is_present(executor_globals.exception.is_null()) {
                                        if php_zend_type_core::ptr_is_present(recursion_rc.is_null()) {
                                            if php_zend_type_core::flags_are_clear(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                                            {
                                                (*recursion_rc).gc.u.type_info &= !(((1
                                                    as ::core::ffi::c_int)
                                                    << 5 as ::core::ffi::c_int)
                                                    << GC_FLAGS_SHIFT)
                                                    as uint32_t;
                                            }
                                        }
                                        if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
                                            zend_array_release(prop_ht as *mut zend_array);
                                        }
                                        zval_ptr_dtor(&raw mut tmp);
                                        return FAILURE;
                                    }
                                    current_block_264 = 6125050927267093382;
                                }
                            } else {
                                current_block_264 = 6125050927267093382;
                            }
                            match current_block_264 {
                                10945915984064580713 => {}
                                _ => {
                                    if need_comma {
                                        smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
                                    } else {
                                        need_comma = 1 as ::core::ffi::c_int != 0;
                                    }
                                    php_json_pretty_print_char(
                                        buf,
                                        options,
                                        '\n' as i32 as ::core::ffi::c_char,
                                    );
                                    php_json_pretty_print_indent(buf, options, encoder);
                                    if php_json_escape_string(
                                        buf,
                                        &raw mut (*key).val as *mut ::core::ffi::c_char,
                                        (*key).len,
                                        options & !PHP_JSON_NUMERIC_CHECK,
                                        encoder,
                                    ) as ::core::ffi::c_int
                                        == FAILURE as ::core::ffi::c_int
                                    {
                                        if (executor_globals.delayed_oom.state
                                            as ::core::ffi::c_uint
                                            != ZEND_OOM_STATE_NONE as ::core::ffi::c_int
                                                as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int
                                            as ::core::ffi::c_long
                                            != 0
                                            || php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR)
                                        {
                                            if php_zend_type_core::ptr_is_present(recursion_rc.is_null()) {
                                                if php_zend_type_core::flags_are_clear(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                                                {
                                                    (*recursion_rc).gc.u.type_info &= !(((1
                                                        as ::core::ffi::c_int)
                                                        << 5 as ::core::ffi::c_int)
                                                        << GC_FLAGS_SHIFT)
                                                        as uint32_t;
                                                }
                                            }
                                            if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
                                                zend_array_release(prop_ht as *mut zend_array);
                                            }
                                            zval_ptr_dtor(&raw mut tmp);
                                            return FAILURE;
                                        }
                                        if php_zend_type_core::ptr_is_present((*buf).s.is_null()) {
                                            (*(*buf).s).len =
                                                (*(*buf).s).len.wrapping_sub(4 as size_t);
                                            smart_str_appendl(
                                                buf,
                                                b"\"\"\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                2 as size_t,
                                            );
                                        }
                                    }
                                    current_block_264 = 8115217508953982058;
                                }
                            }
                        }
                    } else {
                        if need_comma {
                            smart_str_appendc(buf, ',' as i32 as ::core::ffi::c_char);
                        } else {
                            need_comma = 1 as ::core::ffi::c_int != 0;
                        }
                        php_json_pretty_print_char(
                            buf,
                            options,
                            '\n' as i32 as ::core::ffi::c_char,
                        );
                        php_json_pretty_print_indent(buf, options, encoder);
                        smart_str_appendc(buf, '"' as i32 as ::core::ffi::c_char);
                        smart_str_append_long(buf, index as zend_long);
                        smart_str_appendc(buf, '"' as i32 as ::core::ffi::c_char);
                        current_block_264 = 8115217508953982058;
                    }
                    match current_block_264 {
                        10945915984064580713 => {}
                        _ => {
                            smart_str_appendc(buf, ':' as i32 as ::core::ffi::c_char);
                            php_json_pretty_print_char(
                                buf,
                                options,
                                ' ' as i32 as ::core::ffi::c_char,
                            );
                            current_block_264 = 17723783950272744135;
                        }
                    }
                }
                match current_block_264 {
                    10945915984064580713 => {}
                    _ => {
                        if php_json_encode_zval(buf, data, options, encoder) as ::core::ffi::c_int
                            == FAILURE as ::core::ffi::c_int
                            && php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR)
                        {
                            if php_zend_type_core::ptr_is_present(recursion_rc.is_null()) {
                                if php_zend_type_core::flags_are_clear(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_IMMUTABLE as uint32_t)
                                {
                                    (*recursion_rc).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                                        << 5 as ::core::ffi::c_int)
                                        << GC_FLAGS_SHIFT)
                                        as uint32_t;
                                }
                            }
                            if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
                                zend_array_release(prop_ht as *mut zend_array);
                            }
                            zval_ptr_dtor(&raw mut tmp);
                            return FAILURE;
                        }
                        zval_ptr_dtor(&raw mut tmp);
                    }
                }
            }
            _count = _count.wrapping_sub(1);
        }
    }
    if php_zend_type_core::ptr_is_present(recursion_rc.is_null()) {
        if php_zend_type_core::flags_are_clear(zval_gc_flags((*recursion_rc).gc.u.type_info), GC_IMMUTABLE as uint32_t) {
            (*recursion_rc).gc.u.type_info &= !(((1 as ::core::ffi::c_int)
                << 5 as ::core::ffi::c_int)
                << GC_FLAGS_SHIFT) as uint32_t;
        }
    }
    if (*encoder).depth > (*encoder).max_depth {
        (*encoder).error_code = PHP_JSON_ERROR_DEPTH;
        if php_zend_type_core::flags_are_clear(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
            if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
                zend_array_release(prop_ht as *mut zend_array);
            }
            return FAILURE;
        }
    }
    (*encoder).depth -= 1;
    if need_comma {
        php_json_pretty_print_char(buf, options, '\n' as i32 as ::core::ffi::c_char);
        php_json_pretty_print_indent(buf, options, encoder);
    }
    if !encode_as_object {
        smart_str_appendc(buf, ']' as i32 as ::core::ffi::c_char);
    } else {
        smart_str_appendc(buf, '}' as i32 as ::core::ffi::c_char);
    }
    if php_zend_type_core::ptr_is_present(prop_ht.is_null()) {
        zend_array_release(prop_ht as *mut zend_array);
    }
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn php_json_escape_string(
    mut buf: *mut smart_str,
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
    mut options: ::core::ffi::c_int,
    mut encoder: *mut php_json_encoder,
) -> zend_result {
    let mut pos: size_t = 0;
    let mut checkpoint: size_t = 0;
    let mut dst: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if php_zend_type_core::value_is_zero(len) {
        smart_str_appendl(
            buf,
            b"\"\"\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
        );
        return SUCCESS;
    }
    if php_zend_type_core::flags_any_set(options, PHP_JSON_NUMERIC_CHECK) {
        let mut d: ::core::ffi::c_double = 0.;
        let mut type_0: ::core::ffi::c_int = 0;
        let mut p: zend_long = 0;
        type_0 = is_numeric_string(s, len, &raw mut p, &raw mut d, 0 as ::core::ffi::c_int != 0)
            as ::core::ffi::c_int;
        if type_0 != 0 as ::core::ffi::c_int {
            if type_0 == IS_LONG {
                smart_str_append_long(buf, p);
                return SUCCESS;
            } else if type_0 == IS_DOUBLE && php_zend_type_core::value_is_nonzero(php_json_is_valid_double(d) as ::core::ffi::c_int)
            {
                php_json_encode_double(buf, d, options);
                return SUCCESS;
            }
        }
    }
    checkpoint = if php_zend_type_core::ptr_is_present((*buf).s.is_null()) {
        (*(*buf).s).len
    } else {
        0 as size_t
    };
    if (smart_str_falloc(
        buf,
        len.wrapping_add(2 as size_t),
        0 as ::core::ffi::c_int != 0,
        1 as ::core::ffi::c_int != 0,
    ) == -(1 as ::core::ffi::c_int) as size_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return FAILURE;
    }
    smart_str_appendc(buf, '"' as i32 as ::core::ffi::c_char);
    pos = 0 as size_t;
    loop {
        static mut charmap: [uint32_t; 8] = [
            0xffffffff as ::core::ffi::c_uint,
            0x500080c4 as ::core::ffi::c_int as uint32_t,
            0x10000000 as ::core::ffi::c_int as uint32_t,
            0 as ::core::ffi::c_int as uint32_t,
            0xffffffff as ::core::ffi::c_uint,
            0xffffffff as ::core::ffi::c_uint,
            0xffffffff as ::core::ffi::c_uint,
            0xffffffff as ::core::ffi::c_uint,
        ];
        let mut us: ::core::ffi::c_uint =
            *s.offset(pos as isize) as ::core::ffi::c_uchar as ::core::ffi::c_uint;
        if (charmap[(us as usize)
            .wrapping_div((::core::mem::size_of::<uint32_t>() as usize).wrapping_mul(8 as usize))
            as usize]
            >> (us as usize
                & (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul(8 as usize)
                    .wrapping_sub(1 as usize))
            & 1 as uint32_t
            == 0) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            pos = pos.wrapping_add(1);
            len = len.wrapping_sub(1);
            if php_zend_type_core::value_is_zero(len) {
                smart_str_appendl(buf, s, pos);
                break;
            }
        } else {
            if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
                != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                (*(*buf).s).len = checkpoint;
                return FAILURE;
            }
            if php_zend_type_core::value_is_nonzero(pos) {
                smart_str_appendl(buf, s, pos);
                s = s.offset(pos as isize);
                pos = 0 as size_t;
            }
            us = *s.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
                as ::core::ffi::c_uint;
            if (us >= 0x80 as ::core::ffi::c_uint) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                let mut status: zend_result = SUCCESS;
                us = php_next_utf8_char(
                    s as *mut ::core::ffi::c_uchar,
                    len,
                    &raw mut pos,
                    &raw mut status,
                );
                if (status as ::core::ffi::c_int != SUCCESS as ::core::ffi::c_int)
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    if !(php_zend_type_core::flags_any_set(options, PHP_JSON_INVALID_UTF8_IGNORE)) {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_INVALID_UTF8_SUBSTITUTE) {
                            if php_zend_type_core::flags_any_set(options, PHP_JSON_UNESCAPED_UNICODE) {
                                smart_str_appendl(
                                    buf,
                                    b"\xEF\xBF\xBD\0" as *const u8 as *const ::core::ffi::c_char,
                                    3 as size_t,
                                );
                            } else {
                                smart_str_appendl(
                                    buf,
                                    b"\\ufffd\0" as *const u8 as *const ::core::ffi::c_char,
                                    6 as size_t,
                                );
                            }
                        } else {
                            (*(*buf).s).len = checkpoint;
                            (*encoder).error_code = PHP_JSON_ERROR_UTF8;
                            if php_zend_type_core::flags_any_set(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
                                smart_str_appendl(
                                    buf,
                                    b"null\0" as *const u8 as *const ::core::ffi::c_char,
                                    4 as size_t,
                                );
                            }
                            return FAILURE;
                        }
                    }
                } else if php_zend_type_core::flags_any_set(options, PHP_JSON_UNESCAPED_UNICODE)
                    && (php_zend_type_core::flags_any_set(options, PHP_JSON_UNESCAPED_LINE_TERMINATORS)
                        || us < 0x2028 as ::core::ffi::c_uint
                        || us > 0x2029 as ::core::ffi::c_uint)
                {
                    smart_str_appendl(buf, s, pos);
                } else {
                    if us >= 0x10000 as ::core::ffi::c_int as ::core::ffi::c_uint {
                        let mut next_us: ::core::ffi::c_uint = 0;
                        us = us.wrapping_sub(0x10000 as ::core::ffi::c_int as ::core::ffi::c_uint);
                        next_us = (us & 0x3ff as ::core::ffi::c_uint
                            | 0xdc00 as ::core::ffi::c_uint)
                            as ::core::ffi::c_ushort
                            as ::core::ffi::c_uint;
                        us = (us >> 10 as ::core::ffi::c_int | 0xd800 as ::core::ffi::c_uint)
                            as ::core::ffi::c_ushort
                            as ::core::ffi::c_uint;
                        dst = smart_str_extend(buf, 6 as size_t);
                        *dst.offset(0 as ::core::ffi::c_int as isize) =
                            '\\' as i32 as ::core::ffi::c_char;
                        *dst.offset(1 as ::core::ffi::c_int as isize) =
                            'u' as i32 as ::core::ffi::c_char;
                        *dst.offset(2 as ::core::ffi::c_int as isize) =
                            digits[(us >> 12 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint)
                                as usize];
                        *dst.offset(3 as ::core::ffi::c_int as isize) = digits
                            [(us >> 8 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                        *dst.offset(4 as ::core::ffi::c_int as isize) = digits
                            [(us >> 4 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                        *dst.offset(5 as ::core::ffi::c_int as isize) =
                            digits[(us & 0xf as ::core::ffi::c_uint) as usize];
                        us = next_us;
                    }
                    dst = smart_str_extend(buf, 6 as size_t);
                    *dst.offset(0 as ::core::ffi::c_int as isize) =
                        '\\' as i32 as ::core::ffi::c_char;
                    *dst.offset(1 as ::core::ffi::c_int as isize) =
                        'u' as i32 as ::core::ffi::c_char;
                    *dst.offset(2 as ::core::ffi::c_int as isize) = digits
                        [(us >> 12 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                    *dst.offset(3 as ::core::ffi::c_int as isize) = digits
                        [(us >> 8 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                    *dst.offset(4 as ::core::ffi::c_int as isize) = digits
                        [(us >> 4 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                    *dst.offset(5 as ::core::ffi::c_int as isize) =
                        digits[(us & 0xf as ::core::ffi::c_uint) as usize];
                }
                s = s.offset(pos as isize);
                len = len.wrapping_sub(pos);
                pos = 0 as size_t;
            } else {
                s = s.offset(1);
                match us {
                    34 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_HEX_QUOT) {
                            smart_str_appendl(
                                buf,
                                b"\\u0022\0" as *const u8 as *const ::core::ffi::c_char,
                                6 as size_t,
                            );
                        } else {
                            smart_str_appendl(
                                buf,
                                b"\\\"\0" as *const u8 as *const ::core::ffi::c_char,
                                2 as size_t,
                            );
                        }
                    }
                    92 => {
                        smart_str_appendl(
                            buf,
                            b"\\\\\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    47 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_UNESCAPED_SLASHES) {
                            smart_str_appendc(buf, '/' as i32 as ::core::ffi::c_char);
                        } else {
                            smart_str_appendl(
                                buf,
                                b"\\/\0" as *const u8 as *const ::core::ffi::c_char,
                                2 as size_t,
                            );
                        }
                    }
                    8 => {
                        smart_str_appendl(
                            buf,
                            b"\\b\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    12 => {
                        smart_str_appendl(
                            buf,
                            b"\\f\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    10 => {
                        smart_str_appendl(
                            buf,
                            b"\\n\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    13 => {
                        smart_str_appendl(
                            buf,
                            b"\\r\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    9 => {
                        smart_str_appendl(
                            buf,
                            b"\\t\0" as *const u8 as *const ::core::ffi::c_char,
                            2 as size_t,
                        );
                    }
                    60 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_HEX_TAG) {
                            smart_str_appendl(
                                buf,
                                b"\\u003C\0" as *const u8 as *const ::core::ffi::c_char,
                                6 as size_t,
                            );
                        } else {
                            smart_str_appendc(buf, '<' as i32 as ::core::ffi::c_char);
                        }
                    }
                    62 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_HEX_TAG) {
                            smart_str_appendl(
                                buf,
                                b"\\u003E\0" as *const u8 as *const ::core::ffi::c_char,
                                6 as size_t,
                            );
                        } else {
                            smart_str_appendc(buf, '>' as i32 as ::core::ffi::c_char);
                        }
                    }
                    38 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_HEX_AMP) {
                            smart_str_appendl(
                                buf,
                                b"\\u0026\0" as *const u8 as *const ::core::ffi::c_char,
                                6 as size_t,
                            );
                        } else {
                            smart_str_appendc(buf, '&' as i32 as ::core::ffi::c_char);
                        }
                    }
                    39 => {
                        if php_zend_type_core::flags_any_set(options, PHP_JSON_HEX_APOS) {
                            smart_str_appendl(
                                buf,
                                b"\\u0027\0" as *const u8 as *const ::core::ffi::c_char,
                                6 as size_t,
                            );
                        } else {
                            smart_str_appendc(buf, '\'' as i32 as ::core::ffi::c_char);
                        }
                    }
                    _ => {
                        dst = smart_str_extend(buf, 6 as size_t);
                        *dst.offset(0 as ::core::ffi::c_int as isize) =
                            '\\' as i32 as ::core::ffi::c_char;
                        *dst.offset(1 as ::core::ffi::c_int as isize) =
                            'u' as i32 as ::core::ffi::c_char;
                        *dst.offset(2 as ::core::ffi::c_int as isize) =
                            '0' as i32 as ::core::ffi::c_char;
                        *dst.offset(3 as ::core::ffi::c_int as isize) =
                            '0' as i32 as ::core::ffi::c_char;
                        *dst.offset(4 as ::core::ffi::c_int as isize) = digits
                            [(us >> 4 as ::core::ffi::c_int & 0xf as ::core::ffi::c_uint) as usize];
                        *dst.offset(5 as ::core::ffi::c_int as isize) =
                            digits[(us & 0xf as ::core::ffi::c_uint) as usize];
                    }
                }
                len = len.wrapping_sub(1);
            }
        }
        if !(php_zend_type_core::value_is_nonzero(len)) {
            break;
        }
    }
    smart_str_appendc(buf, '"' as i32 as ::core::ffi::c_char);
    return SUCCESS;
}
unsafe extern "C" fn php_json_encode_serializable_object(
    mut buf: *mut smart_str,
    mut obj: *mut zend_object,
    mut options: ::core::ffi::c_int,
    mut encoder: *mut php_json_encoder,
) -> zend_result {
    let mut ce: *mut zend_class_entry = (*obj).ce as *mut zend_class_entry;
    let mut guard: *mut uint32_t = zend_get_recursion_guard(obj);
    let mut retval: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut return_code: zend_result = SUCCESS;
    if php_zend_type_core::flags_any_set(*guard, ZEND_GUARD_RECURSION_JSON as uint32_t) {
        (*encoder).error_code = PHP_JSON_ERROR_RECURSION;
        if php_zend_type_core::flags_any_set(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
            smart_str_appendl(
                buf,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            );
        }
        return FAILURE;
    }
    *guard |= ZEND_GUARD_RECURSION_JSON as uint32_t;
    let mut json_serialize_method: *mut zend_function = zend_hash_str_find_ptr(
        &raw mut (*ce).function_table,
        b"jsonserialize\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as size_t).wrapping_sub(1 as size_t),
    ) as *mut zend_function;
    zend_call_known_function(
        json_serialize_method,
        obj,
        ce,
        &raw mut retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<HashTable>(),
    );
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_UNDEF {
        if php_zend_type_core::flags_any_set(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
            smart_str_appendl(
                buf,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            );
        }
        *guard &= !ZEND_GUARD_RECURSION_JSON as uint32_t;
        return FAILURE;
    }
    if zval_get_type(&raw mut retval) as ::core::ffi::c_int == IS_OBJECT && retval.value.obj == obj
    {
        *guard &= !ZEND_GUARD_RECURSION_JSON as uint32_t;
        return_code = php_json_encode_array(buf, &raw mut retval, options, encoder);
    } else {
        return_code = php_json_encode_zval(buf, &raw mut retval, options, encoder);
        *guard &= !ZEND_GUARD_RECURSION_JSON as uint32_t;
    }
    zval_ptr_dtor(&raw mut retval);
    return return_code;
}
unsafe extern "C" fn php_json_encode_serializable_enum(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut options: ::core::ffi::c_int,
    mut encoder: *mut php_json_encoder,
) -> zend_result {
    let mut ce: *const zend_class_entry = (*(*val).value.obj).ce;
    if (*ce).enum_backing_type == IS_UNDEF as uint32_t {
        (*encoder).error_code = PHP_JSON_ERROR_NON_BACKED_ENUM;
        smart_str_appendc(buf, '0' as i32 as ::core::ffi::c_char);
        return FAILURE;
    }
    let mut value_zv: *mut zval = zend_enum_fetch_case_value((*val).value.obj as *mut zend_object);
    return php_json_encode_zval(buf, value_zv, options, encoder);
}
#[no_mangle]
pub unsafe extern "C" fn php_json_encode_zval(
    mut buf: *mut smart_str,
    mut val: *mut zval,
    mut options: ::core::ffi::c_int,
    mut encoder: *mut php_json_encoder,
) -> zend_result {
    if (executor_globals.delayed_oom.state as ::core::ffi::c_uint
        != ZEND_OOM_STATE_NONE as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        return FAILURE;
    }
    let mut current_block_39: u64;
    loop {
        match zval_get_type(val) as ::core::ffi::c_int {
            IS_NULL => {
                smart_str_appendl(
                    buf,
                    b"null\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                );
                current_block_39 = 14832935472441733737;
                break;
            }
            IS_TRUE => {
                smart_str_appendl(
                    buf,
                    b"true\0" as *const u8 as *const ::core::ffi::c_char,
                    4 as size_t,
                );
                current_block_39 = 14832935472441733737;
                break;
            }
            IS_FALSE => {
                smart_str_appendl(
                    buf,
                    b"false\0" as *const u8 as *const ::core::ffi::c_char,
                    5 as size_t,
                );
                current_block_39 = 14832935472441733737;
                break;
            }
            IS_LONG => {
                smart_str_append_long(buf, (*val).value.lval);
                current_block_39 = 14832935472441733737;
                break;
            }
            IS_DOUBLE => {
                if php_json_is_valid_double((*val).value.dval) {
                    php_json_encode_double(buf, (*val).value.dval, options);
                } else {
                    (*encoder).error_code = PHP_JSON_ERROR_INF_OR_NAN;
                    smart_str_appendc(buf, '0' as i32 as ::core::ffi::c_char);
                }
                current_block_39 = 14832935472441733737;
                break;
            }
            IS_STRING => {
                return php_json_escape_string(
                    buf,
                    &raw mut (*(*val).value.str_0).val as *mut ::core::ffi::c_char,
                    (*(*val).value.str_0).len,
                    options,
                    encoder,
                );
            }
            IS_OBJECT => {
                if instanceof_function((*(*val).value.obj).ce, php_json_serializable_ce) {
                    return php_json_encode_serializable_object(
                        buf,
                        (*val).value.obj as *mut zend_object,
                        options,
                        encoder,
                    );
                }
                if php_zend_type_core::flags_any_set((*(*(*val).value.obj).ce).ce_flags, ZEND_ACC_ENUM as uint32_t) {
                    return php_json_encode_serializable_enum(buf, val, options, encoder);
                }
                current_block_39 = 15672220886585927578;
                break;
            }
            IS_ARRAY => {
                current_block_39 = 15672220886585927578;
                break;
            }
            IS_REFERENCE => {
                val = &raw mut (*(*val).value.ref_0).val as *mut zval;
            }
            _ => {
                (*encoder).error_code = PHP_JSON_ERROR_UNSUPPORTED_TYPE;
                if php_zend_type_core::flags_any_set(options, PHP_JSON_PARTIAL_OUTPUT_ON_ERROR) {
                    smart_str_appendl(
                        buf,
                        b"null\0" as *const u8 as *const ::core::ffi::c_char,
                        4 as size_t,
                    );
                }
                return FAILURE;
            }
        }
    }
    match current_block_39 {
        14832935472441733737 => {}
        _ => {
            let mut zv: zval = _zval_struct {
                value: _zend_value { lval: 0 },
                u1: C2RustUnnamed_0 { type_info: 0 },
                u2: C2RustUnnamed { next: 0 },
            };
            let mut res: zend_result = SUCCESS;
            let mut _z1: *mut zval = &raw mut zv;
            let mut _z2: *const zval = val;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                zend_gc_addref(&raw mut (*_gc).gc);
            }
            res = php_json_encode_array(buf, &raw mut zv, options, encoder);
            zval_ptr_dtor_nogc(&raw mut zv);
            return res;
        }
    }
    return SUCCESS;
}
#[inline(always)]
unsafe extern "C" fn zend_enum_fetch_case_value(mut zobj: *mut zend_object) -> *mut zval {
    return (&raw mut (*zobj).properties_table as *mut zval).offset(1 as ::core::ffi::c_int as isize)
        as *mut zval;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DBL_MANT_DIG: ::core::ffi::c_int = __DBL_MANT_DIG__;
pub const DBL_MIN_EXP: ::core::ffi::c_int = __DBL_MIN_EXP__;
pub const __DBL_MANT_DIG__: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const __DBL_MIN_EXP__: ::core::ffi::c_int = -(1021 as ::core::ffi::c_int);
