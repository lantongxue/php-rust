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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_copy_ctor_func(zvalue: *mut zval);
    fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn _convert_to_string(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    fn zend_binary_strcasecmp(
        s1: *const ::core::ffi::c_char,
        len1: size_t,
        s2: *const ::core::ffi::c_char,
        len2: size_t,
    ) -> ::core::ffi::c_int;
    static mut executor_globals: zend_executor_globals;
    fn zend_optimizer_get_persistent_constant(
        name: *mut zend_string,
        result: *mut zval,
        copy: ::core::ffi::c_int,
    ) -> bool;
    fn zend_optimizer_collect_constant(
        ctx: *mut zend_optimizer_ctx,
        name: *mut zval,
        value: *mut zval,
    );
    fn zend_optimizer_get_collected_constant(
        constants: *mut HashTable,
        name: *mut zval,
        value: *mut zval,
    ) -> bool;
    fn zend_optimizer_eval_binary_op(
        result: *mut zval,
        opcode: uint8_t,
        op1: *mut zval,
        op2: *mut zval,
    ) -> zend_result;
    fn zend_optimizer_eval_unary_op(
        result: *mut zval,
        opcode: uint8_t,
        op1: *mut zval,
    ) -> zend_result;
    fn zend_optimizer_eval_cast(result: *mut zval, type_0: uint32_t, op1: *mut zval)
        -> zend_result;
    fn zend_optimizer_eval_strlen(result: *mut zval, op1: *const zval) -> zend_result;
    fn zend_optimizer_eval_special_func_call(
        result: *mut zval,
        name: *mut zend_string,
        arg: *mut zend_string,
    ) -> zend_result;
    fn zend_optimizer_update_op1_const(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        val: *mut zval,
    ) -> bool;
    fn zend_optimizer_replace_by_const(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        type_0: uint8_t,
        var: uint32_t,
        val: *mut zval,
    ) -> bool;
    fn zend_fetch_class_const_info(
        script: *const zend_script,
        op_array: *const zend_op_array,
        opline: *const zend_op,
        is_prototype: *mut bool,
    ) -> *const zend_class_constant;
    fn zend_get_constant_str(name: *const ::core::ffi::c_char, name_len: size_t) -> *mut zval;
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
pub struct _zend_ast {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub lineno: uint32_t,
    pub child: [*mut zend_ast; 1],
}
pub type zend_ast = _zend_ast;
pub type zend_ast_attr = uint16_t;
pub type zend_ast_kind = uint16_t;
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
pub struct zend_get_gc_buffer {
    pub cur: *mut zval,
    pub end: *mut zval,
    pub start: *mut zval,
}
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub const ZEND_AST_PARAM: _zend_ast_kind = 1536;
pub const ZEND_AST_PROP_ELEM: _zend_ast_kind = 1027;
pub const ZEND_AST_ENUM_CASE: _zend_ast_kind = 1026;
pub const ZEND_AST_FOREACH: _zend_ast_kind = 1025;
pub const ZEND_AST_FOR: _zend_ast_kind = 1024;
pub const ZEND_AST_CONST_ENUM_INIT: _zend_ast_kind = 777;
pub const ZEND_AST_CLASS_CONST_GROUP: _zend_ast_kind = 776;
pub const ZEND_AST_CONST_ELEM: _zend_ast_kind = 775;
pub const ZEND_AST_PROP_GROUP: _zend_ast_kind = 774;
pub const ZEND_AST_CATCH: _zend_ast_kind = 773;
pub const ZEND_AST_TRY: _zend_ast_kind = 772;
pub const ZEND_AST_CONDITIONAL: _zend_ast_kind = 771;
pub const ZEND_AST_STATIC_CALL: _zend_ast_kind = 770;
pub const ZEND_AST_NULLSAFE_METHOD_CALL: _zend_ast_kind = 769;
pub const ZEND_AST_METHOD_CALL: _zend_ast_kind = 768;
pub const ZEND_AST_PIPE: _zend_ast_kind = 551;
pub const ZEND_AST_PARENT_PROPERTY_HOOK_CALL: _zend_ast_kind = 550;
pub const ZEND_AST_NAMED_ARG: _zend_ast_kind = 549;
pub const ZEND_AST_MATCH_ARM: _zend_ast_kind = 548;
pub const ZEND_AST_MATCH: _zend_ast_kind = 547;
pub const ZEND_AST_ATTRIBUTE: _zend_ast_kind = 546;
pub const ZEND_AST_GROUP_USE: _zend_ast_kind = 545;
pub const ZEND_AST_TRAIT_ALIAS: _zend_ast_kind = 544;
pub const ZEND_AST_USE_ELEM: _zend_ast_kind = 543;
pub const ZEND_AST_NAMESPACE: _zend_ast_kind = 542;
pub const ZEND_AST_METHOD_REFERENCE: _zend_ast_kind = 541;
pub const ZEND_AST_TRAIT_PRECEDENCE: _zend_ast_kind = 540;
pub const ZEND_AST_USE_TRAIT: _zend_ast_kind = 539;
pub const ZEND_AST_DECLARE: _zend_ast_kind = 538;
pub const ZEND_AST_SWITCH_CASE: _zend_ast_kind = 537;
pub const ZEND_AST_SWITCH: _zend_ast_kind = 536;
pub const ZEND_AST_IF_ELEM: _zend_ast_kind = 535;
pub const ZEND_AST_DO_WHILE: _zend_ast_kind = 534;
pub const ZEND_AST_WHILE: _zend_ast_kind = 533;
pub const ZEND_AST_STATIC: _zend_ast_kind = 532;
pub const ZEND_AST_ASSIGN_COALESCE: _zend_ast_kind = 531;
pub const ZEND_AST_COALESCE: _zend_ast_kind = 530;
pub const ZEND_AST_YIELD: _zend_ast_kind = 529;
pub const ZEND_AST_INSTANCEOF: _zend_ast_kind = 528;
pub const ZEND_AST_NEW: _zend_ast_kind = 527;
pub const ZEND_AST_ARRAY_ELEM: _zend_ast_kind = 526;
pub const ZEND_AST_OR: _zend_ast_kind = 525;
pub const ZEND_AST_AND: _zend_ast_kind = 524;
pub const ZEND_AST_GREATER_EQUAL: _zend_ast_kind = 523;
pub const ZEND_AST_GREATER: _zend_ast_kind = 522;
pub const ZEND_AST_BINARY_OP: _zend_ast_kind = 521;
pub const ZEND_AST_ASSIGN_OP: _zend_ast_kind = 520;
pub const ZEND_AST_ASSIGN_REF: _zend_ast_kind = 519;
pub const ZEND_AST_ASSIGN: _zend_ast_kind = 518;
pub const ZEND_AST_CLASS_CONST: _zend_ast_kind = 517;
pub const ZEND_AST_CALL: _zend_ast_kind = 516;
pub const ZEND_AST_STATIC_PROP: _zend_ast_kind = 515;
pub const ZEND_AST_NULLSAFE_PROP: _zend_ast_kind = 514;
pub const ZEND_AST_PROP: _zend_ast_kind = 513;
pub const ZEND_AST_DIM: _zend_ast_kind = 512;
pub const ZEND_AST_PROPERTY_HOOK_SHORT_BODY: _zend_ast_kind = 287;
pub const ZEND_AST_CONTINUE: _zend_ast_kind = 286;
pub const ZEND_AST_BREAK: _zend_ast_kind = 285;
pub const ZEND_AST_GOTO: _zend_ast_kind = 284;
pub const ZEND_AST_THROW: _zend_ast_kind = 283;
pub const ZEND_AST_ECHO: _zend_ast_kind = 282;
pub const ZEND_AST_HALT_COMPILER: _zend_ast_kind = 281;
pub const ZEND_AST_REF: _zend_ast_kind = 280;
pub const ZEND_AST_LABEL: _zend_ast_kind = 279;
pub const ZEND_AST_RETURN: _zend_ast_kind = 278;
pub const ZEND_AST_UNSET: _zend_ast_kind = 277;
pub const ZEND_AST_GLOBAL: _zend_ast_kind = 276;
pub const ZEND_AST_CLASS_NAME: _zend_ast_kind = 275;
pub const ZEND_AST_YIELD_FROM: _zend_ast_kind = 274;
pub const ZEND_AST_POST_DEC: _zend_ast_kind = 273;
pub const ZEND_AST_POST_INC: _zend_ast_kind = 272;
pub const ZEND_AST_PRE_DEC: _zend_ast_kind = 271;
pub const ZEND_AST_PRE_INC: _zend_ast_kind = 270;
pub const ZEND_AST_UNARY_OP: _zend_ast_kind = 269;
pub const ZEND_AST_INCLUDE_OR_EVAL: _zend_ast_kind = 268;
pub const ZEND_AST_PRINT: _zend_ast_kind = 267;
pub const ZEND_AST_SHELL_EXEC: _zend_ast_kind = 266;
pub const ZEND_AST_SILENCE: _zend_ast_kind = 265;
pub const ZEND_AST_ISSET: _zend_ast_kind = 264;
pub const ZEND_AST_EMPTY: _zend_ast_kind = 263;
pub const ZEND_AST_CAST_VOID: _zend_ast_kind = 262;
pub const ZEND_AST_CAST: _zend_ast_kind = 261;
pub const ZEND_AST_UNARY_MINUS: _zend_ast_kind = 260;
pub const ZEND_AST_UNARY_PLUS: _zend_ast_kind = 259;
pub const ZEND_AST_UNPACK: _zend_ast_kind = 258;
pub const ZEND_AST_CONST: _zend_ast_kind = 257;
pub const ZEND_AST_VAR: _zend_ast_kind = 256;
pub const ZEND_AST_CALLABLE_CONVERT: _zend_ast_kind = 3;
pub const ZEND_AST_CONSTANT_CLASS: _zend_ast_kind = 2;
pub const ZEND_AST_TYPE: _zend_ast_kind = 1;
pub const ZEND_AST_MAGIC_CONST: _zend_ast_kind = 0;
pub const ZEND_AST_MODIFIER_LIST: _zend_ast_kind = 149;
pub const ZEND_AST_MATCH_ARM_LIST: _zend_ast_kind = 148;
pub const ZEND_AST_ATTRIBUTE_GROUP: _zend_ast_kind = 147;
pub const ZEND_AST_ATTRIBUTE_LIST: _zend_ast_kind = 146;
pub const ZEND_AST_TYPE_INTERSECTION: _zend_ast_kind = 145;
pub const ZEND_AST_TYPE_UNION: _zend_ast_kind = 144;
pub const ZEND_AST_USE: _zend_ast_kind = 143;
pub const ZEND_AST_TRAIT_ADAPTATIONS: _zend_ast_kind = 142;
pub const ZEND_AST_NAME_LIST: _zend_ast_kind = 141;
pub const ZEND_AST_CLASS_CONST_DECL: _zend_ast_kind = 140;
pub const ZEND_AST_CONST_DECL: _zend_ast_kind = 139;
pub const ZEND_AST_PROP_DECL: _zend_ast_kind = 138;
pub const ZEND_AST_CLOSURE_USES: _zend_ast_kind = 137;
pub const ZEND_AST_PARAM_LIST: _zend_ast_kind = 136;
pub const ZEND_AST_CATCH_LIST: _zend_ast_kind = 135;
pub const ZEND_AST_SWITCH_LIST: _zend_ast_kind = 134;
pub const ZEND_AST_IF: _zend_ast_kind = 133;
pub const ZEND_AST_STMT_LIST: _zend_ast_kind = 132;
pub const ZEND_AST_EXPR_LIST: _zend_ast_kind = 131;
pub const ZEND_AST_ENCAPS_LIST: _zend_ast_kind = 130;
pub const ZEND_AST_ARRAY: _zend_ast_kind = 129;
pub const ZEND_AST_ARG_LIST: _zend_ast_kind = 128;
pub const ZEND_AST_PROPERTY_HOOK: _zend_ast_kind = 73;
pub const ZEND_AST_ARROW_FUNC: _zend_ast_kind = 72;
pub const ZEND_AST_CLASS: _zend_ast_kind = 71;
pub const ZEND_AST_METHOD: _zend_ast_kind = 70;
pub const ZEND_AST_CLOSURE: _zend_ast_kind = 69;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_AST_ZNODE: _zend_ast_kind = 67;
pub const ZEND_AST_OP_ARRAY: _zend_ast_kind = 66;
pub const ZEND_AST_CONSTANT: _zend_ast_kind = 65;
pub const ZEND_AST_ZVAL: _zend_ast_kind = 64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ast_zval {
    pub kind: zend_ast_kind,
    pub attr: zend_ast_attr,
    pub val: zval,
}
pub type zend_ast_zval = _zend_ast_zval;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type zend_arena = _zend_arena;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_arena {
    pub ptr: *mut ::core::ffi::c_char,
    pub end: *mut ::core::ffi::c_char,
    pub prev: *mut zend_arena,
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
pub type zend_ini_entry = _zend_ini_entry;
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
pub struct _zend_script {
    pub filename: *mut zend_string,
    pub main_op_array: zend_op_array,
    pub function_table: HashTable,
    pub class_table: HashTable,
}
pub type zend_script = _zend_script;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_optimizer_ctx {
    pub arena: *mut zend_arena,
    pub script: *mut zend_script,
    pub constants: *mut HashTable,
    pub optimization_level: zend_long,
    pub debug_level: zend_long,
}
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const GC_TYPE_MASK: ::core::ffi::c_int = 0xf as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_type(mut gc_type_info: uint32_t) -> uint8_t {
    return (gc_type_info & GC_TYPE_MASK as uint32_t) as uint8_t;
}
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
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
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ast_get_constant_name(mut ast: *mut zend_ast) -> *mut zend_string {
    return (*(ast as *mut zend_ast_zval)).val.value.str_0 as *mut zend_string;
}
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1;
pub const ZEND_SUB: ::core::ffi::c_int = 2;
pub const ZEND_MUL: ::core::ffi::c_int = 3;
pub const ZEND_DIV: ::core::ffi::c_int = 4;
pub const ZEND_MOD: ::core::ffi::c_int = 5;
pub const ZEND_SL: ::core::ffi::c_int = 6;
pub const ZEND_SR: ::core::ffi::c_int = 7;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_BW_OR: ::core::ffi::c_int = 9;
pub const ZEND_BW_AND: ::core::ffi::c_int = 10;
pub const ZEND_BW_XOR: ::core::ffi::c_int = 11;
pub const ZEND_POW: ::core::ffi::c_int = 12;
pub const ZEND_BW_NOT: ::core::ffi::c_int = 13;
pub const ZEND_BOOL_NOT: ::core::ffi::c_int = 14;
pub const ZEND_BOOL_XOR: ::core::ffi::c_int = 15;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43 as ::core::ffi::c_int;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47 as ::core::ffi::c_int;
pub const ZEND_CASE: ::core::ffi::c_int = 48;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61 as ::core::ffi::c_int;
pub const ZEND_RETURN: ::core::ffi::c_int = 62;
pub const ZEND_SEND_VAL: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_CONSTANT: ::core::ffi::c_int = 99;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_THROW: ::core::ffi::c_int = 108;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111;
pub const ZEND_STRLEN: ::core::ffi::c_int = 121;
pub const ZEND_DEFINED: ::core::ffi::c_int = 122;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DECLARE_CONST: ::core::ffi::c_int = 143;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_SPACESHIP: ::core::ffi::c_int = 170;
pub const ZEND_FETCH_CLASS_CONSTANT: ::core::ffi::c_int = 181;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_VERIFY_NEVER_TYPE: ::core::ffi::c_int = 201;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
#[inline(always)]
unsafe extern "C" fn zend_string_equals_cstr(
    mut s1: *const zend_string,
    mut s2: *const ::core::ffi::c_char,
    mut s2_length: size_t,
) -> bool {
    return (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0;
}
#[inline(always)]
unsafe extern "C" fn zval_ptr_dtor_nogc(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut off_s: size_t = 0;
    if crate::zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if (crate::zend_type_core::value_is_zero(needle_len)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return p;
    }
    off_s = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (off_s < 1024 as size_t || needle_len < 9 as size_t) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let ne: ::core::ffi::c_char = *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if crate::zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        p.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        return ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        return zend_memnstr_ex(haystack, needle, needle_len, end);
    };
}
pub const ZEND_OPTIMIZER_PASS_15: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn replace_by_const_or_qm_assign(
    mut op_array: *mut zend_op_array,
    mut opline: *mut zend_op,
    mut result: *mut zval,
) {
    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
        zval_ptr_dtor_nogc(
            (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
        );
        (*(*op_array).literals.offset((*opline).op1.constant as isize))
            .u1
            .type_info = IS_NULL as uint32_t;
    }
    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
        zval_ptr_dtor_nogc(
            (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
        );
        (*(*op_array).literals.offset((*opline).op2.constant as isize))
            .u1
            .type_info = IS_NULL as uint32_t;
    }
    if zend_optimizer_replace_by_const(
        op_array,
        opline.offset(1 as ::core::ffi::c_int as isize),
        (*opline).result_type,
        (*opline).result.var,
        result,
    ) {
        (*opline).opcode = ZEND_NOP as uint8_t;
        (*opline).op1_type = IS_UNUSED as uint8_t;
        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).op2_type = IS_UNUSED as uint8_t;
        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*opline).result_type = IS_UNUSED as uint8_t;
        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
    } else {
        (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
        (*opline).extended_value = 0 as uint32_t;
        (*opline).op2_type = IS_UNUSED as uint8_t;
        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        zend_optimizer_update_op1_const(op_array, opline as *mut zend_op, result);
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_pass1(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut opline: *mut zend_op = (*op_array).opcodes as *mut zend_op;
    let mut end: *mut zend_op = opline.offset((*op_array).last as isize);
    let mut collect_constants: bool =
        if ZEND_OPTIMIZER_PASS_15 as zend_long & (*ctx).optimization_level != 0 {
            (op_array == &raw mut (*(*ctx).script).main_op_array) as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        } != 0;
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    while opline < end {
        let mut current_block_253: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_CONCAT | ZEND_FAST_CONCAT => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        != IS_STRING
                {
                    if (zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int)
                        < IS_ARRAY
                    {
                        if zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            != IS_STRING
                        {
                            _convert_to_string(
                                (*op_array).literals.offset((*opline).op1.constant as isize)
                                    as *mut zval,
                            );
                        }
                    }
                }
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        != IS_STRING
                {
                    if (zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int)
                        < IS_ARRAY
                    {
                        if zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            != IS_STRING
                        {
                            _convert_to_string(
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval,
                            );
                        }
                    }
                }
                current_block_253 = 6157373906115660700;
            }
            ZEND_ADD
            | ZEND_SUB
            | ZEND_MUL
            | ZEND_DIV
            | ZEND_POW
            | ZEND_MOD
            | ZEND_SL
            | ZEND_SR
            | ZEND_BW_OR
            | ZEND_BW_AND
            | ZEND_BW_XOR
            | ZEND_IS_EQUAL
            | ZEND_IS_NOT_EQUAL
            | ZEND_IS_SMALLER
            | ZEND_IS_SMALLER_OR_EQUAL
            | ZEND_IS_IDENTICAL
            | ZEND_IS_NOT_IDENTICAL
            | ZEND_BOOL_XOR
            | ZEND_SPACESHIP
            | ZEND_CASE
            | ZEND_CASE_STRICT => {
                current_block_253 = 6157373906115660700;
            }
            ZEND_ASSIGN_OP => {
                if (*opline).extended_value == ZEND_CONCAT as uint32_t
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        != IS_STRING
                {
                    if (zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int)
                        < IS_ARRAY
                    {
                        if zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            != IS_STRING
                        {
                            _convert_to_string(
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval,
                            );
                        }
                    }
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_CAST => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zend_optimizer_eval_cast(
                        &raw mut result,
                        (*opline).extended_value,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_BW_NOT | ZEND_BOOL_NOT => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zend_optimizer_eval_unary_op(
                        &raw mut result,
                        (*opline).opcode,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_FETCH_CONSTANT => {
                if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == IS_STRING
                    && zend_string_equals_cstr(
                        (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .str_0,
                        b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    ) as ::core::ffi::c_int
                        != 0
                {
                    let mut orig_execute_data: *mut zend_execute_data =
                        executor_globals.current_execute_data as *mut zend_execute_data;
                    let mut fake_execute_data: zend_execute_data = _zend_execute_data {
                        opline: ::core::ptr::null::<zend_op>(),
                        call: ::core::ptr::null_mut::<zend_execute_data>(),
                        return_value: ::core::ptr::null_mut::<zval>(),
                        func: ::core::ptr::null_mut::<zend_function>(),
                        This: _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        },
                        prev_execute_data: ::core::ptr::null_mut::<zend_execute_data>(),
                        symbol_table: ::core::ptr::null_mut::<zend_array>(),
                        run_time_cache: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
                        extra_named_params: ::core::ptr::null_mut::<zend_array>(),
                    };
                    let mut offset: *mut zval = ::core::ptr::null_mut::<zval>();
                    memset(
                        &raw mut fake_execute_data as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<zend_execute_data>() as size_t,
                    );
                    fake_execute_data.func = op_array as *mut zend_function;
                    executor_globals.current_execute_data =
                        &raw mut fake_execute_data as *mut _zend_execute_data;
                    offset = zend_get_constant_str(
                        b"__COMPILER_HALT_OFFSET__\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as size_t)
                            .wrapping_sub(1 as size_t),
                    );
                    if crate::zend_type_core::ptr_is_present(offset.is_null()) {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        replace_by_const_or_qm_assign(op_array, opline, offset);
                    }
                    executor_globals.current_execute_data =
                        orig_execute_data as *mut _zend_execute_data;
                } else if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == IS_STRING
                {
                    if !zend_optimizer_get_persistent_constant(
                        (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .str_0 as *mut zend_string,
                        &raw mut result,
                        1 as ::core::ffi::c_int,
                    ) {
                        if crate::zend_type_core::ptr_is_absent((*ctx).constants.is_null())
                            || !zend_optimizer_get_collected_constant(
                                (*ctx).constants,
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval,
                                &raw mut result,
                            )
                        {
                            current_block_253 = 15712984148872257586;
                        } else {
                            current_block_253 = 307447392441238883;
                        }
                    } else {
                        current_block_253 = 307447392441238883;
                    }
                    match current_block_253 {
                        15712984148872257586 => {}
                        _ => {
                            if !(zval_get_type(&raw mut result) as ::core::ffi::c_int
                                == IS_CONSTANT_AST)
                            {
                                replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                            }
                        }
                    }
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_FETCH_CLASS_CONSTANT => {
                let mut is_prototype: bool = false;
                let mut cc: *const zend_class_constant = zend_fetch_class_const_info(
                    (*ctx).script,
                    op_array,
                    opline,
                    &raw mut is_prototype,
                );
                if crate::zend_type_core::ptr_is_absent(cc.is_null()) || crate::zend_type_core::value_is_nonzero(is_prototype as ::core::ffi::c_int) {
                    current_block_253 = 15712984148872257586;
                } else {
                    let mut c: *const zval = &raw const (*cc).value;
                    if zval_get_type(c) as ::core::ffi::c_int == IS_CONSTANT_AST {
                        let mut ast: *mut zend_ast = ((*c).value.ast as *mut ::core::ffi::c_char)
                            .offset(::core::mem::size_of::<zend_ast_ref>() as usize as isize)
                            as *mut zend_ast;
                        if (*ast).kind as ::core::ffi::c_int
                            != ZEND_AST_CONSTANT as ::core::ffi::c_int
                            || !zend_optimizer_get_persistent_constant(
                                zend_ast_get_constant_name(ast) as *mut zend_string,
                                &raw mut result,
                                1 as ::core::ffi::c_int,
                            )
                            || zval_get_type(&raw mut result) as ::core::ffi::c_int
                                == IS_CONSTANT_AST
                        {
                            current_block_253 = 15712984148872257586;
                        } else {
                            current_block_253 = 10859911333150192671;
                        }
                    } else {
                        let mut _z1: *mut zval = &raw mut result;
                        let mut _z2: *const zval = c;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            if (zval_gc_flags((*_gc).gc.u.type_info)
                                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int)
                                    as uint32_t
                                == 0
                                || zval_gc_type((*_gc).gc.u.type_info) as ::core::ffi::c_int
                                    == 8 as ::core::ffi::c_int)
                                as ::core::ffi::c_int
                                as ::core::ffi::c_long
                                != 0
                            {
                                zend_gc_addref(&raw mut (*_gc).gc);
                            } else {
                                zval_copy_ctor_func(_z1 as *mut zval);
                            }
                        }
                        current_block_253 = 10859911333150192671;
                    }
                    match current_block_253 {
                        15712984148872257586 => {}
                        _ => {
                            replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                            current_block_253 = 15712984148872257586;
                        }
                    }
                }
            }
            ZEND_DO_ICALL => {
                let mut send1_opline: *mut zend_op =
                    opline.offset(-(1 as ::core::ffi::c_int as isize));
                let mut send2_opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
                let mut init_opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
                while (*send1_opline).opcode as ::core::ffi::c_int == ZEND_NOP {
                    send1_opline = send1_opline.offset(-1);
                }
                if (*send1_opline).opcode as ::core::ffi::c_int != ZEND_SEND_VAL
                    || (*send1_opline).op1_type as ::core::ffi::c_int != IS_CONST
                {
                    collect_constants = 0 as ::core::ffi::c_int != 0;
                } else {
                    if (*send1_opline).op2.num == 2 as uint32_t {
                        send2_opline = send1_opline;
                        send1_opline = send1_opline.offset(-1);
                        while (*send1_opline).opcode as ::core::ffi::c_int == ZEND_NOP {
                            send1_opline = send1_opline.offset(-1);
                        }
                        if (*send1_opline).opcode as ::core::ffi::c_int != ZEND_SEND_VAL
                            || (*send1_opline).op1_type as ::core::ffi::c_int != IS_CONST
                        {
                            collect_constants = 0 as ::core::ffi::c_int != 0;
                            current_block_253 = 15712984148872257586;
                        } else {
                            current_block_253 = 2220405792722996547;
                        }
                    } else {
                        current_block_253 = 2220405792722996547;
                    }
                    match current_block_253 {
                        15712984148872257586 => {}
                        _ => {
                            init_opline = send1_opline.offset(-(1 as ::core::ffi::c_int as isize));
                            while (*init_opline).opcode as ::core::ffi::c_int == ZEND_NOP {
                                init_opline = init_opline.offset(-1);
                            }
                            if (*init_opline).opcode as ::core::ffi::c_int != ZEND_INIT_FCALL
                                || (*init_opline).op2_type as ::core::ffi::c_int != IS_CONST
                                || zval_get_type(
                                    (*op_array)
                                        .literals
                                        .offset((*init_opline).op2.constant as isize)
                                        as *mut zval,
                                ) as ::core::ffi::c_int
                                    != IS_STRING
                            {
                                collect_constants = 0 as ::core::ffi::c_int != 0;
                            } else {
                                if (*(*(*op_array)
                                    .literals
                                    .offset((*init_opline).op2.constant as isize))
                                .value
                                .str_0)
                                    .len
                                    == (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                                        .wrapping_sub(1 as usize)
                                    && zend_binary_strcasecmp(
                                        &raw mut (*(*(*op_array)
                                            .literals
                                            .offset((*init_opline).op2.constant as isize))
                                        .value
                                        .str_0)
                                            .val
                                            as *mut ::core::ffi::c_char,
                                        (*(*(*op_array)
                                            .literals
                                            .offset((*init_opline).op2.constant as isize))
                                        .value
                                        .str_0)
                                            .len,
                                        b"define\0" as *const u8 as *const ::core::ffi::c_char,
                                        (::core::mem::size_of::<[::core::ffi::c_char; 7]>()
                                            as size_t)
                                            .wrapping_sub(1 as size_t),
                                    ) == 0
                                {
                                    if zval_get_type(
                                        (*op_array)
                                            .literals
                                            .offset((*send1_opline).op1.constant as isize)
                                            as *mut zval,
                                    ) as ::core::ffi::c_int
                                        == IS_STRING
                                        && crate::zend_type_core::ptr_is_present(send2_opline.is_null())
                                    {
                                        if collect_constants {
                                            zend_optimizer_collect_constant(
                                                ctx,
                                                (*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize)
                                                    as *mut zval,
                                                (*op_array)
                                                    .literals
                                                    .offset((*send2_opline).op1.constant as isize)
                                                    as *mut zval,
                                            );
                                        }
                                        if (*opline).result_type as ::core::ffi::c_int == IS_UNUSED
                                            && zend_memnstr(
                                                &raw mut (*(*(*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize))
                                                .value
                                                .str_0)
                                                    .val
                                                    as *mut ::core::ffi::c_char,
                                                b"::\0" as *const u8 as *const ::core::ffi::c_char,
                                                (::core::mem::size_of::<[::core::ffi::c_char; 3]>()
                                                    as size_t)
                                                    .wrapping_sub(1 as size_t),
                                                (&raw mut (*(*(*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize))
                                                .value
                                                .str_0)
                                                    .val
                                                    as *mut ::core::ffi::c_char)
                                                    .offset(
                                                        (*(*(*op_array).literals.offset(
                                                            (*send1_opline).op1.constant as isize,
                                                        ))
                                                        .value
                                                        .str_0)
                                                            .len
                                                            as isize,
                                                    ),
                                            )
                                            .is_null()
                                        {
                                            (*opline).opcode = ZEND_DECLARE_CONST as uint8_t;
                                            (*opline).op1_type = IS_CONST as uint8_t;
                                            (*opline).op2_type = IS_CONST as uint8_t;
                                            (*opline).result_type = IS_UNUSED as uint8_t;
                                            (*opline).op1.constant = (*send1_opline).op1.constant;
                                            (*opline).op2.constant = (*send2_opline).op1.constant;
                                            (*opline).result.num = 0 as uint32_t;
                                            zval_ptr_dtor_nogc(
                                                (*op_array)
                                                    .literals
                                                    .offset((*init_opline).op2.constant as isize)
                                                    as *mut zval,
                                            );
                                            (*(*op_array)
                                                .literals
                                                .offset((*init_opline).op2.constant as isize))
                                            .u1
                                            .type_info = IS_NULL as uint32_t;
                                            (*init_opline).opcode = ZEND_NOP as uint8_t;
                                            (*init_opline).op1_type = IS_UNUSED as uint8_t;
                                            (*init_opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*init_opline).op2_type = IS_UNUSED as uint8_t;
                                            (*init_opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*init_opline).result_type = IS_UNUSED as uint8_t;
                                            (*init_opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send1_opline).opcode = ZEND_NOP as uint8_t;
                                            (*send1_opline).op1_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send1_opline).op2_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send1_opline).result_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send2_opline).opcode = ZEND_NOP as uint8_t;
                                            (*send2_opline).op1_type = IS_UNUSED as uint8_t;
                                            (*send2_opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send2_opline).op2_type = IS_UNUSED as uint8_t;
                                            (*send2_opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send2_opline).result_type = IS_UNUSED as uint8_t;
                                            (*send2_opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                        }
                                        current_block_253 = 15712984148872257586;
                                    } else {
                                        current_block_253 = 15893259297948756593;
                                    }
                                } else {
                                    current_block_253 = 15893259297948756593;
                                }
                                match current_block_253 {
                                    15712984148872257586 => {}
                                    _ => {
                                        if crate::zend_type_core::ptr_is_absent(send2_opline.is_null())
                                            && zval_get_type(
                                                (*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize)
                                                    as *mut zval,
                                            )
                                                as ::core::ffi::c_int
                                                == IS_STRING
                                            && zend_optimizer_eval_special_func_call(
                                                &raw mut result,
                                                (*(*op_array)
                                                    .literals
                                                    .offset((*init_opline).op2.constant as isize))
                                                .value
                                                .str_0
                                                    as *mut zend_string,
                                                (*(*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize))
                                                .value
                                                .str_0
                                                    as *mut zend_string,
                                            )
                                                as ::core::ffi::c_int
                                                == SUCCESS as ::core::ffi::c_int
                                        {
                                            zval_ptr_dtor_nogc(
                                                (*op_array)
                                                    .literals
                                                    .offset((*init_opline).op2.constant as isize)
                                                    as *mut zval,
                                            );
                                            (*(*op_array)
                                                .literals
                                                .offset((*init_opline).op2.constant as isize))
                                            .u1
                                            .type_info = IS_NULL as uint32_t;
                                            (*init_opline).opcode = ZEND_NOP as uint8_t;
                                            (*init_opline).op1_type = IS_UNUSED as uint8_t;
                                            (*init_opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*init_opline).op2_type = IS_UNUSED as uint8_t;
                                            (*init_opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*init_opline).result_type = IS_UNUSED as uint8_t;
                                            (*init_opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            zval_ptr_dtor_nogc(
                                                (*op_array)
                                                    .literals
                                                    .offset((*send1_opline).op1.constant as isize)
                                                    as *mut zval,
                                            );
                                            (*(*op_array)
                                                .literals
                                                .offset((*send1_opline).op1.constant as isize))
                                            .u1
                                            .type_info = IS_NULL as uint32_t;
                                            (*send1_opline).opcode = ZEND_NOP as uint8_t;
                                            (*send1_opline).op1_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).op1.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send1_opline).op2_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).op2.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            (*send1_opline).result_type = IS_UNUSED as uint8_t;
                                            (*send1_opline).result.num =
                                                -(1 as ::core::ffi::c_int) as uint32_t;
                                            replace_by_const_or_qm_assign(
                                                op_array,
                                                opline,
                                                &raw mut result,
                                            );
                                        } else {
                                            collect_constants = 0 as ::core::ffi::c_int != 0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_STRLEN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zend_optimizer_eval_strlen(
                        &raw mut result,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_DEFINED => {
                if !zend_optimizer_get_persistent_constant(
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .value
                        .str_0 as *mut zend_string,
                    &raw mut result,
                    0 as ::core::ffi::c_int,
                ) {
                    current_block_253 = 15712984148872257586;
                } else {
                    result.u1.type_info = IS_TRUE as uint32_t;
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                    current_block_253 = 15712984148872257586;
                }
            }
            ZEND_DECLARE_CONST => {
                if crate::zend_type_core::value_is_nonzero(collect_constants as ::core::ffi::c_int)
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == IS_STRING
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        != IS_CONSTANT_AST
                {
                    zend_optimizer_collect_constant(
                        ctx,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval,
                    );
                }
                current_block_253 = 15712984148872257586;
            }
            ZEND_JMPZ_EX | ZEND_JMPNZ_EX => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    if zend_is_true(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) {
                        if (*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ_EX {
                            (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*opline).op1.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*opline).op1.constant as isize))
                                .u1
                                .type_info = IS_TRUE as uint32_t;
                            (*opline).op2.num = 0 as uint32_t;
                            current_block_253 = 15712984148872257586;
                        } else {
                            current_block_253 = 13733842304117558426;
                        }
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_JMPNZ_EX {
                        (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .u1
                            .type_info = IS_FALSE as uint32_t;
                        (*opline).op2.num = 0 as uint32_t;
                        current_block_253 = 15712984148872257586;
                    } else {
                        current_block_253 = 13733842304117558426;
                    }
                } else {
                    current_block_253 = 13733842304117558426;
                }
                match current_block_253 {
                    15712984148872257586 => {}
                    _ => {
                        collect_constants = 0 as ::core::ffi::c_int != 0;
                        current_block_253 = 15712984148872257586;
                    }
                }
            }
            ZEND_JMPZ | ZEND_JMPNZ => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    let mut should_jmp: bool =
                        zend_is_true((*op_array).literals.offset((*opline).op1.constant as isize)
                            as *mut zval);
                    if (*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ {
                        should_jmp = !should_jmp;
                    }
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    if should_jmp {
                        (*opline).opcode = ZEND_JMP as uint8_t;
                        (*opline).op1_type = (*opline).op2_type;
                        (*opline).op1 = (*opline).op2;
                        (*opline).op2.num = 0 as uint32_t;
                        current_block_253 = 7906414799753328446;
                    } else {
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        current_block_253 = 15712984148872257586;
                    }
                } else {
                    current_block_253 = 7906414799753328446;
                }
                match current_block_253 {
                    15712984148872257586 => {}
                    _ => {
                        collect_constants = 0 as ::core::ffi::c_int != 0;
                        current_block_253 = 15712984148872257586;
                    }
                }
            }
            ZEND_RETURN
            | ZEND_RETURN_BY_REF
            | ZEND_GENERATOR_RETURN
            | ZEND_THROW
            | ZEND_MATCH_ERROR
            | ZEND_CATCH
            | ZEND_FAST_CALL
            | ZEND_FAST_RET
            | ZEND_JMP
            | ZEND_FE_RESET_R
            | ZEND_FE_RESET_RW
            | ZEND_FE_FETCH_R
            | ZEND_FE_FETCH_RW
            | ZEND_JMP_SET
            | ZEND_COALESCE
            | ZEND_ASSERT_CHECK
            | ZEND_JMP_NULL
            | ZEND_VERIFY_NEVER_TYPE
            | ZEND_BIND_INIT_STATIC_OR_JMP
            | ZEND_JMP_FRAMELESS => {
                collect_constants = 0 as ::core::ffi::c_int != 0;
                current_block_253 = 15712984148872257586;
            }
            _ => {
                current_block_253 = 15712984148872257586;
            }
        }
        match current_block_253 {
            6157373906115660700 => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && zend_optimizer_eval_binary_op(
                        &raw mut result,
                        (*opline).opcode,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                {
                    replace_by_const_or_qm_assign(op_array, opline, &raw mut result);
                }
            }
            _ => {}
        }
        opline = opline.offset(1);
    }
}
