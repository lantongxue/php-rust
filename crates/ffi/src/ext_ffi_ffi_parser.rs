// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_unserialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_serialize_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _zend_ffi_type {
    _private: [u8; 0],
}
extern "C" {
    fn __sigsetjmp(
        __env: *mut __jmp_buf_tag,
        __savemask: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut ffi_globals: zend_ffi_globals;
    fn zend_ffi_cleanup_dcl(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_parser_error(msg: *const ::core::ffi::c_char, ...) -> !;
    fn zend_ffi_is_typedef_name(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> bool;
    fn zend_ffi_resolve_typedef(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_resolve_const(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        val: *mut zend_ffi_val,
    );
    fn zend_ffi_declare_tag(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        dcl: *mut zend_ffi_dcl,
        incomplete: bool,
    );
    fn zend_ffi_make_enum_type(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_add_enum_val(
        enum_dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        val: *const zend_ffi_val,
        min: *mut int64_t,
        max: *mut int64_t,
        last: *mut int64_t,
    );
    fn zend_ffi_make_struct_type(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_add_field(
        struct_dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        field_dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_add_anonymous_field(
        struct_dcl: *mut zend_ffi_dcl,
        field_dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_add_bit_field(
        struct_dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        field_dcl: *mut zend_ffi_dcl,
        bits: *const zend_ffi_val,
    );
    fn zend_ffi_adjust_struct_size(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_make_pointer_type(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_make_array_type(dcl: *mut zend_ffi_dcl, len: *const zend_ffi_val);
    fn zend_ffi_make_func_type(
        dcl: *mut zend_ffi_dcl,
        args: *mut HashTable,
        nested_dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_add_arg(
        args: *mut *mut HashTable,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        arg_dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_declare(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_add_attribute(
        dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    );
    fn zend_ffi_add_attribute_value(
        dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        n: ::core::ffi::c_int,
        val: *const zend_ffi_val,
    );
    fn zend_ffi_add_msvc_attribute_value(
        dcl: *mut zend_ffi_dcl,
        name: *const ::core::ffi::c_char,
        name_len: size_t,
        val: *const zend_ffi_val,
    );
    fn zend_ffi_set_abi(dcl: *mut zend_ffi_dcl, abi: uint16_t);
    fn zend_ffi_nested_declaration(
        dcl: *mut zend_ffi_dcl,
        nested_dcl: *mut zend_ffi_dcl,
    );
    fn zend_ffi_align_as_type(dcl: *mut zend_ffi_dcl, align_dcl: *mut zend_ffi_dcl);
    fn zend_ffi_align_as_val(dcl: *mut zend_ffi_dcl, align_val: *const zend_ffi_val);
    fn zend_ffi_validate_type_name(dcl: *mut zend_ffi_dcl);
    fn zend_ffi_expr_conditional(
        val: *mut zend_ffi_val,
        op2: *const zend_ffi_val,
        op3: *const zend_ffi_val,
    );
    fn zend_ffi_expr_bool_or(val: *mut zend_ffi_val, op2: *mut zend_ffi_val);
    fn zend_ffi_expr_bool_and(val: *mut zend_ffi_val, op2: *mut zend_ffi_val);
    fn zend_ffi_expr_bw_or(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_bw_xor(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_bw_and(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_equal(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_not_equal(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_less(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_greater(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_less_or_equal(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_is_greater_or_equal(
        val: *mut zend_ffi_val,
        op2: *const zend_ffi_val,
    );
    fn zend_ffi_expr_shift_left(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_shift_right(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_add(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_sub(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_mul(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_div(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_mod(val: *mut zend_ffi_val, op2: *const zend_ffi_val);
    fn zend_ffi_expr_cast(val: *mut zend_ffi_val, dcl: *mut zend_ffi_dcl);
    fn zend_ffi_expr_plus(val: *mut zend_ffi_val);
    fn zend_ffi_expr_neg(val: *mut zend_ffi_val);
    fn zend_ffi_expr_bw_not(val: *mut zend_ffi_val);
    fn zend_ffi_expr_bool_not(val: *mut zend_ffi_val);
    fn zend_ffi_expr_sizeof_val(val: *mut zend_ffi_val);
    fn zend_ffi_expr_sizeof_type(val: *mut zend_ffi_val, dcl: *mut zend_ffi_dcl);
    fn zend_ffi_expr_alignof_val(val: *mut zend_ffi_val);
    fn zend_ffi_expr_alignof_type(val: *mut zend_ffi_val, dcl: *mut zend_ffi_dcl);
    fn zend_ffi_val_number(
        val: *mut zend_ffi_val,
        base: ::core::ffi::c_int,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    );
    fn zend_ffi_val_float_number(
        val: *mut zend_ffi_val,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    );
    fn zend_ffi_val_string(
        val: *mut zend_ffi_val,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    );
    fn zend_ffi_val_character(
        val: *mut zend_ffi_val,
        str: *const ::core::ffi::c_char,
        str_len: size_t,
    );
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
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
pub type _zend_ffi_api_restriction = ::core::ffi::c_uint;
pub const ZEND_FFI_PRELOAD: _zend_ffi_api_restriction = 2;
pub const ZEND_FFI_ENABLED: _zend_ffi_api_restriction = 1;
pub const ZEND_FFI_DISABLED: _zend_ffi_api_restriction = 0;
pub type zend_ffi_api_restriction = _zend_ffi_api_restriction;
pub type zend_ffi_type = _zend_ffi_type;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ffi_globals {
    pub restriction: zend_ffi_api_restriction,
    pub is_cli: bool,
    pub types: HashTable,
    pub preload: *mut ::core::ffi::c_char,
    pub scopes: *mut HashTable,
    pub callbacks: *mut HashTable,
    pub weak_types: *mut HashTable,
    pub bailout: sigjmp_buf,
    pub buf: *const ::core::ffi::c_uchar,
    pub end: *const ::core::ffi::c_uchar,
    pub pos: *const ::core::ffi::c_uchar,
    pub text: *const ::core::ffi::c_uchar,
    pub line: ::core::ffi::c_int,
    pub symbols: *mut HashTable,
    pub tags: *mut HashTable,
    pub allow_vla: bool,
    pub attribute_parsing: bool,
    pub persistent: bool,
    pub parse_failed: bool,
    pub default_type_attr: uint32_t,
}
pub type zend_ffi_globals = _zend_ffi_globals;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ffi_dcl {
    pub flags: uint32_t,
    pub align: uint32_t,
    pub attr: uint16_t,
    pub abi: uint16_t,
    pub type_0: *mut zend_ffi_type,
}
pub type zend_ffi_dcl = _zend_ffi_dcl;
pub type _zend_ffi_val_kind = ::core::ffi::c_uint;
pub const ZEND_FFI_VAL_NAME: _zend_ffi_val_kind = 11;
pub const ZEND_FFI_VAL_STRING: _zend_ffi_val_kind = 10;
pub const ZEND_FFI_VAL_CHAR: _zend_ffi_val_kind = 9;
pub const ZEND_FFI_VAL_LONG_DOUBLE: _zend_ffi_val_kind = 8;
pub const ZEND_FFI_VAL_DOUBLE: _zend_ffi_val_kind = 7;
pub const ZEND_FFI_VAL_FLOAT: _zend_ffi_val_kind = 6;
pub const ZEND_FFI_VAL_UINT64: _zend_ffi_val_kind = 5;
pub const ZEND_FFI_VAL_UINT32: _zend_ffi_val_kind = 4;
pub const ZEND_FFI_VAL_INT64: _zend_ffi_val_kind = 3;
pub const ZEND_FFI_VAL_INT32: _zend_ffi_val_kind = 2;
pub const ZEND_FFI_VAL_ERROR: _zend_ffi_val_kind = 1;
pub const ZEND_FFI_VAL_EMPTY: _zend_ffi_val_kind = 0;
pub type zend_ffi_val_kind = _zend_ffi_val_kind;
pub type zend_ffi_double = crate::f128::f128;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ffi_val {
    pub kind: zend_ffi_val_kind,
    pub c2rust_unnamed: C2RustUnnamed_15,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_15 {
    pub u64_0: uint64_t,
    pub i64_0: int64_t,
    pub d: zend_ffi_double,
    pub ch: ::core::ffi::c_schar,
    pub c2rust_unnamed: C2RustUnnamed_16,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub str_0: *const ::core::ffi::c_char,
    pub len: size_t,
}
pub type zend_ffi_val = _zend_ffi_val;
pub const ZEND_FFI_DCL_VOID: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_CHAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_SHORT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_INT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_LONG_LONG: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 5 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_FLOAT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 6 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_DOUBLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 7 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_SIGNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 8 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_UNSIGNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_BOOL: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_COMPLEX: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 11 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_STRUCT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_UNION: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_ENUM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_TYPEDEF_NAME: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 15 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_TYPE_SPECIFIERS: ::core::ffi::c_int = ZEND_FFI_DCL_VOID
    | ZEND_FFI_DCL_CHAR | ZEND_FFI_DCL_SHORT | ZEND_FFI_DCL_INT | ZEND_FFI_DCL_LONG
    | ZEND_FFI_DCL_LONG_LONG | ZEND_FFI_DCL_FLOAT | ZEND_FFI_DCL_DOUBLE
    | ZEND_FFI_DCL_SIGNED | ZEND_FFI_DCL_UNSIGNED | ZEND_FFI_DCL_BOOL
    | ZEND_FFI_DCL_COMPLEX | ZEND_FFI_DCL_STRUCT | ZEND_FFI_DCL_UNION | ZEND_FFI_DCL_ENUM
    | ZEND_FFI_DCL_TYPEDEF_NAME;
pub const ZEND_FFI_DCL_TYPEDEF: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 16 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_EXTERN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 17 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_STATIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 18 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_AUTO: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 19 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_REGISTER: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 20 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_STORAGE_CLASS: ::core::ffi::c_int = ZEND_FFI_DCL_TYPEDEF
    | ZEND_FFI_DCL_EXTERN | ZEND_FFI_DCL_STATIC | ZEND_FFI_DCL_AUTO
    | ZEND_FFI_DCL_REGISTER;
pub const ZEND_FFI_DCL_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 21 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_RESTRICT: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 22 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_VOLATILE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 23 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_ATOMIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_INLINE: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 25 as ::core::ffi::c_int;
pub const ZEND_FFI_DCL_NO_RETURN: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 26 as ::core::ffi::c_int;
pub const ZEND_FFI_ABI_CDECL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_FFI_ABI_FASTCALL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_FFI_ABI_THISCALL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_FFI_ABI_STDCALL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_FFI_ABI_VECTORCALL: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const ZEND_FFI_ATTR_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_FFI_ATTR_VARIADIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const ZEND_FFI_ATTR_INCOMPLETE_ARRAY: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 3 as ::core::ffi::c_int;
pub const ZEND_FFI_ATTR_VLA: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_ffi_val_error(mut val: *mut zend_ffi_val) {
    (*val).kind = ZEND_FFI_VAL_ERROR;
}
pub const YY_EOF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const YY___EXTENSION__: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const YY___ASM__: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YY__LPAREN: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const YY__RPAREN: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const YY__COMMA: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const YY__SEMICOLON: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const YY_TYPEDEF: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const YY_EXTERN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const YY_STATIC: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const YY_AUTO: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const YY_REGISTER: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const YY_INLINE: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const YY___INLINE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const YY___INLINE__: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const YY__NORETURN: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const YY__ALIGNAS: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const YY_CONST: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const YY___CONST: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const YY___CONST__: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const YY_RESTRICT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const YY___RESTRICT: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
pub const YY___RESTRICT__: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const YY_VOLATILE: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
pub const YY___VOLATILE: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const YY___VOLATILE__: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const YY__ATOMIC: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const YY_VOID: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const YY_CHAR: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const YY_SHORT: ::core::ffi::c_int = 29 as ::core::ffi::c_int;
pub const YY_INT: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const YY_LONG: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const YY_FLOAT: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const YY_DOUBLE: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const YY_SIGNED: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const YY_UNSIGNED: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const YY__BOOL: ::core::ffi::c_int = 36 as ::core::ffi::c_int;
pub const YY__COMPLEX: ::core::ffi::c_int = 37 as ::core::ffi::c_int;
pub const YY_COMPLEX: ::core::ffi::c_int = 38 as ::core::ffi::c_int;
pub const YY___COMPLEX: ::core::ffi::c_int = 39 as ::core::ffi::c_int;
pub const YY___COMPLEX__: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const YY_STRUCT: ::core::ffi::c_int = 41 as ::core::ffi::c_int;
pub const YY_UNION: ::core::ffi::c_int = 42 as ::core::ffi::c_int;
pub const YY__LBRACE: ::core::ffi::c_int = 43 as ::core::ffi::c_int;
pub const YY__RBRACE: ::core::ffi::c_int = 44 as ::core::ffi::c_int;
pub const YY__COLON: ::core::ffi::c_int = 45 as ::core::ffi::c_int;
pub const YY_ENUM: ::core::ffi::c_int = 46 as ::core::ffi::c_int;
pub const YY__EQUAL: ::core::ffi::c_int = 47 as ::core::ffi::c_int;
pub const YY__STAR: ::core::ffi::c_int = 48 as ::core::ffi::c_int;
pub const YY__LBRACK: ::core::ffi::c_int = 49 as ::core::ffi::c_int;
pub const YY__RBRACK: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const YY__POINT_POINT_POINT: ::core::ffi::c_int = 51 as ::core::ffi::c_int;
pub const YY___ATTRIBUTE: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const YY___ATTRIBUTE__: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const YY___DECLSPEC: ::core::ffi::c_int = 54 as ::core::ffi::c_int;
pub const YY___CDECL: ::core::ffi::c_int = 55 as ::core::ffi::c_int;
pub const YY___STDCALL: ::core::ffi::c_int = 56 as ::core::ffi::c_int;
pub const YY___FASTCALL: ::core::ffi::c_int = 57 as ::core::ffi::c_int;
pub const YY___THISCALL: ::core::ffi::c_int = 58 as ::core::ffi::c_int;
pub const YY___VECTORCALL: ::core::ffi::c_int = 59 as ::core::ffi::c_int;
pub const YY__POINT: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const YY__QUERY: ::core::ffi::c_int = 61 as ::core::ffi::c_int;
pub const YY__BAR_BAR: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const YY__AND_AND: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const YY__BAR: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const YY__UPARROW: ::core::ffi::c_int = 65 as ::core::ffi::c_int;
pub const YY__AND: ::core::ffi::c_int = 66 as ::core::ffi::c_int;
pub const YY__EQUAL_EQUAL: ::core::ffi::c_int = 67 as ::core::ffi::c_int;
pub const YY__BANG_EQUAL: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const YY__LESS: ::core::ffi::c_int = 69 as ::core::ffi::c_int;
pub const YY__GREATER: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const YY__LESS_EQUAL: ::core::ffi::c_int = 71 as ::core::ffi::c_int;
pub const YY__GREATER_EQUAL: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const YY__LESS_LESS: ::core::ffi::c_int = 73 as ::core::ffi::c_int;
pub const YY__GREATER_GREATER: ::core::ffi::c_int = 74 as ::core::ffi::c_int;
pub const YY__PLUS: ::core::ffi::c_int = 75 as ::core::ffi::c_int;
pub const YY__MINUS: ::core::ffi::c_int = 76 as ::core::ffi::c_int;
pub const YY__SLASH: ::core::ffi::c_int = 77 as ::core::ffi::c_int;
pub const YY__PERCENT: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const YY__MINUS_GREATER: ::core::ffi::c_int = 79 as ::core::ffi::c_int;
pub const YY__PLUS_PLUS: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const YY__MINUS_MINUS: ::core::ffi::c_int = 81 as ::core::ffi::c_int;
pub const YY__TILDE: ::core::ffi::c_int = 82 as ::core::ffi::c_int;
pub const YY__BANG: ::core::ffi::c_int = 83 as ::core::ffi::c_int;
pub const YY_SIZEOF: ::core::ffi::c_int = 84 as ::core::ffi::c_int;
pub const YY__ALIGNOF: ::core::ffi::c_int = 85 as ::core::ffi::c_int;
pub const YY___ALIGNOF: ::core::ffi::c_int = 86 as ::core::ffi::c_int;
pub const YY___ALIGNOF__: ::core::ffi::c_int = 87 as ::core::ffi::c_int;
pub const YY___RESTICT: ::core::ffi::c_int = 88 as ::core::ffi::c_int;
pub const YY_ID: ::core::ffi::c_int = 89 as ::core::ffi::c_int;
pub const YY_OCTNUMBER: ::core::ffi::c_int = 90 as ::core::ffi::c_int;
pub const YY_DECNUMBER: ::core::ffi::c_int = 91 as ::core::ffi::c_int;
pub const YY_HEXNUMBER: ::core::ffi::c_int = 92 as ::core::ffi::c_int;
pub const YY_FLOATNUMBER: ::core::ffi::c_int = 93 as ::core::ffi::c_int;
pub const YY_STRING: ::core::ffi::c_int = 94 as ::core::ffi::c_int;
pub const YY_CHARACTER: ::core::ffi::c_int = 95 as ::core::ffi::c_int;
pub const YY_EOL: ::core::ffi::c_int = 96 as ::core::ffi::c_int;
pub const YY_WS: ::core::ffi::c_int = 97 as ::core::ffi::c_int;
pub const YY_ONE_LINE_COMMENT: ::core::ffi::c_int = 98 as ::core::ffi::c_int;
pub const YY_COMMENT: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
static mut sym_name: [*const ::core::ffi::c_char; 101] = [
    b"<EOF>\0" as *const u8 as *const ::core::ffi::c_char,
    b"__extension__\0" as *const u8 as *const ::core::ffi::c_char,
    b"__asm__\0" as *const u8 as *const ::core::ffi::c_char,
    b"(\0" as *const u8 as *const ::core::ffi::c_char,
    b")\0" as *const u8 as *const ::core::ffi::c_char,
    b",\0" as *const u8 as *const ::core::ffi::c_char,
    b";\0" as *const u8 as *const ::core::ffi::c_char,
    b"typedef\0" as *const u8 as *const ::core::ffi::c_char,
    b"extern\0" as *const u8 as *const ::core::ffi::c_char,
    b"static\0" as *const u8 as *const ::core::ffi::c_char,
    b"auto\0" as *const u8 as *const ::core::ffi::c_char,
    b"register\0" as *const u8 as *const ::core::ffi::c_char,
    b"inline\0" as *const u8 as *const ::core::ffi::c_char,
    b"__inline\0" as *const u8 as *const ::core::ffi::c_char,
    b"__inline__\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Noreturn\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Alignas\0" as *const u8 as *const ::core::ffi::c_char,
    b"const\0" as *const u8 as *const ::core::ffi::c_char,
    b"__const\0" as *const u8 as *const ::core::ffi::c_char,
    b"__const__\0" as *const u8 as *const ::core::ffi::c_char,
    b"restrict\0" as *const u8 as *const ::core::ffi::c_char,
    b"__restrict\0" as *const u8 as *const ::core::ffi::c_char,
    b"__restrict__\0" as *const u8 as *const ::core::ffi::c_char,
    b"volatile\0" as *const u8 as *const ::core::ffi::c_char,
    b"__volatile\0" as *const u8 as *const ::core::ffi::c_char,
    b"__volatile__\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Atomic\0" as *const u8 as *const ::core::ffi::c_char,
    b"void\0" as *const u8 as *const ::core::ffi::c_char,
    b"char\0" as *const u8 as *const ::core::ffi::c_char,
    b"short\0" as *const u8 as *const ::core::ffi::c_char,
    b"int\0" as *const u8 as *const ::core::ffi::c_char,
    b"long\0" as *const u8 as *const ::core::ffi::c_char,
    b"float\0" as *const u8 as *const ::core::ffi::c_char,
    b"double\0" as *const u8 as *const ::core::ffi::c_char,
    b"signed\0" as *const u8 as *const ::core::ffi::c_char,
    b"unsigned\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Bool\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Complex\0" as *const u8 as *const ::core::ffi::c_char,
    b"complex\0" as *const u8 as *const ::core::ffi::c_char,
    b"__complex\0" as *const u8 as *const ::core::ffi::c_char,
    b"__complex__\0" as *const u8 as *const ::core::ffi::c_char,
    b"struct\0" as *const u8 as *const ::core::ffi::c_char,
    b"union\0" as *const u8 as *const ::core::ffi::c_char,
    b"{\0" as *const u8 as *const ::core::ffi::c_char,
    b"}\0" as *const u8 as *const ::core::ffi::c_char,
    b":\0" as *const u8 as *const ::core::ffi::c_char,
    b"enum\0" as *const u8 as *const ::core::ffi::c_char,
    b"=\0" as *const u8 as *const ::core::ffi::c_char,
    b"*\0" as *const u8 as *const ::core::ffi::c_char,
    b"[\0" as *const u8 as *const ::core::ffi::c_char,
    b"]\0" as *const u8 as *const ::core::ffi::c_char,
    b"...\0" as *const u8 as *const ::core::ffi::c_char,
    b"__attribute\0" as *const u8 as *const ::core::ffi::c_char,
    b"__attribute__\0" as *const u8 as *const ::core::ffi::c_char,
    b"__declspec\0" as *const u8 as *const ::core::ffi::c_char,
    b"__cdecl\0" as *const u8 as *const ::core::ffi::c_char,
    b"__stdcall\0" as *const u8 as *const ::core::ffi::c_char,
    b"__fastcall\0" as *const u8 as *const ::core::ffi::c_char,
    b"__thiscall\0" as *const u8 as *const ::core::ffi::c_char,
    b"__vectorcall\0" as *const u8 as *const ::core::ffi::c_char,
    b".\0" as *const u8 as *const ::core::ffi::c_char,
    b"?\0" as *const u8 as *const ::core::ffi::c_char,
    b"||\0" as *const u8 as *const ::core::ffi::c_char,
    b"&&\0" as *const u8 as *const ::core::ffi::c_char,
    b"|\0" as *const u8 as *const ::core::ffi::c_char,
    b"^\0" as *const u8 as *const ::core::ffi::c_char,
    b"&\0" as *const u8 as *const ::core::ffi::c_char,
    b"==\0" as *const u8 as *const ::core::ffi::c_char,
    b"!=\0" as *const u8 as *const ::core::ffi::c_char,
    b"<\0" as *const u8 as *const ::core::ffi::c_char,
    b">\0" as *const u8 as *const ::core::ffi::c_char,
    b"<=\0" as *const u8 as *const ::core::ffi::c_char,
    b">=\0" as *const u8 as *const ::core::ffi::c_char,
    b"<<\0" as *const u8 as *const ::core::ffi::c_char,
    b">>\0" as *const u8 as *const ::core::ffi::c_char,
    b"+\0" as *const u8 as *const ::core::ffi::c_char,
    b"-\0" as *const u8 as *const ::core::ffi::c_char,
    b"/\0" as *const u8 as *const ::core::ffi::c_char,
    b"%\0" as *const u8 as *const ::core::ffi::c_char,
    b"->\0" as *const u8 as *const ::core::ffi::c_char,
    b"++\0" as *const u8 as *const ::core::ffi::c_char,
    b"--\0" as *const u8 as *const ::core::ffi::c_char,
    b"~\0" as *const u8 as *const ::core::ffi::c_char,
    b"!\0" as *const u8 as *const ::core::ffi::c_char,
    b"sizeof\0" as *const u8 as *const ::core::ffi::c_char,
    b"_Alignof\0" as *const u8 as *const ::core::ffi::c_char,
    b"__alignof\0" as *const u8 as *const ::core::ffi::c_char,
    b"__alignof__\0" as *const u8 as *const ::core::ffi::c_char,
    b"__restict\0" as *const u8 as *const ::core::ffi::c_char,
    b"<ID>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<OCTNUMBER>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<DECNUMBER>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<HEXNUMBER>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<FLOATNUMBER>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<STRING>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<CHARACTER>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<EOL>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<WS>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<ONE_LINE_COMMENT>\0" as *const u8 as *const ::core::ffi::c_char,
    b"<COMMENT>\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub unsafe extern "C" fn yy_escape(
    mut buf: *mut ::core::ffi::c_char,
    mut ch: ::core::ffi::c_uchar,
) -> size_t {
    match ch as ::core::ffi::c_int {
        92 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        39 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\'' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        34 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '"' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        7 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\u{7}' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        8 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\u{8}' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        27 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = 27 as ::core::ffi::c_char;
            return 2 as size_t;
        }
        12 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\u{c}' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        10 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\n' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        13 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\r' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        9 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\t' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        11 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = '\u{b}' as i32
                as ::core::ffi::c_char;
            return 2 as size_t;
        }
        63 => {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                as ::core::ffi::c_char;
            *buf.offset(1 as ::core::ffi::c_int as isize) = 0x3f as ::core::ffi::c_char;
            return 2 as size_t;
        }
        _ => {}
    }
    if (ch as ::core::ffi::c_int) < 32 as ::core::ffi::c_int
        || ch as ::core::ffi::c_int >= 127 as ::core::ffi::c_int
    {
        *buf.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
            as ::core::ffi::c_char;
        *buf.offset(1 as ::core::ffi::c_int as isize) = ('0' as i32
            + (ch as ::core::ffi::c_int >> 6 as ::core::ffi::c_int)
                % 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *buf.offset(2 as ::core::ffi::c_int as isize) = ('0' as i32
            + (ch as ::core::ffi::c_int >> 3 as ::core::ffi::c_int)
                % 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        *buf.offset(3 as ::core::ffi::c_int as isize) = ('0' as i32
            + ch as ::core::ffi::c_int % 8 as ::core::ffi::c_int) as ::core::ffi::c_char;
        return 4 as size_t;
    } else {
        *buf.offset(0 as ::core::ffi::c_int as isize) = ch as ::core::ffi::c_char;
        return 1 as size_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn yy_escape_char(
    mut buf: *mut ::core::ffi::c_char,
    mut ch: ::core::ffi::c_uchar,
) -> *const ::core::ffi::c_char {
    let mut len: size_t = yy_escape(buf, ch);
    *buf.offset(len as isize) = 0 as ::core::ffi::c_char;
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn yy_escape_string(
    mut buf: *mut ::core::ffi::c_char,
    mut size: size_t,
    mut str: *const ::core::ffi::c_uchar,
    mut n: size_t,
) -> *const ::core::ffi::c_char {
    let mut i: size_t = 0 as size_t;
    let mut pos: size_t = 0 as size_t;
    let mut len: size_t = 0;
    while i < n {
        if pos.wrapping_add(8 as size_t) > size {
            let fresh0 = pos;
            pos = pos.wrapping_add(1);
            *buf.offset(fresh0 as isize) = '.' as i32 as ::core::ffi::c_char;
            let fresh1 = pos;
            pos = pos.wrapping_add(1);
            *buf.offset(fresh1 as isize) = '.' as i32 as ::core::ffi::c_char;
            let fresh2 = pos;
            pos = pos.wrapping_add(1);
            *buf.offset(fresh2 as isize) = '.' as i32 as ::core::ffi::c_char;
            break;
        } else {
            len = yy_escape(buf.offset(pos as isize), *str.offset(i as isize));
            i = i.wrapping_add(1);
            pos = pos.wrapping_add(len);
        }
    }
    *buf.offset(pos as isize) = 0 as ::core::ffi::c_char;
    return buf;
}
unsafe extern "C" fn get_skip_sym() -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut buf: [::core::ffi::c_char; 64] = [0; 64];
    let mut ch: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut accept: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut accept_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut cpos: *const ::core::ffi::c_uchar = ffi_globals.pos;
    let mut cend: *const ::core::ffi::c_uchar = ffi_globals.end;
    '__yy_state_start: loop {
        ffi_globals.text = cpos;
        ch = *cpos as ::core::ffi::c_int;
        match ch {
            95 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                match ch {
                    95 => {
                        current_block = 5866581941865648217;
                        break;
                    }
                    78 => {
                        current_block = 1899304700511257135;
                        break;
                    }
                    65 => {
                        current_block = 17551683247156747039;
                        break;
                    }
                    66 => {
                        current_block = 15855663063064662304;
                        break;
                    }
                    67 => {
                        current_block = 4156342795121685895;
                        break;
                    }
                    _ => {
                        current_block = 16646352350526267078;
                        break;
                    }
                }
            }
            116 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'y' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 6955753519599442332;
                    break;
                }
            }
            101 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 'x' as i32 {
                    current_block = 14140861069861637531;
                    break;
                } else {
                    current_block = 10756600493854360864;
                    break;
                }
            }
            115 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 't' as i32 {
                    current_block = 17791601857771281332;
                    break;
                } else {
                    current_block = 7209139853806081718;
                    break;
                }
            }
            97 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'u' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 16907255145772468175;
                    break;
                }
            }
            114 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'e' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 14935586237616944036;
                    break;
                }
            }
            105 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'n' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 7792909578691485565;
                    break;
                }
            }
            40 => {
                cpos = cpos.offset(1);
                ret = YY__LPAREN;
                current_block = 13442532450017959393;
                break;
            }
            65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 77 | 78 | 79 | 80 | 81
            | 82 | 83 | 84 | 86 | 87 | 88 | 89 | 90 | 98 | 103 | 104 | 106 | 107 | 109
            | 110 | 111 | 112 | 113 | 119 | 120 | 121 | 122 => {
                current_block = 18160436822054611470;
                break;
            }
            76 | 85 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '"' as i32 {
                    current_block = 13302657175993872795;
                } else {
                    if !(ch == '\'' as i32) {
                        current_block = 16646352350526267078;
                        break;
                    }
                    current_block = 16114557797368817740;
                }
            }
            99 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 'h' as i32 {
                    current_block = 17717764135671659597;
                    break;
                } else {
                    current_block = 7504661478939481414;
                    break;
                }
            }
            100 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 7943534109044948052;
                    break;
                }
            }
            102 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'l' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 5807655230524383057;
                    break;
                }
            }
            108 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 17806356812449559122;
                    break;
                }
            }
            117 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 'n' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch == 'i' as i32 {
                        current_block = 10653053999995228228;
                        break;
                    } else {
                        current_block = 3846997171290157944;
                        break;
                    }
                } else if ch == '8' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != '"' as i32 {
                        current_block = 16646352350526267078;
                        break;
                    }
                    current_block = 13302657175993872795;
                } else if ch == '"' as i32 {
                    current_block = 13302657175993872795;
                } else {
                    if !(ch == '\'' as i32) {
                        current_block = 16646352350526267078;
                        break;
                    }
                    current_block = 16114557797368817740;
                }
            }
            118 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                    break;
                } else {
                    current_block = 7237866862515803946;
                    break;
                }
            }
            41 => {
                cpos = cpos.offset(1);
                ret = YY__RPAREN;
                current_block = 13442532450017959393;
                break;
            }
            91 => {
                cpos = cpos.offset(1);
                ret = YY__LBRACK;
                current_block = 13442532450017959393;
                break;
            }
            44 => {
                cpos = cpos.offset(1);
                ret = YY__COMMA;
                current_block = 13442532450017959393;
                break;
            }
            93 => {
                cpos = cpos.offset(1);
                ret = YY__RBRACK;
                current_block = 13442532450017959393;
                break;
            }
            46 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                accept = YY__POINT;
                accept_pos = ffi_globals.pos;
                if ch >= '0' as i32 && ch <= '9' as i32 {
                    current_block = 9058751897459963551;
                } else {
                    if ch == '.' as i32 {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch == '.' as i32 {
                            cpos = cpos.offset(1);
                            ret = YY__POINT_POINT_POINT;
                            current_block = 13442532450017959393;
                            break;
                        }
                    } else {
                        ret = YY__POINT;
                        current_block = 13442532450017959393;
                        break;
                    }
                    current_block = 5013499047718005009;
                }
            }
            45 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '>' as i32 {
                    current_block = 9487768868335515908;
                    break;
                } else {
                    current_block = 6888351596445774203;
                    break;
                }
            }
            43 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '+' as i32 {
                    current_block = 10313534597168061043;
                    break;
                } else {
                    current_block = 9538259255534317780;
                    break;
                }
            }
            48 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'X' as i32 && ch != 'x' as i32 {
                    loop {
                        accept = YY_OCTNUMBER;
                        accept_pos = ffi_globals.pos;
                        match ch {
                            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 => {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                            }
                            85 | 117 => {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'L' as i32 {
                                    current_block = 3817734336666806313;
                                    break '__yy_state_start;
                                } else {
                                    current_block = 9210552547800657377;
                                    break '__yy_state_start;
                                }
                            }
                            76 => {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                accept = YY_OCTNUMBER;
                                accept_pos = ffi_globals.pos;
                                if ch == 'L' as i32 {
                                    current_block = 441440222150737592;
                                    break;
                                } else {
                                    current_block = 6314952843983381816;
                                    break;
                                }
                            }
                            108 => {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                accept = YY_OCTNUMBER;
                                accept_pos = ffi_globals.pos;
                                if ch == 'l' as i32 {
                                    current_block = 441440222150737592;
                                    break;
                                } else {
                                    current_block = 5121597918372809672;
                                    break;
                                }
                            }
                            56 | 57 => {
                                current_block = 4429282444764426217;
                                break;
                            }
                            69 | 101 => {
                                current_block = 3226018812680573543;
                                break;
                            }
                            46 => {
                                current_block = 9058751897459963551;
                                break;
                            }
                            _ => {
                                ret = YY_OCTNUMBER;
                                current_block = 13442532450017959393;
                                break '__yy_state_start;
                            }
                        }
                    }
                    match current_block {
                        9058751897459963551 => {}
                        3226018812680573543 => {}
                        _ => {
                            match current_block {
                                6314952843983381816 => {
                                    if ch == 'U' as i32 || ch == 'u' as i32 {
                                        current_block = 14709824074335609518;
                                        break;
                                    } else {
                                        current_block = 8021855356809009207;
                                        break;
                                    }
                                }
                                441440222150737592 => {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch == 'U' as i32 || ch == 'u' as i32 {
                                        cpos = cpos.offset(1);
                                        ret = YY_OCTNUMBER;
                                        current_block = 13442532450017959393;
                                        break;
                                    } else {
                                        current_block = 5013499047718005009;
                                    }
                                }
                                5121597918372809672 => {
                                    if ch == 'U' as i32 || ch == 'u' as i32 {
                                        current_block = 2706432890476485060;
                                        break;
                                    } else {
                                        current_block = 13165680062672092245;
                                        break;
                                    }
                                }
                                _ => {
                                    loop {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if !(ch >= '0' as i32 && ch <= '9' as i32) {
                                            break;
                                        }
                                    }
                                    if ch == 'E' as i32 || ch == 'e' as i32 {
                                        current_block = 3226018812680573543;
                                    } else if ch == '.' as i32 {
                                        current_block = 9058751897459963551;
                                    } else {
                                        current_block = 5013499047718005009;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch >= '0' as i32 && ch <= '9' as i32
                        || ch >= 'A' as i32 && ch <= 'F' as i32
                        || ch >= 'a' as i32 && ch <= 'f' as i32
                    {
                        loop {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'U' as i32 || ch == 'u' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'L' as i32 {
                                    current_block = 15227405244161208941;
                                    break '__yy_state_start;
                                } else {
                                    current_block = 13713625651237312216;
                                    break '__yy_state_start;
                                }
                            } else if ch == 'L' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                accept = YY_HEXNUMBER;
                                accept_pos = ffi_globals.pos;
                                if ch == 'L' as i32 {
                                    current_block = 13110039385961575625;
                                    break;
                                } else {
                                    current_block = 626450183789945429;
                                    break;
                                }
                            } else if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                accept = YY_HEXNUMBER;
                                accept_pos = ffi_globals.pos;
                                if ch == 'U' as i32 || ch == 'u' as i32 {
                                    current_block = 8304823042312378449;
                                    break;
                                } else {
                                    current_block = 4187399310442979689;
                                    break;
                                }
                            } else {
                                if ch >= '0' as i32 && ch <= '9' as i32
                                    || ch >= 'A' as i32 && ch <= 'F' as i32
                                    || ch >= 'a' as i32 && ch <= 'f' as i32
                                {
                                    continue;
                                }
                                ret = YY_HEXNUMBER;
                                current_block = 13442532450017959393;
                                break '__yy_state_start;
                            }
                        }
                        match current_block {
                            8304823042312378449 => {
                                cpos = cpos.offset(1);
                                ret = YY_HEXNUMBER;
                                current_block = 13442532450017959393;
                                break;
                            }
                            4187399310442979689 => {
                                if !(ch == 'l' as i32) {
                                    ret = YY_HEXNUMBER;
                                    current_block = 13442532450017959393;
                                    break;
                                }
                            }
                            626450183789945429 => {
                                if ch == 'U' as i32 || ch == 'u' as i32 {
                                    current_block = 983367398653994775;
                                    break;
                                } else {
                                    current_block = 7340746241519287785;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch == 'U' as i32 || ch == 'u' as i32 {
                            cpos = cpos.offset(1);
                            ret = YY_HEXNUMBER;
                            current_block = 13442532450017959393;
                            break;
                        } else {
                            current_block = 5013499047718005009;
                        }
                    } else {
                        current_block = 5013499047718005009;
                    }
                }
            }
            49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                loop {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    accept = YY_DECNUMBER;
                    accept_pos = ffi_globals.pos;
                    match ch {
                        85 | 117 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'L' as i32 {
                                current_block = 5295300077713386114;
                                break '__yy_state_start;
                            } else {
                                current_block = 2891008225341125215;
                                break '__yy_state_start;
                            }
                        }
                        76 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            accept = YY_DECNUMBER;
                            accept_pos = ffi_globals.pos;
                            if ch == 'L' as i32 {
                                current_block = 499234538636009653;
                                break;
                            } else {
                                current_block = 12366097880291256458;
                                break;
                            }
                        }
                        108 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            accept = YY_DECNUMBER;
                            accept_pos = ffi_globals.pos;
                            if ch == 'U' as i32 || ch == 'u' as i32 {
                                current_block = 7398609934970550617;
                                break;
                            } else {
                                current_block = 11993789304052994442;
                                break;
                            }
                        }
                        69 | 101 => {
                            current_block = 3226018812680573543;
                            break;
                        }
                        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {}
                        46 => {
                            current_block = 9058751897459963551;
                            break;
                        }
                        _ => {
                            ret = YY_DECNUMBER;
                            current_block = 13442532450017959393;
                            break '__yy_state_start;
                        }
                    }
                }
                match current_block {
                    9058751897459963551 => {}
                    3226018812680573543 => {}
                    _ => {
                        match current_block {
                            11993789304052994442 => {
                                if !(ch == 'l' as i32) {
                                    ret = YY_DECNUMBER;
                                    current_block = 13442532450017959393;
                                    break;
                                }
                            }
                            7398609934970550617 => {
                                cpos = cpos.offset(1);
                                ret = YY_DECNUMBER;
                                current_block = 13442532450017959393;
                                break;
                            }
                            12366097880291256458 => {
                                if ch == 'U' as i32 || ch == 'u' as i32 {
                                    current_block = 11919729123286668413;
                                    break;
                                } else {
                                    current_block = 5182549051472977253;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch == 'U' as i32 || ch == 'u' as i32 {
                            cpos = cpos.offset(1);
                            ret = YY_DECNUMBER;
                            current_block = 13442532450017959393;
                            break;
                        } else {
                            current_block = 5013499047718005009;
                        }
                    }
                }
            }
            34 => {
                current_block = 13302657175993872795;
            }
            39 => {
                current_block = 16114557797368817740;
            }
            38 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '&' as i32 {
                    current_block = 2651481195052997496;
                    break;
                } else {
                    current_block = 16765645543215489601;
                    break;
                }
            }
            42 => {
                cpos = cpos.offset(1);
                ret = YY__STAR;
                current_block = 13442532450017959393;
                break;
            }
            126 => {
                cpos = cpos.offset(1);
                ret = YY__TILDE;
                current_block = 13442532450017959393;
                break;
            }
            33 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '=' as i32 {
                    current_block = 7885421652216951207;
                    break;
                } else {
                    current_block = 10393664800653117347;
                    break;
                }
            }
            47 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                accept = YY__SLASH;
                accept_pos = ffi_globals.pos;
                if ch == '*' as i32 {
                    '__yy_state_99: loop {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        loop {
                            if ch == '*' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != '/' as i32 {
                                    continue;
                                }
                                cpos = cpos.offset(1);
                                ret = YY_COMMENT;
                                current_block = 13442532450017959393;
                                break '__yy_state_start;
                            } else {
                                if !(cpos < cend && (ch <= ')' as i32 || ch >= '+' as i32))
                                {
                                    break '__yy_state_99;
                                }
                                if ch == '\n' as i32 {
                                    ffi_globals.line += 1;
                                }
                                break;
                            }
                        }
                    }
                    current_block = 5013499047718005009;
                } else if ch == '/' as i32 {
                    current_block = 17308703676964187832;
                } else {
                    ret = YY__SLASH;
                    current_block = 13442532450017959393;
                    break;
                }
            }
            37 => {
                cpos = cpos.offset(1);
                ret = YY__PERCENT;
                current_block = 13442532450017959393;
                break;
            }
            60 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '<' as i32 {
                    current_block = 2163759527568457503;
                    break;
                } else {
                    current_block = 13348943546354294820;
                    break;
                }
            }
            62 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '>' as i32 {
                    current_block = 14087405007684687806;
                    break;
                } else {
                    current_block = 2338729097139294896;
                    break;
                }
            }
            61 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '=' as i32 {
                    current_block = 9136364834649731412;
                    break;
                } else {
                    current_block = 11382172339942466780;
                    break;
                }
            }
            94 => {
                cpos = cpos.offset(1);
                ret = YY__UPARROW;
                current_block = 13442532450017959393;
                break;
            }
            124 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '|' as i32 {
                    current_block = 16886144582246600347;
                    break;
                } else {
                    current_block = 5383035001528798231;
                    break;
                }
            }
            63 => {
                cpos = cpos.offset(1);
                ret = YY__QUERY;
                current_block = 13442532450017959393;
                break;
            }
            58 => {
                cpos = cpos.offset(1);
                ret = YY__COLON;
                current_block = 13442532450017959393;
                break;
            }
            123 => {
                cpos = cpos.offset(1);
                ret = YY__LBRACE;
                current_block = 13442532450017959393;
                break;
            }
            59 => {
                cpos = cpos.offset(1);
                ret = YY__SEMICOLON;
                current_block = 13442532450017959393;
                break;
            }
            125 => {
                cpos = cpos.offset(1);
                ret = YY__RBRACE;
                current_block = 13442532450017959393;
                break;
            }
            13 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == '\n' as i32 {
                    current_block = 8500432430644993475;
                    break;
                } else {
                    current_block = 15038746191878124618;
                    break;
                }
            }
            10 => {
                ffi_globals.line += 1;
                cpos = cpos.offset(1);
                ret = YY_EOL;
                current_block = 13442532450017959393;
                break;
            }
            32 | 9 | 12 | 11 => {
                current_block = 14295297005274886007;
                break;
            }
            35 => {
                current_block = 17308703676964187832;
            }
            0 => {
                if ch == 0 as ::core::ffi::c_int && cpos < cend {
                    current_block = 5013499047718005009;
                } else {
                    cpos = cpos.offset(1);
                    ret = YY_EOF;
                    current_block = 13442532450017959393;
                    break;
                }
            }
            _ => {
                current_block = 5013499047718005009;
            }
        }
        loop {
            match current_block {
                3226018812680573543 => {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch == '+' as i32 || ch == '-' as i32 {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch >= '0' as i32 && ch <= '9' as i32 {
                            current_block = 15756417360739849457;
                            break '__yy_state_start;
                        } else {
                            current_block = 5013499047718005009;
                        }
                    } else if ch >= '0' as i32 && ch <= '9' as i32 {
                        current_block = 15756417360739849457;
                        break '__yy_state_start;
                    } else {
                        current_block = 5013499047718005009;
                    }
                }
                17308703676964187832 => {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch == '\r' as i32 {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch == '\n' as i32 {
                            current_block = 3801414657306456432;
                            break '__yy_state_start;
                        } else {
                            current_block = 16996088893412275307;
                            break '__yy_state_start;
                        }
                    } else if ch == '\n' as i32 {
                        ffi_globals.line += 1;
                        cpos = cpos.offset(1);
                        ret = YY_ONE_LINE_COMMENT;
                        current_block = 13442532450017959393;
                        break '__yy_state_start;
                    } else if cpos < cend
                        && (ch <= '\t' as i32 || ch == '\u{b}' as i32
                            || ch == '\u{c}' as i32 || ch >= '\u{e}' as i32)
                    {
                        current_block = 17308703676964187832;
                    } else {
                        current_block = 5013499047718005009;
                    }
                }
                16114557797368817740 => {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch == '\\' as i32 {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if !(cpos < cend) {
                            current_block = 5013499047718005009;
                            continue;
                        }
                        if ch == '\n' as i32 {
                            ffi_globals.line += 1;
                        }
                        current_block = 16114557797368817740;
                    } else if ch == '\'' as i32 {
                        cpos = cpos.offset(1);
                        ret = YY_CHARACTER;
                        current_block = 13442532450017959393;
                        break '__yy_state_start;
                    } else {
                        if !(cpos < cend
                            && (ch <= '&' as i32 || ch >= '(' as i32 && ch <= '[' as i32
                                || ch >= ']' as i32))
                        {
                            current_block = 5013499047718005009;
                            continue;
                        }
                        if ch == '\n' as i32 {
                            ffi_globals.line += 1;
                        }
                        current_block = 16114557797368817740;
                    }
                }
                13302657175993872795 => {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch == '\\' as i32 {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if !(cpos < cend) {
                            current_block = 5013499047718005009;
                            continue;
                        }
                        if ch == '\n' as i32 {
                            ffi_globals.line += 1;
                        }
                        current_block = 13302657175993872795;
                    } else if ch == '"' as i32 {
                        cpos = cpos.offset(1);
                        ret = YY_STRING;
                        current_block = 13442532450017959393;
                        break '__yy_state_start;
                    } else {
                        if !(cpos < cend
                            && (ch <= '!' as i32 || ch >= '#' as i32 && ch <= '[' as i32
                                || ch >= ']' as i32))
                        {
                            current_block = 5013499047718005009;
                            continue;
                        }
                        if ch == '\n' as i32 {
                            ffi_globals.line += 1;
                        }
                        current_block = 13302657175993872795;
                    }
                }
                5013499047718005009 => {
                    if accept >= 0 as ::core::ffi::c_int {
                        ffi_globals.pos = accept_pos;
                        return accept;
                    }
                    if cpos >= cend {
                        yy_error(
                            b"unexpected <EOF>\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else if cpos == ffi_globals.text {
                        yy_error_str(
                            b"unexpected character\0" as *const u8
                                as *const ::core::ffi::c_char,
                            yy_escape_char(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                ch as ::core::ffi::c_uchar,
                            ),
                        );
                    } else {
                        yy_error_str(
                            b"unexpected sequence\0" as *const u8
                                as *const ::core::ffi::c_char,
                            yy_escape_string(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 64]>()
                                    as size_t,
                                ffi_globals.text,
                                cpos
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    .offset_from(ffi_globals.text) as ::core::ffi::c_long
                                    as size_t,
                            ),
                        );
                    }
                    cpos = cpos.offset(1);
                    break;
                }
                _ => {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    accept = YY_FLOATNUMBER;
                    accept_pos = ffi_globals.pos;
                    if ch >= '0' as i32 && ch <= '9' as i32 {
                        current_block = 9058751897459963551;
                        continue;
                    }
                    if ch == 'F' as i32 || ch == 'L' as i32 || ch == 'f' as i32
                        || ch == 'l' as i32
                    {
                        cpos = cpos.offset(1);
                        ret = YY_FLOATNUMBER;
                        current_block = 13442532450017959393;
                        break '__yy_state_start;
                    } else {
                        if ch == 'E' as i32 || ch == 'e' as i32 {
                            current_block = 3226018812680573543;
                            continue;
                        }
                        ret = YY_FLOATNUMBER;
                        current_block = 13442532450017959393;
                        break '__yy_state_start;
                    }
                }
            }
        }
    }
    match current_block {
        5295300077713386114 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'L' as i32 {
                cpos = cpos.offset(1);
                ret = YY_DECNUMBER;
            } else {
                ret = YY_DECNUMBER;
            }
            current_block = 13442532450017959393;
        }
        2891008225341125215 => {
            if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ret = YY_DECNUMBER;
            } else {
                ret = YY_DECNUMBER;
            }
            current_block = 13442532450017959393;
        }
        9136364834649731412 => {
            cpos = cpos.offset(1);
            ret = YY__EQUAL_EQUAL;
            current_block = 13442532450017959393;
        }
        2338729097139294896 => {
            if ch == '=' as i32 {
                cpos = cpos.offset(1);
                ret = YY__GREATER_EQUAL;
            } else {
                ret = YY__GREATER;
            }
            current_block = 13442532450017959393;
        }
        14087405007684687806 => {
            cpos = cpos.offset(1);
            ret = YY__GREATER_GREATER;
            current_block = 13442532450017959393;
        }
        8500432430644993475 => {
            ffi_globals.line += 1;
            cpos = cpos.offset(1);
            ret = YY_EOL;
            current_block = 13442532450017959393;
        }
        3817734336666806313 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'L' as i32 {
                cpos = cpos.offset(1);
                ret = YY_OCTNUMBER;
            } else {
                ret = YY_OCTNUMBER;
            }
            current_block = 13442532450017959393;
        }
        13348943546354294820 => {
            if ch == '=' as i32 {
                cpos = cpos.offset(1);
                ret = YY__LESS_EQUAL;
            } else {
                ret = YY__LESS;
            }
            current_block = 13442532450017959393;
        }
        2163759527568457503 => {
            cpos = cpos.offset(1);
            ret = YY__LESS_LESS;
            current_block = 13442532450017959393;
        }
        11919729123286668413 => {
            cpos = cpos.offset(1);
            ret = YY_DECNUMBER;
            current_block = 13442532450017959393;
        }
        7885421652216951207 => {
            cpos = cpos.offset(1);
            ret = YY__BANG_EQUAL;
            current_block = 13442532450017959393;
        }
        9210552547800657377 => {
            if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ret = YY_OCTNUMBER;
            } else {
                ret = YY_OCTNUMBER;
            }
            current_block = 13442532450017959393;
        }
        14709824074335609518 => {
            cpos = cpos.offset(1);
            ret = YY_OCTNUMBER;
            current_block = 13442532450017959393;
        }
        2651481195052997496 => {
            cpos = cpos.offset(1);
            ret = YY__AND_AND;
            current_block = 13442532450017959393;
        }
        10313534597168061043 => {
            cpos = cpos.offset(1);
            ret = YY__PLUS_PLUS;
            current_block = 13442532450017959393;
        }
        2706432890476485060 => {
            cpos = cpos.offset(1);
            ret = YY_OCTNUMBER;
            current_block = 13442532450017959393;
        }
        6888351596445774203 => {
            if ch == '-' as i32 {
                cpos = cpos.offset(1);
                ret = YY__MINUS_MINUS;
            } else {
                ret = YY__MINUS;
            }
            current_block = 13442532450017959393;
        }
        9487768868335515908 => {
            cpos = cpos.offset(1);
            ret = YY__MINUS_GREATER;
            current_block = 13442532450017959393;
        }
        14295297005274886007 => {
            loop {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if !(ch == '\t' as i32 || ch == '\u{b}' as i32 || ch == '\u{c}' as i32
                    || ch == ' ' as i32)
                {
                    break;
                }
            }
            ret = YY_WS;
            current_block = 13442532450017959393;
        }
        3801414657306456432 => {
            ffi_globals.line += 1;
            cpos = cpos.offset(1);
            ret = YY_ONE_LINE_COMMENT;
            current_block = 13442532450017959393;
        }
        15227405244161208941 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'L' as i32 {
                cpos = cpos.offset(1);
                ret = YY_HEXNUMBER;
            } else {
                ret = YY_HEXNUMBER;
            }
            current_block = 13442532450017959393;
        }
        7237866862515803946 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'i' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'd' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    ret = YY_VOID;
                    current_block = 5425569351190792889;
                }
            } else if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'a' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 't' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'i' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'l' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY_VOLATILE;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        3846997171290157944 => {
            if ch == 's' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'i' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'g' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'n' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY_UNSIGNED;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        10653053999995228228 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'o' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'n' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    ret = YY_UNION;
                    current_block = 5425569351190792889;
                }
            }
        }
        17806356812449559122 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'n' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'g' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    ret = YY_LONG;
                    current_block = 5425569351190792889;
                }
            }
        }
        5807655230524383057 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'o' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'a' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 't' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        ret = YY_FLOAT;
                        current_block = 5425569351190792889;
                    }
                }
            }
        }
        13713625651237312216 => {
            if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ret = YY_HEXNUMBER;
            } else {
                ret = YY_HEXNUMBER;
            }
            current_block = 13442532450017959393;
        }
        7943534109044948052 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'u' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'b' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'l' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'e' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_DOUBLE;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            }
        }
        7504661478939481414 => {
            if ch == 'o' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 'm' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'p' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'l' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'x' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY_COMPLEX;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                } else if ch == 'n' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 's' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 't' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_CONST;
                            current_block = 5425569351190792889;
                        }
                    }
                } else {
                    current_block = 16646352350526267078;
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        17717764135671659597 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'a' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'r' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    ret = YY_CHAR;
                    current_block = 5425569351190792889;
                }
            }
        }
        983367398653994775 => {
            cpos = cpos.offset(1);
            ret = YY_HEXNUMBER;
            current_block = 13442532450017959393;
        }
        7792909578691485565 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'i' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'n' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'e' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_INLINE;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            } else if ch == 't' as i32 {
                ret = YY_INT;
                current_block = 5425569351190792889;
            } else {
                current_block = 16646352350526267078;
            }
        }
        14935586237616944036 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'g' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'i' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 's' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 't' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'r' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY_REGISTER;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                }
            } else if ch == 's' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 't' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'r' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'i' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'c' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY_RESTRICT;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        16907255145772468175 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 't' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    ret = YY_AUTO;
                    current_block = 5425569351190792889;
                }
            }
        }
        15756417360739849457 => {
            loop {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if !(ch >= '0' as i32 && ch <= '9' as i32) {
                    break;
                }
            }
            if ch == 'F' as i32 || ch == 'L' as i32 || ch == 'f' as i32
                || ch == 'l' as i32
            {
                cpos = cpos.offset(1);
                ret = YY_FLOATNUMBER;
            } else {
                ret = YY_FLOATNUMBER;
            }
            current_block = 13442532450017959393;
        }
        7209139853806081718 => {
            if ch == 'h' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'r' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 't' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_SHORT;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            } else if ch == 'i' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch == 'g' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'n' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'e' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'd' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                ret = YY_SIGNED;
                                current_block = 5425569351190792889;
                            }
                        }
                    }
                } else if ch == 'z' as i32 {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'e' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'o' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'f' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                ret = YY_SIZEOF;
                                current_block = 5425569351190792889;
                            }
                        }
                    }
                } else {
                    current_block = 16646352350526267078;
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        17791601857771281332 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'a' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 't' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'i' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'c' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_STATIC;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            } else if ch == 'r' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'u' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'c' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 't' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_STRUCT;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        10756600493854360864 => {
            if ch == 'n' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'u' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'm' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        ret = YY_ENUM;
                        current_block = 5425569351190792889;
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        14140861069861637531 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 't' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'e' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'r' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'n' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            ret = YY_EXTERN;
                            current_block = 5425569351190792889;
                        }
                    }
                }
            }
        }
        6955753519599442332 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'p' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'e' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'd' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'e' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'f' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                ret = YY_TYPEDEF;
                                current_block = 5425569351190792889;
                            }
                        }
                    }
                }
            }
        }
        16886144582246600347 => {
            cpos = cpos.offset(1);
            ret = YY__BAR_BAR;
            current_block = 13442532450017959393;
        }
        4156342795121685895 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'o' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'm' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'p' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'l' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'x' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY__COMPLEX;
                                    current_block = 5425569351190792889;
                                }
                            }
                        }
                    }
                }
            }
        }
        15855663063064662304 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'o' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'l' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        ret = YY__BOOL;
                        current_block = 5425569351190792889;
                    }
                }
            }
        }
        17551683247156747039 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch == 'l' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'i' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'g' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'n' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'a' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY__ALIGNAS;
                                    current_block = 5425569351190792889;
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'f' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    ret = YY__ALIGNOF;
                                    current_block = 5425569351190792889;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
            } else if ch == 't' as i32 {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'o' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'm' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 'i' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'c' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                ret = YY__ATOMIC;
                                current_block = 5425569351190792889;
                            }
                        }
                    }
                }
            } else {
                current_block = 16646352350526267078;
            }
        }
        1899304700511257135 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            if ch != 'o' as i32 {
                current_block = 16646352350526267078;
            } else {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                if ch != 'r' as i32 {
                    current_block = 16646352350526267078;
                } else {
                    cpos = cpos.offset(1);
                    ch = *cpos as ::core::ffi::c_int;
                    if ch != 'e' as i32 {
                        current_block = 16646352350526267078;
                    } else {
                        cpos = cpos.offset(1);
                        ch = *cpos as ::core::ffi::c_int;
                        if ch != 't' as i32 {
                            current_block = 16646352350526267078;
                        } else {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'u' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'r' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'n' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        ret = YY__NORETURN;
                                        current_block = 5425569351190792889;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        5866581941865648217 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            match ch {
                101 => {
                    current_block = 14618093090655702539;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                105 => {
                    current_block = 12151449097174377638;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                97 => {
                    current_block = 16563622126424768683;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                99 => {
                    current_block = 12597423642619020637;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                100 => {
                    current_block = 3626534622191868526;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                102 => {
                    current_block = 5859857441220356908;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                114 => {
                    current_block = 8707431512295757924;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                115 => {
                    current_block = 10637929110173348472;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                116 => {
                    current_block = 5315059177933270949;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                118 => {
                    current_block = 2218624108709121166;
                    match current_block {
                        14618093090655702539 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'x' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'e' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 's' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'i' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'o' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'n' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___EXTENSION__;
                                                                    current_block = 5425569351190792889;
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
                        5315059177933270949 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'h' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___THISCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        10637929110173348472 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 't' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'd' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'a' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'l' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___STDCALL;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        8707431512295757924 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch == 'i' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'c' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 't' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___RESTICT;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        } else if ch == 'r' as i32 {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___RESTRICT;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___RESTRICT__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            current_block = 16646352350526267078;
                                        }
                                    }
                                }
                            }
                        }
                        5859857441220356908 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'a' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 's' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'c' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'a' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'l' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___FASTCALL;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        3626534622191868526 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'e' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'l' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 's' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'p' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'e' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'c' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___DECLSPEC;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        12597423642619020637 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'd' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'e' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'c' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___CDECL;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch == 'm' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'p' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'l' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'x' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___COMPLEX;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___COMPLEX__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else if ch == 'n' as i32 {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 's' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != '_' as i32 {
                                                ret = YY___CONST;
                                                current_block = 10311100628705199296;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    ret = YY___CONST__;
                                                    current_block = 5425569351190792889;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 16646352350526267078;
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        16563622126424768683 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'l' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'i' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'g' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'o' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'f' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        ret = YY___ALIGNOF;
                                                        current_block = 10311100628705199296;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            ret = YY___ALIGNOF__;
                                                            current_block = 5425569351190792889;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 's' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'm' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != '_' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != '_' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            ret = YY___ASM__;
                                            current_block = 5425569351190792889;
                                        }
                                    }
                                }
                            } else if ch == 't' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 't' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'r' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'i' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'b' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'u' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 't' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'e' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                ret = YY___ATTRIBUTE;
                                                                current_block = 10311100628705199296;
                                                            } else {
                                                                cpos = cpos.offset(1);
                                                                ch = *cpos as ::core::ffi::c_int;
                                                                if ch != '_' as i32 {
                                                                    current_block = 16646352350526267078;
                                                                } else {
                                                                    ret = YY___ATTRIBUTE__;
                                                                    current_block = 5425569351190792889;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                        12151449097174377638 => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch != 'n' as i32 {
                                current_block = 16646352350526267078;
                            } else {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'i' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'n' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'e' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != '_' as i32 {
                                                    ret = YY___INLINE;
                                                    current_block = 10311100628705199296;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != '_' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        ret = YY___INLINE__;
                                                        current_block = 5425569351190792889;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            cpos = cpos.offset(1);
                            ch = *cpos as ::core::ffi::c_int;
                            if ch == 'e' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'c' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 't' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 'o' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'r' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'c' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'a' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != 'l' as i32 {
                                                            current_block = 16646352350526267078;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != 'l' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VECTORCALL;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if ch == 'o' as i32 {
                                cpos = cpos.offset(1);
                                ch = *cpos as ::core::ffi::c_int;
                                if ch != 'l' as i32 {
                                    current_block = 16646352350526267078;
                                } else {
                                    cpos = cpos.offset(1);
                                    ch = *cpos as ::core::ffi::c_int;
                                    if ch != 'a' as i32 {
                                        current_block = 16646352350526267078;
                                    } else {
                                        cpos = cpos.offset(1);
                                        ch = *cpos as ::core::ffi::c_int;
                                        if ch != 't' as i32 {
                                            current_block = 16646352350526267078;
                                        } else {
                                            cpos = cpos.offset(1);
                                            ch = *cpos as ::core::ffi::c_int;
                                            if ch != 'i' as i32 {
                                                current_block = 16646352350526267078;
                                            } else {
                                                cpos = cpos.offset(1);
                                                ch = *cpos as ::core::ffi::c_int;
                                                if ch != 'l' as i32 {
                                                    current_block = 16646352350526267078;
                                                } else {
                                                    cpos = cpos.offset(1);
                                                    ch = *cpos as ::core::ffi::c_int;
                                                    if ch != 'e' as i32 {
                                                        current_block = 16646352350526267078;
                                                    } else {
                                                        cpos = cpos.offset(1);
                                                        ch = *cpos as ::core::ffi::c_int;
                                                        if ch != '_' as i32 {
                                                            ret = YY___VOLATILE;
                                                            current_block = 10311100628705199296;
                                                        } else {
                                                            cpos = cpos.offset(1);
                                                            ch = *cpos as ::core::ffi::c_int;
                                                            if ch != '_' as i32 {
                                                                current_block = 16646352350526267078;
                                                            } else {
                                                                ret = YY___VOLATILE__;
                                                                current_block = 5425569351190792889;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                current_block = 16646352350526267078;
                            }
                        }
                    }
                }
                _ => {
                    current_block = 16646352350526267078;
                }
            }
        }
        13165680062672092245 => {
            ret = YY_OCTNUMBER;
            current_block = 13442532450017959393;
        }
        9538259255534317780 => {
            ret = YY__PLUS;
            current_block = 13442532450017959393;
        }
        16765645543215489601 => {
            ret = YY__AND;
            current_block = 13442532450017959393;
        }
        10393664800653117347 => {
            ret = YY__BANG;
            current_block = 13442532450017959393;
        }
        11382172339942466780 => {
            ret = YY__EQUAL;
            current_block = 13442532450017959393;
        }
        5383035001528798231 => {
            ret = YY__BAR;
            current_block = 13442532450017959393;
        }
        15038746191878124618 => {
            ret = YY_EOL;
            current_block = 13442532450017959393;
        }
        5182549051472977253 => {
            ret = YY_DECNUMBER;
            current_block = 13442532450017959393;
        }
        7340746241519287785 => {
            ret = YY_HEXNUMBER;
            current_block = 13442532450017959393;
        }
        16996088893412275307 => {
            ret = YY_ONE_LINE_COMMENT;
            current_block = 13442532450017959393;
        }
        8021855356809009207 => {
            ret = YY_OCTNUMBER;
            current_block = 13442532450017959393;
        }
        _ => {}
    }
    match current_block {
        5425569351190792889 => {
            cpos = cpos.offset(1);
            ch = *cpos as ::core::ffi::c_int;
            current_block = 10311100628705199296;
        }
        _ => {}
    }
    match current_block {
        10311100628705199296 => {
            if ch >= '0' as i32 && ch <= '9' as i32
                || ch >= 'A' as i32 && ch <= 'Z' as i32 || ch == '_' as i32
                || ch >= 'a' as i32 && ch <= 'z' as i32
            {
                current_block = 18160436822054611470;
            } else {
                current_block = 13442532450017959393;
            }
        }
        _ => {}
    }
    loop {
        match current_block {
            13442532450017959393 => {
                ffi_globals.pos = cpos;
                break;
            }
            18160436822054611470 => {
                cpos = cpos.offset(1);
                ch = *cpos as ::core::ffi::c_int;
                current_block = 16646352350526267078;
            }
            _ => {
                if ch >= '0' as i32 && ch <= '9' as i32
                    || ch >= 'A' as i32 && ch <= 'Z' as i32 || ch == '_' as i32
                    || ch >= 'a' as i32 && ch <= 'z' as i32
                {
                    current_block = 18160436822054611470;
                    continue;
                }
                ret = YY_ID;
                current_block = 13442532450017959393;
            }
        }
    }
    return ret;
}
unsafe extern "C" fn skip_EOL(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY_EOL {
        yy_error_sym(
            b"<EOL> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_skip_sym();
    return sym;
}
unsafe extern "C" fn skip_WS(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY_WS {
        yy_error_sym(
            b"<WS> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_skip_sym();
    return sym;
}
unsafe extern "C" fn skip_ONE_LINE_COMMENT(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if sym != YY_ONE_LINE_COMMENT {
        yy_error_sym(
            b"<ONE_LINE_COMMENT> expected, got\0" as *const u8
                as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_skip_sym();
    return sym;
}
unsafe extern "C" fn skip_COMMENT(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY_COMMENT {
        yy_error_sym(
            b"<COMMENT> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_skip_sym();
    return sym;
}
unsafe extern "C" fn get_sym() -> ::core::ffi::c_int {
    let mut sym: ::core::ffi::c_int = 0;
    sym = get_skip_sym();
    while sym == YY_EOL || sym == YY_WS || sym == YY_ONE_LINE_COMMENT
        || sym == YY_COMMENT
    {
        if sym == YY_EOL {
            sym = skip_EOL(sym);
        } else if sym == YY_WS {
            sym = skip_WS(sym);
        } else if sym == YY_ONE_LINE_COMMENT {
            sym = skip_ONE_LINE_COMMENT(sym);
        } else {
            sym = skip_COMMENT(sym);
        }
    }
    return sym;
}
unsafe extern "C" fn check_nested_declarator_start(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if sym != YY__LPAREN {
        return -(1 as ::core::ffi::c_int);
    }
    sym = get_sym();
    if sym == YY_ID
        && !zend_ffi_is_typedef_name(
            ffi_globals.text as *const ::core::ffi::c_char,
            ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long
                as size_t,
        )
    {
        sym = check_ID(sym);
        if sym == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        match sym {
            YY___ATTRIBUTE => {
                sym = get_sym();
            }
            YY___ATTRIBUTE__ => {
                sym = get_sym();
            }
            YY___DECLSPEC => {
                sym = get_sym();
            }
            YY__STAR => {
                sym = get_sym();
            }
            YY__LPAREN => {
                sym = get_sym();
            }
            YY__LBRACK => {
                sym = get_sym();
            }
            _ => return -(1 as ::core::ffi::c_int),
        }
    }
    return sym;
}
unsafe extern "C" fn check_type_name_start(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if sym == YY_ID
        && zend_ffi_is_typedef_name(
            ffi_globals.text as *const ::core::ffi::c_char,
            ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long
                as size_t,
        ) as ::core::ffi::c_int != 0
    {
        sym = check_ID(sym);
        if sym == -(1 as ::core::ffi::c_int) {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        match sym {
            YY_VOID => {
                sym = get_sym();
            }
            YY_CHAR => {
                sym = get_sym();
            }
            YY_SHORT => {
                sym = get_sym();
            }
            YY_INT => {
                sym = get_sym();
            }
            YY_LONG => {
                sym = get_sym();
            }
            YY_FLOAT => {
                sym = get_sym();
            }
            YY_DOUBLE => {
                sym = get_sym();
            }
            YY_SIGNED => {
                sym = get_sym();
            }
            YY_UNSIGNED => {
                sym = get_sym();
            }
            YY__BOOL => {
                sym = get_sym();
            }
            YY__COMPLEX => {
                sym = get_sym();
            }
            YY_COMPLEX => {
                sym = get_sym();
            }
            YY___COMPLEX => {
                sym = get_sym();
            }
            YY___COMPLEX__ => {
                sym = get_sym();
            }
            YY_STRUCT => {
                sym = get_sym();
            }
            YY_UNION => {
                sym = get_sym();
            }
            YY_ENUM => {
                sym = get_sym();
            }
            YY_CONST => {
                sym = get_sym();
            }
            YY___CONST => {
                sym = get_sym();
            }
            YY___CONST__ => {
                sym = get_sym();
            }
            YY_RESTRICT => {
                sym = get_sym();
            }
            YY___RESTICT => {
                sym = get_sym();
            }
            YY___RESTRICT__ => {
                sym = get_sym();
            }
            YY_VOLATILE => {
                sym = get_sym();
            }
            YY___VOLATILE => {
                sym = get_sym();
            }
            YY___VOLATILE__ => {
                sym = get_sym();
            }
            YY__ATOMIC => {
                sym = get_sym();
            }
            YY___ATTRIBUTE => {
                sym = get_sym();
            }
            YY___ATTRIBUTE__ => {
                sym = get_sym();
            }
            YY___DECLSPEC => {
                sym = get_sym();
            }
            _ => return -(1 as ::core::ffi::c_int),
        }
    }
    return sym;
}
unsafe extern "C" fn check_ID(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY_ID {
        return -(1 as ::core::ffi::c_int);
    }
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn synpred_1(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (check_type_name_start(sym) != -(1 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn synpred_2(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (check_nested_declarator_start(sym) != -(1 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn synpred_3(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (check_nested_declarator_start(sym) != -(1 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn _synpred_4(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY__LPAREN {
        return -(1 as ::core::ffi::c_int);
    }
    sym = get_sym();
    sym = check_type_name_start(sym);
    if sym == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    return sym;
}
unsafe extern "C" fn synpred_4(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (_synpred_4(sym) != -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn _synpred_5(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY__LPAREN {
        return -(1 as ::core::ffi::c_int);
    }
    sym = get_sym();
    sym = check_type_name_start(sym);
    if sym == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    return sym;
}
unsafe extern "C" fn synpred_5(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (_synpred_5(sym) != -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn _synpred_6(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if sym != YY__LPAREN {
        return -(1 as ::core::ffi::c_int);
    }
    sym = get_sym();
    sym = check_type_name_start(sym);
    if sym == -(1 as ::core::ffi::c_int) {
        return -(1 as ::core::ffi::c_int);
    }
    return sym;
}
unsafe extern "C" fn synpred_6(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    save_pos = ffi_globals.pos;
    save_text = ffi_globals.text;
    save_line = ffi_globals.line;
    ret = (_synpred_6(sym) != -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int;
    ffi_globals.pos = save_pos;
    ffi_globals.text = save_text;
    ffi_globals.line = save_line;
    return ret;
}
unsafe extern "C" fn parse_declarations(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    while ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(
        *b"\x82\xFF\xFF\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
    )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        let mut common_dcl: zend_ffi_dcl = _zend_ffi_dcl {
            flags: 0 as uint32_t,
            align: 0 as uint32_t,
            attr: 0 as uint16_t,
            abi: 0 as uint16_t,
            type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
        };
        if sym == YY___EXTENSION__ {
            sym = get_sym();
        }
        sym = parse_declaration_specifiers(sym, &raw mut common_dcl);
        if sym == YY__STAR || sym == YY_ID || sym == YY__LPAREN {
            let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let mut name_len: size_t = 0;
            let mut dcl: zend_ffi_dcl = _zend_ffi_dcl {
                flags: 0,
                align: 0,
                attr: 0,
                abi: 0,
                type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
            };
            dcl = common_dcl;
            sym = parse_declarator(sym, &raw mut dcl, &raw mut name, &raw mut name_len);
            if sym == YY___ASM__ {
                let mut asm_str: zend_ffi_val = _zend_ffi_val {
                    kind: ZEND_FFI_VAL_EMPTY,
                    c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
                };
                sym = get_sym();
                if sym != YY__LPAREN {
                    yy_error_sym(
                        b"'(' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                loop {
                    sym = parse_STRING(sym, &raw mut asm_str);
                    if !(sym == YY_STRING) {
                        break;
                    }
                }
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
            }
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_attributes(sym, &raw mut dcl);
            }
            if sym == YY__EQUAL {
                sym = parse_initializer(sym);
            }
            zend_ffi_declare(name, name_len, &raw mut dcl);
            while sym == YY__COMMA {
                sym = get_sym();
                dcl = common_dcl;
                sym = parse_declarator(
                    sym,
                    &raw mut dcl,
                    &raw mut name,
                    &raw mut name_len,
                );
                if ::core::mem::transmute::<
                    [u8; 14],
                    [::core::ffi::c_char; 14],
                >(
                    *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
                )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
                {
                    sym = parse_attributes(sym, &raw mut dcl);
                }
                if sym == YY__EQUAL {
                    sym = parse_initializer(sym);
                }
                zend_ffi_declare(name, name_len, &raw mut dcl);
            }
        } else if sym == YY__SEMICOLON {
            if common_dcl.flags
                & (ZEND_FFI_DCL_ENUM | ZEND_FFI_DCL_STRUCT | ZEND_FFI_DCL_UNION)
                    as uint32_t != 0
            {
                zend_ffi_cleanup_dcl(&raw mut common_dcl);
            }
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        if sym != YY__SEMICOLON {
            yy_error_sym(
                b"';' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
    }
    return sym;
}
unsafe extern "C" fn parse_declaration_specifiers(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    loop {
        match sym {
            YY_TYPEDEF => {
                if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_STORAGE_CLASS as uint32_t) {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_TYPEDEF as uint32_t;
            }
            YY_EXTERN => {
                if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_STORAGE_CLASS as uint32_t) {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_EXTERN as uint32_t;
            }
            YY_STATIC => {
                if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_STORAGE_CLASS as uint32_t) {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_STATIC as uint32_t;
            }
            YY_AUTO => {
                if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_STORAGE_CLASS as uint32_t) {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_AUTO as uint32_t;
            }
            YY_REGISTER => {
                if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_STORAGE_CLASS as uint32_t) {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_REGISTER as uint32_t;
            }
            YY_INLINE | YY___INLINE | YY___INLINE__ => {
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_INLINE as uint32_t;
            }
            YY__NORETURN => {
                sym = get_sym();
                (*dcl).flags |= ZEND_FFI_DCL_NO_RETURN as uint32_t;
            }
            YY__ALIGNAS => {
                sym = get_sym();
                if sym != YY__LPAREN {
                    yy_error_sym(
                        b"'(' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                if ::core::mem::transmute::<
                    [u8; 14],
                    [::core::ffi::c_char; 14],
                >(
                    *b"\x02\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
                )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
                    && synpred_1(sym) != 0
                {
                    let mut align_dcl: zend_ffi_dcl = _zend_ffi_dcl {
                        flags: 0 as uint32_t,
                        align: 0 as uint32_t,
                        attr: 0 as uint16_t,
                        abi: 0 as uint16_t,
                        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
                    };
                    sym = parse_type_name(sym, &raw mut align_dcl);
                    zend_ffi_align_as_type(dcl, &raw mut align_dcl);
                } else if ::core::mem::transmute::<
                    [u8; 14],
                    [::core::ffi::c_char; 14],
                >(
                    *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
                )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
                {
                    let mut align_val: zend_ffi_val = _zend_ffi_val {
                        kind: ZEND_FFI_VAL_EMPTY,
                        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
                    };
                    sym = parse_constant_expression(sym, &raw mut align_val);
                    zend_ffi_align_as_val(dcl, &raw mut align_val);
                } else {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
            }
            YY___ATTRIBUTE
            | YY___ATTRIBUTE__
            | YY___DECLSPEC
            | YY___CDECL
            | YY___STDCALL
            | YY___FASTCALL
            | YY___THISCALL
            | YY___VECTORCALL => {
                sym = parse_attributes(sym, dcl);
            }
            YY_CONST
            | YY___CONST
            | YY___CONST__
            | YY_RESTRICT
            | YY___RESTRICT
            | YY___RESTRICT__
            | YY_VOLATILE
            | YY___VOLATILE
            | YY___VOLATILE__
            | YY__ATOMIC => {
                sym = parse_type_qualifier(sym, dcl);
            }
            YY_VOID
            | YY_CHAR
            | YY_SHORT
            | YY_INT
            | YY_LONG
            | YY_FLOAT
            | YY_DOUBLE
            | YY_SIGNED
            | YY_UNSIGNED
            | YY__BOOL
            | YY__COMPLEX
            | YY_COMPLEX
            | YY___COMPLEX
            | YY___COMPLEX__
            | YY_STRUCT
            | YY_UNION
            | YY_ENUM
            | YY_ID => {
                sym = parse_type_specifier(sym, dcl);
            }
            _ => {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        }
        if !(::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\x80\xFF\xFF\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            && (sym != YY_ID
                || php_zend_type_core::flags_are_clear((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t)))
        {
            break;
        }
    }
    return sym;
}
unsafe extern "C" fn parse_specifier_qualifier_list(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    if sym == YY___EXTENSION__ {
        sym = get_sym();
    }
    loop {
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\xF8\xFFG\0\0\0\0\0\x02\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_type_specifier(sym, dcl);
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\x07\0\0\0\0\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_type_qualifier(sym, dcl);
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, dcl);
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        if !(::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            && (sym != YY_ID
                || zend_ffi_is_typedef_name(
                    ffi_globals.text as *const ::core::ffi::c_char,
                    ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long
                        as size_t,
                ) as ::core::ffi::c_int != 0
                || (*dcl).flags & ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t
                    == 0 as uint32_t))
        {
            break;
        }
    }
    return sym;
}
unsafe extern "C" fn parse_type_qualifier_list(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    loop {
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\x07\0\0\0\0\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_type_qualifier(sym, dcl);
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, dcl);
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        if !(::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\x07\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0)
        {
            break;
        }
    }
    return sym;
}
unsafe extern "C" fn parse_type_qualifier(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    if sym == YY_CONST || sym == YY___CONST || sym == YY___CONST__ {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_CONST as uint32_t;
        (*dcl).attr = ((*dcl).attr as ::core::ffi::c_int | ZEND_FFI_ATTR_CONST)
            as uint16_t;
    } else if sym == YY_RESTRICT || sym == YY___RESTRICT || sym == YY___RESTRICT__ {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_RESTRICT as uint32_t;
    } else if sym == YY_VOLATILE || sym == YY___VOLATILE || sym == YY___VOLATILE__ {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_VOLATILE as uint32_t;
    } else if sym == YY__ATOMIC {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_ATOMIC as uint32_t;
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_type_specifier(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    match sym {
        YY_VOID => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t) {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_VOID as uint32_t;
        }
        YY_CHAR => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_SIGNED | ZEND_FFI_DCL_UNSIGNED)) as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_CHAR as uint32_t;
        }
        YY_SHORT => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_SIGNED | ZEND_FFI_DCL_UNSIGNED | ZEND_FFI_DCL_INT))
                    as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_SHORT as uint32_t;
        }
        YY_INT => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_SIGNED | ZEND_FFI_DCL_UNSIGNED | ZEND_FFI_DCL_SHORT
                        | ZEND_FFI_DCL_LONG | ZEND_FFI_DCL_LONG_LONG)) as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_INT as uint32_t;
        }
        YY_LONG => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_LONG as uint32_t) {
                if (*dcl).flags
                    & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                        - (ZEND_FFI_DCL_LONG | ZEND_FFI_DCL_SIGNED
                            | ZEND_FFI_DCL_UNSIGNED | ZEND_FFI_DCL_INT)) as uint32_t != 0
                {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                (*dcl).flags |= ZEND_FFI_DCL_LONG_LONG as uint32_t;
            } else {
                if (*dcl).flags
                    & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                        - (ZEND_FFI_DCL_LONG | ZEND_FFI_DCL_SIGNED
                            | ZEND_FFI_DCL_UNSIGNED | ZEND_FFI_DCL_INT
                            | ZEND_FFI_DCL_DOUBLE | ZEND_FFI_DCL_COMPLEX)) as uint32_t
                    != 0
                {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                (*dcl).flags |= ZEND_FFI_DCL_LONG as uint32_t;
            }
            sym = get_sym();
        }
        YY_FLOAT => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - ((1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int))
                    as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_FLOAT as uint32_t;
        }
        YY_DOUBLE => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_LONG | ZEND_FFI_DCL_COMPLEX)) as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_DOUBLE as uint32_t;
        }
        YY_SIGNED => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_CHAR | ZEND_FFI_DCL_SHORT | ZEND_FFI_DCL_LONG
                        | ZEND_FFI_DCL_LONG_LONG | ZEND_FFI_DCL_INT)) as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_SIGNED as uint32_t;
        }
        YY_UNSIGNED => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_CHAR | ZEND_FFI_DCL_SHORT | ZEND_FFI_DCL_LONG
                        | ZEND_FFI_DCL_LONG_LONG | ZEND_FFI_DCL_INT)) as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_UNSIGNED as uint32_t;
        }
        YY__BOOL => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t) {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_BOOL as uint32_t;
        }
        YY__COMPLEX | YY_COMPLEX | YY___COMPLEX | YY___COMPLEX__ => {
            if (*dcl).flags
                & (ZEND_FFI_DCL_TYPE_SPECIFIERS
                    - (ZEND_FFI_DCL_FLOAT | ZEND_FFI_DCL_DOUBLE | ZEND_FFI_DCL_LONG))
                    as uint32_t != 0
            {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            (*dcl).flags |= ZEND_FFI_DCL_COMPLEX as uint32_t;
        }
        YY_STRUCT | YY_UNION => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t) {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = parse_struct_or_union_specifier(sym, dcl);
        }
        YY_ENUM => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t) {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = parse_enum_specifier(sym, dcl);
        }
        YY_ID => {
            if php_zend_type_core::flags_any_set((*dcl).flags, ZEND_FFI_DCL_TYPE_SPECIFIERS as uint32_t) {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = parse_ID(sym, &raw mut name, &raw mut name_len);
            (*dcl).flags |= ZEND_FFI_DCL_TYPEDEF_NAME as uint32_t;
            zend_ffi_resolve_typedef(name, name_len, dcl);
        }
        _ => {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
    }
    return sym;
}
unsafe extern "C" fn parse_struct_or_union_specifier(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    if sym == YY_STRUCT {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_STRUCT as uint32_t;
    } else if sym == YY_UNION {
        sym = get_sym();
        (*dcl).flags |= ZEND_FFI_DCL_UNION as uint32_t;
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    if ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(*b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0")[(sym >> 3 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        sym = parse_attributes(sym, dcl);
    }
    if sym == YY_ID {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut name_len: size_t = 0;
        sym = parse_ID(sym, &raw mut name, &raw mut name_len);
        zend_ffi_declare_tag(name, name_len, dcl, 1 as ::core::ffi::c_int != 0);
        if sym == YY__LBRACE {
            sym = parse_struct_contents(sym, dcl);
            zend_ffi_declare_tag(name, name_len, dcl, 0 as ::core::ffi::c_int != 0);
        }
    } else if sym == YY__LBRACE {
        zend_ffi_make_struct_type(dcl);
        sym = parse_struct_contents(sym, dcl);
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_struct_contents(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut sym2: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    let mut alt2: ::core::ffi::c_int = 0;
    if sym != YY__LBRACE {
        yy_error_sym(
            b"'{' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_sym();
    if ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(
        *b"\x02\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
    )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        sym = parse_struct_declaration(sym, dcl);
        loop {
            save_pos = ffi_globals.pos;
            save_text = ffi_globals.text;
            save_line = ffi_globals.line;
            alt2 = -(2 as ::core::ffi::c_int);
            sym2 = sym;
            if sym2 == YY__SEMICOLON {
                sym2 = get_sym();
                current_block = 5290605667564693645;
            } else if sym2 == YY__RBRACE {
                alt2 = 6 as ::core::ffi::c_int;
                current_block = 10254709284425548051;
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym2,
                );
                current_block = 5290605667564693645;
            }
            match current_block {
                5290605667564693645 => {
                    if ::core::mem::transmute::<
                        [u8; 14],
                        [::core::ffi::c_char; 14],
                    >(
                        *b"\x02\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
                    )[(sym2 >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << (sym2 & 0x7 as ::core::ffi::c_int)
                        != 0
                    {
                        alt2 = 3 as ::core::ffi::c_int;
                    } else if sym2 == YY__RBRACE {
                        alt2 = 5 as ::core::ffi::c_int;
                    } else {
                        yy_error_sym(
                            b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                            sym2,
                        );
                    }
                }
                _ => {}
            }
            ffi_globals.pos = save_pos;
            ffi_globals.text = save_text;
            ffi_globals.line = save_line;
            if alt2 != 3 as ::core::ffi::c_int {
                break;
            }
            sym = get_sym();
            sym = parse_struct_declaration(sym, dcl);
        }
        if alt2 == 5 as ::core::ffi::c_int {
            sym = get_sym();
        }
    }
    if sym != YY__RBRACE {
        yy_error_sym(
            b"'}' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_sym();
    if ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(*b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0")[(sym >> 3 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        sym = parse_attributes(sym, dcl);
    }
    zend_ffi_adjust_struct_size(dcl);
    return sym;
}
unsafe extern "C" fn parse_struct_declaration(
    mut sym: ::core::ffi::c_int,
    mut struct_dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut common_field_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    let mut base_field_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    sym = parse_specifier_qualifier_list(sym, &raw mut common_field_dcl);
    base_field_dcl = common_field_dcl;
    if sym == YY__SEMICOLON || sym == YY__RBRACE {
        zend_ffi_add_anonymous_field(struct_dcl, &raw mut common_field_dcl);
    } else if sym == YY__STAR || sym == YY_ID || sym == YY__LPAREN || sym == YY__COLON {
        sym = parse_struct_declarator(sym, struct_dcl, &raw mut common_field_dcl);
        while sym == YY__COMMA {
            sym = get_sym();
            let mut field_dcl: zend_ffi_dcl = base_field_dcl;
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_attributes(sym, &raw mut field_dcl);
            }
            sym = parse_struct_declarator(sym, struct_dcl, &raw mut field_dcl);
        }
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_struct_declarator(
    mut sym: ::core::ffi::c_int,
    mut struct_dcl: *mut zend_ffi_dcl,
    mut field_dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0 as size_t;
    let mut bits: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    if sym == YY__STAR || sym == YY_ID || sym == YY__LPAREN {
        sym = parse_declarator(sym, field_dcl, &raw mut name, &raw mut name_len);
        if sym == YY__COLON {
            sym = get_sym();
            sym = parse_constant_expression(sym, &raw mut bits);
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_attributes(sym, field_dcl);
            }
            zend_ffi_add_bit_field(struct_dcl, name, name_len, field_dcl, &raw mut bits);
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"`\0\0\0\0\x10\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_attributes(sym, field_dcl);
            }
            zend_ffi_add_field(struct_dcl, name, name_len, field_dcl);
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
    } else if sym == YY__COLON {
        sym = get_sym();
        sym = parse_constant_expression(sym, &raw mut bits);
        zend_ffi_add_bit_field(
            struct_dcl,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as size_t,
            field_dcl,
            &raw mut bits,
        );
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_enum_specifier(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    if sym != YY_ENUM {
        yy_error_sym(
            b"'enum' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_sym();
    (*dcl).flags |= ZEND_FFI_DCL_ENUM as uint32_t;
    if ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(*b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0")[(sym >> 3 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        sym = parse_attributes(sym, dcl);
    }
    if sym == YY_ID {
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut name_len: size_t = 0;
        sym = parse_ID(sym, &raw mut name, &raw mut name_len);
        if sym == YY__LBRACE {
            zend_ffi_declare_tag(name, name_len, dcl, 0 as ::core::ffi::c_int != 0);
            sym = get_sym();
            sym = parse_enumerator_list(sym, dcl);
            if sym != YY__RBRACE {
                yy_error_sym(
                    b"'}' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_attributes(sym, dcl);
            }
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\xF9\xFF\xFF\xFF\xFFw\xF3\x0F\0\0\0\x02\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            zend_ffi_declare_tag(name, name_len, dcl, 1 as ::core::ffi::c_int != 0);
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
    } else if sym == YY__LBRACE {
        sym = get_sym();
        zend_ffi_make_enum_type(dcl);
        sym = parse_enumerator_list(sym, dcl);
        if sym != YY__RBRACE {
            yy_error_sym(
                b"'}' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, dcl);
        }
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_enumerator_list(
    mut sym: ::core::ffi::c_int,
    mut enum_dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut sym2: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    let mut alt250: ::core::ffi::c_int = 0;
    let mut min: int64_t = 0 as int64_t;
    let mut max: int64_t = 0 as int64_t;
    let mut last: int64_t = -(1 as ::core::ffi::c_int) as int64_t;
    sym = parse_enumerator(sym, enum_dcl, &raw mut min, &raw mut max, &raw mut last);
    loop {
        save_pos = ffi_globals.pos;
        save_text = ffi_globals.text;
        save_line = ffi_globals.line;
        alt250 = -(2 as ::core::ffi::c_int);
        sym2 = sym;
        if sym2 == YY__COMMA {
            sym2 = get_sym();
            current_block = 10288459593286400013;
        } else if sym2 == YY__RBRACE {
            alt250 = -(1 as ::core::ffi::c_int);
            current_block = 4450039447889989278;
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym2,
            );
            current_block = 10288459593286400013;
        }
        match current_block {
            10288459593286400013 => {
                if sym2 == YY_ID {
                    alt250 = 251 as ::core::ffi::c_int;
                } else if sym2 == YY__RBRACE {
                    alt250 = 253 as ::core::ffi::c_int;
                } else {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym2,
                    );
                }
            }
            _ => {}
        }
        ffi_globals.pos = save_pos;
        ffi_globals.text = save_text;
        ffi_globals.line = save_line;
        if alt250 != 251 as ::core::ffi::c_int {
            break;
        }
        sym = get_sym();
        sym = parse_enumerator(sym, enum_dcl, &raw mut min, &raw mut max, &raw mut last);
    }
    if alt250 == 253 as ::core::ffi::c_int {
        sym = get_sym();
    }
    return sym;
}
unsafe extern "C" fn parse_enumerator(
    mut sym: ::core::ffi::c_int,
    mut enum_dcl: *mut zend_ffi_dcl,
    mut min: *mut int64_t,
    mut max: *mut int64_t,
    mut last: *mut int64_t,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut val: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_ID(sym, &raw mut name, &raw mut name_len);
    if sym == YY__EQUAL {
        sym = get_sym();
        sym = parse_constant_expression(sym, &raw mut val);
    }
    zend_ffi_add_enum_val(enum_dcl, name, name_len, &raw mut val, min, max, last);
    return sym;
}
unsafe extern "C" fn parse_declarator(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
    mut name: *mut *const ::core::ffi::c_char,
    mut name_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut nested_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: ZEND_FFI_DCL_CHAR as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    let mut nested: bool = 0 as ::core::ffi::c_int != 0;
    if sym == YY__STAR {
        sym = parse_pointer(sym, dcl);
    }
    if sym == YY_ID {
        sym = parse_ID(sym, name, name_len);
    } else if sym == YY__LPAREN {
        sym = get_sym();
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, &raw mut nested_dcl);
        }
        sym = parse_declarator(sym, &raw mut nested_dcl, name, name_len);
        if sym != YY__RPAREN {
            yy_error_sym(
                b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        nested = 1 as ::core::ffi::c_int != 0;
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    if sym == YY__LBRACK || sym == YY__LPAREN {
        sym = parse_array_or_function_declarators(sym, dcl, &raw mut nested_dcl);
    }
    if nested {
        zend_ffi_nested_declaration(dcl, &raw mut nested_dcl);
    }
    return sym;
}
unsafe extern "C" fn parse_abstract_declarator(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut nested_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: ZEND_FFI_DCL_CHAR as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    let mut nested: bool = 0 as ::core::ffi::c_int != 0;
    if sym == YY__STAR {
        sym = parse_pointer(sym, dcl);
    }
    if sym == YY__LPAREN && synpred_2(sym) != 0 {
        sym = get_sym();
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, &raw mut nested_dcl);
        }
        sym = parse_abstract_declarator(sym, &raw mut nested_dcl);
        if sym != YY__RPAREN {
            yy_error_sym(
                b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        nested = 1 as ::core::ffi::c_int != 0;
    }
    if sym == YY__LBRACK || sym == YY__LPAREN {
        sym = parse_array_or_function_declarators(sym, dcl, &raw mut nested_dcl);
    }
    if nested {
        zend_ffi_nested_declaration(dcl, &raw mut nested_dcl);
    }
    return sym;
}
unsafe extern "C" fn parse_parameter_declarator(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
    mut name: *mut *const ::core::ffi::c_char,
    mut name_len: *mut size_t,
) -> ::core::ffi::c_int {
    let mut nested_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: ZEND_FFI_DCL_CHAR as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    let mut nested: bool = 0 as ::core::ffi::c_int != 0;
    if sym == YY__STAR {
        sym = parse_pointer(sym, dcl);
    }
    if sym == YY__LPAREN && synpred_3(sym) != 0 {
        sym = get_sym();
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_attributes(sym, &raw mut nested_dcl);
        }
        sym = parse_parameter_declarator(sym, &raw mut nested_dcl, name, name_len);
        if sym != YY__RPAREN {
            yy_error_sym(
                b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        nested = 1 as ::core::ffi::c_int != 0;
    } else if sym == YY_ID {
        sym = parse_ID(sym, name, name_len);
    } else if !(sym == YY__LBRACK || sym == YY__LPAREN || sym == YY__RPAREN
        || sym == YY__COMMA)
    {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    if sym == YY__LBRACK || sym == YY__LPAREN {
        sym = parse_array_or_function_declarators(sym, dcl, &raw mut nested_dcl);
    }
    if nested {
        zend_ffi_nested_declaration(dcl, &raw mut nested_dcl);
    }
    return sym;
}
unsafe extern "C" fn parse_pointer(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    if sym != YY__STAR {
        yy_error_sym(
            b"'*' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    loop {
        sym = get_sym();
        zend_ffi_make_pointer_type(dcl);
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\x07\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            sym = parse_type_qualifier_list(sym, dcl);
        }
        if !(sym == YY__STAR) {
            break;
        }
    }
    return sym;
}
unsafe extern "C" fn parse_array_or_function_declarators(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
    mut nested_dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut sym2: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    let mut alt109: ::core::ffi::c_int = 0;
    let mut alt105: ::core::ffi::c_int = 0;
    let mut alt119: ::core::ffi::c_int = 0;
    let mut dummy: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    let mut len: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    let mut args: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
    let mut attr: uint32_t = 0 as uint32_t;
    if sym == YY__LBRACK {
        sym = get_sym();
        save_pos = ffi_globals.pos;
        save_text = ffi_globals.text;
        save_line = ffi_globals.line;
        alt105 = -(2 as ::core::ffi::c_int);
        sym2 = sym;
        if sym2 == YY_STATIC {
            alt105 = 106 as ::core::ffi::c_int;
        } else if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\xFE\x07\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym2 >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym2 & 0x7 as ::core::ffi::c_int) != 0
        {
            alt105 = 109 as ::core::ffi::c_int;
        } else {
            if sym2 == YY__STAR {
                sym2 = get_sym();
                current_block = 5914980851521728325;
            } else if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\x08\0\0\0\0\0\0\0\x04\x18\xFF\xFE\0\0",
            )[(sym2 >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym2 & 0x7 as ::core::ffi::c_int) != 0
            {
                alt105 = 115 as ::core::ffi::c_int;
                current_block = 16887295018446720762;
            } else if sym2 == YY__RBRACK {
                alt105 = 116 as ::core::ffi::c_int;
                current_block = 16887295018446720762;
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym2,
                );
                current_block = 5914980851521728325;
            }
            match current_block {
                16887295018446720762 => {}
                _ => {
                    if sym2 == YY__RBRACK {
                        alt105 = 114 as ::core::ffi::c_int;
                    } else if ::core::mem::transmute::<
                        [u8; 14],
                        [::core::ffi::c_char; 14],
                    >(
                        *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
                    )[(sym2 >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                        & (1 as ::core::ffi::c_int) << (sym2 & 0x7 as ::core::ffi::c_int)
                        != 0
                    {
                        alt105 = 115 as ::core::ffi::c_int;
                    } else {
                        yy_error_sym(
                            b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                            sym2,
                        );
                    }
                }
            }
        }
        ffi_globals.pos = save_pos;
        ffi_globals.text = save_text;
        ffi_globals.line = save_line;
        if alt105 == 106 as ::core::ffi::c_int {
            sym = get_sym();
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\0\0\xFE\x07\0\0\xF0\x0F\0\0\0\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_type_qualifier_list(sym, &raw mut dummy);
            }
            sym = parse_assignment_expression(sym, &raw mut len);
        } else if alt105 == 109 as ::core::ffi::c_int {
            sym = parse_type_qualifier_list(sym, &raw mut dummy);
            save_pos = ffi_globals.pos;
            save_text = ffi_globals.text;
            save_line = ffi_globals.line;
            alt109 = -(2 as ::core::ffi::c_int);
            sym2 = sym;
            if sym2 == YY_STATIC {
                alt109 = 110 as ::core::ffi::c_int;
            } else {
                if sym2 == YY__STAR {
                    sym2 = get_sym();
                    current_block = 6293731701300409828;
                } else if ::core::mem::transmute::<
                    [u8; 14],
                    [::core::ffi::c_char; 14],
                >(
                    *b"\x08\0\0\0\0\0\0\0\x04\x18\xFF\xFE\0\0",
                )[(sym2 >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << (sym2 & 0x7 as ::core::ffi::c_int)
                    != 0
                {
                    alt109 = 113 as ::core::ffi::c_int;
                    current_block = 886227394351542448;
                } else if sym2 == YY__RBRACK {
                    alt109 = 116 as ::core::ffi::c_int;
                    current_block = 886227394351542448;
                } else {
                    yy_error_sym(
                        b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                        sym2,
                    );
                    current_block = 6293731701300409828;
                }
                match current_block {
                    886227394351542448 => {}
                    _ => {
                        if sym2 == YY__RBRACK {
                            alt109 = 112 as ::core::ffi::c_int;
                        } else if ::core::mem::transmute::<
                            [u8; 14],
                            [::core::ffi::c_char; 14],
                        >(
                            *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
                        )[(sym2 >> 3 as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int)
                                << (sym2 & 0x7 as ::core::ffi::c_int) != 0
                        {
                            alt109 = 113 as ::core::ffi::c_int;
                        } else {
                            yy_error_sym(
                                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                                sym2,
                            );
                        }
                    }
                }
            }
            ffi_globals.pos = save_pos;
            ffi_globals.text = save_text;
            ffi_globals.line = save_line;
            if alt109 == 110 as ::core::ffi::c_int {
                sym = get_sym();
                sym = parse_assignment_expression(sym, &raw mut len);
            } else if alt109 == 116 as ::core::ffi::c_int {
                attr |= ZEND_FFI_ATTR_INCOMPLETE_ARRAY as uint32_t;
            } else if alt109 == 112 as ::core::ffi::c_int {
                sym = get_sym();
                attr |= ZEND_FFI_ATTR_VLA as uint32_t;
            } else if alt109 == 113 as ::core::ffi::c_int {
                sym = parse_assignment_expression(sym, &raw mut len);
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        } else if alt105 == 116 as ::core::ffi::c_int
            || alt105 == 114 as ::core::ffi::c_int || alt105 == 115 as ::core::ffi::c_int
        {
            if alt105 == 116 as ::core::ffi::c_int {
                attr |= ZEND_FFI_ATTR_INCOMPLETE_ARRAY as uint32_t;
            } else if alt105 == 114 as ::core::ffi::c_int {
                sym = get_sym();
                attr |= ZEND_FFI_ATTR_VLA as uint32_t;
            } else {
                sym = parse_assignment_expression(sym, &raw mut len);
            }
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        if sym != YY__RBRACK {
            yy_error_sym(
                b"']' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        if sym == YY__LBRACK || sym == YY__LPAREN {
            sym = parse_array_or_function_declarators(sym, dcl, nested_dcl);
        }
        (*dcl).attr = ((*dcl).attr as uint32_t | attr) as uint16_t;
        zend_ffi_make_array_type(dcl, &raw mut len);
    } else if sym == YY__LPAREN {
        sym = get_sym();
        if ::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\x02\0\xFE\xFF\xFFG\xF8\x0F\0\0\0\x02\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
        {
            if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\x02\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_parameter_declaration(sym, &raw mut args);
                loop {
                    save_pos = ffi_globals.pos;
                    save_text = ffi_globals.text;
                    save_line = ffi_globals.line;
                    alt119 = -(2 as ::core::ffi::c_int);
                    sym2 = sym;
                    if sym2 == YY__COMMA {
                        sym2 = get_sym();
                        current_block = 9196298568915834989;
                    } else if sym2 == YY__RPAREN {
                        alt119 = 125 as ::core::ffi::c_int;
                        current_block = 15834655507002782368;
                    } else {
                        yy_error_sym(
                            b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                            sym2,
                        );
                        current_block = 9196298568915834989;
                    }
                    match current_block {
                        9196298568915834989 => {
                            if ::core::mem::transmute::<
                                [u8; 14],
                                [::core::ffi::c_char; 14],
                            >(
                                *b"\x02\0\xFE\xFF\xFFG\xF0\x0F\0\0\0\x02\0\0",
                            )[(sym2 >> 3 as ::core::ffi::c_int) as usize]
                                as ::core::ffi::c_int
                                & (1 as ::core::ffi::c_int)
                                    << (sym2 & 0x7 as ::core::ffi::c_int) != 0
                            {
                                alt119 = 120 as ::core::ffi::c_int;
                            } else if sym2 == YY__POINT_POINT_POINT {
                                alt119 = 122 as ::core::ffi::c_int;
                            } else {
                                yy_error_sym(
                                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                                    sym2,
                                );
                            }
                        }
                        _ => {}
                    }
                    ffi_globals.pos = save_pos;
                    ffi_globals.text = save_text;
                    ffi_globals.line = save_line;
                    if alt119 != 120 as ::core::ffi::c_int {
                        break;
                    }
                    sym = get_sym();
                    sym = parse_parameter_declaration(sym, &raw mut args);
                }
                if alt119 == 122 as ::core::ffi::c_int {
                    sym = get_sym();
                    if sym != YY__POINT_POINT_POINT {
                        yy_error_sym(
                            b"'...' expected, got\0" as *const u8
                                as *const ::core::ffi::c_char,
                            sym,
                        );
                    }
                    sym = get_sym();
                    attr |= ZEND_FFI_ATTR_VARIADIC as uint32_t;
                }
            } else {
                sym = get_sym();
                attr |= ZEND_FFI_ATTR_VARIADIC as uint32_t;
            }
        }
        if sym != YY__RPAREN {
            yy_error_sym(
                b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        if sym == YY__LBRACK || sym == YY__LPAREN {
            sym = parse_array_or_function_declarators(sym, dcl, nested_dcl);
        }
        (*dcl).attr = ((*dcl).attr as uint32_t | attr) as uint16_t;
        zend_ffi_make_func_type(dcl, args, nested_dcl);
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_parameter_declaration(
    mut sym: ::core::ffi::c_int,
    mut args: *mut *mut HashTable,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0 as size_t;
    let mut old_allow_vla: bool = ffi_globals.allow_vla;
    ffi_globals.allow_vla = 1 as ::core::ffi::c_int != 0;
    let mut param_dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    sym = parse_specifier_qualifier_list(sym, &raw mut param_dcl);
    sym = parse_parameter_declarator(
        sym,
        &raw mut param_dcl,
        &raw mut name,
        &raw mut name_len,
    );
    zend_ffi_add_arg(args, name, name_len, &raw mut param_dcl);
    ffi_globals.allow_vla = old_allow_vla;
    return sym;
}
unsafe extern "C" fn parse_type_name(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    sym = parse_specifier_qualifier_list(sym, dcl);
    sym = parse_abstract_declarator(sym, dcl);
    return sym;
}
unsafe extern "C" fn parse_attributes(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut val: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    loop {
        match sym {
            YY___ATTRIBUTE | YY___ATTRIBUTE__ => {
                sym = get_sym();
                if sym != YY__LPAREN {
                    yy_error_sym(
                        b"'(' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                if sym != YY__LPAREN {
                    yy_error_sym(
                        b"'(' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                sym = parse_attrib(sym, dcl);
                while sym == YY__COMMA {
                    sym = get_sym();
                    sym = parse_attrib(sym, dcl);
                }
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
            }
            YY___DECLSPEC => {
                sym = get_sym();
                if sym != YY__LPAREN {
                    yy_error_sym(
                        b"'(' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                loop {
                    sym = parse_ID(sym, &raw mut name, &raw mut name_len);
                    if sym == YY__LPAREN {
                        sym = get_sym();
                        sym = parse_assignment_expression(sym, &raw mut val);
                        zend_ffi_add_msvc_attribute_value(
                            dcl,
                            name,
                            name_len,
                            &raw mut val,
                        );
                        if sym != YY__RPAREN {
                            yy_error_sym(
                                b"')' expected, got\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                sym,
                            );
                        }
                        sym = get_sym();
                    }
                    if !(sym == YY_ID) {
                        break;
                    }
                }
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
            }
            YY___CDECL => {
                sym = get_sym();
                zend_ffi_set_abi(dcl, ZEND_FFI_ABI_CDECL as uint16_t);
            }
            YY___STDCALL => {
                sym = get_sym();
                zend_ffi_set_abi(dcl, ZEND_FFI_ABI_STDCALL as uint16_t);
            }
            YY___FASTCALL => {
                sym = get_sym();
                zend_ffi_set_abi(dcl, ZEND_FFI_ABI_FASTCALL as uint16_t);
            }
            YY___THISCALL => {
                sym = get_sym();
                zend_ffi_set_abi(dcl, ZEND_FFI_ABI_THISCALL as uint16_t);
            }
            YY___VECTORCALL => {
                sym = get_sym();
                zend_ffi_set_abi(dcl, ZEND_FFI_ABI_VECTORCALL as uint16_t);
            }
            _ => {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        }
        if !(::core::mem::transmute::<
            [u8; 14],
            [::core::ffi::c_char; 14],
        >(
            *b"\0\0\0\0\0\0\xF0\x0F\0\0\0\0\0\0",
        )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0)
        {
            break;
        }
    }
    return sym;
}
unsafe extern "C" fn parse_attrib(
    mut sym: ::core::ffi::c_int,
    mut dcl: *mut zend_ffi_dcl,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut val: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    let mut orig_attribute_parsing: bool = false;
    if sym == YY_ID || sym == YY_CONST || sym == YY___CONST || sym == YY___CONST__ {
        if sym == YY_ID {
            sym = parse_ID(sym, &raw mut name, &raw mut name_len);
            if sym == YY__COMMA || sym == YY__RPAREN {
                zend_ffi_add_attribute(dcl, name, name_len);
            } else if sym == YY__LPAREN {
                sym = get_sym();
                orig_attribute_parsing = ffi_globals.attribute_parsing;
                ffi_globals.attribute_parsing = 1 as ::core::ffi::c_int != 0;
                sym = parse_assignment_expression(sym, &raw mut val);
                zend_ffi_add_attribute_value(
                    dcl,
                    name,
                    name_len,
                    0 as ::core::ffi::c_int,
                    &raw mut val,
                );
                n = 0 as ::core::ffi::c_int;
                while sym == YY__COMMA {
                    sym = get_sym();
                    sym = parse_assignment_expression(sym, &raw mut val);
                    n += 1;
                    zend_ffi_add_attribute_value(dcl, name, name_len, n, &raw mut val);
                }
                ffi_globals.attribute_parsing = orig_attribute_parsing;
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        } else if sym == YY_CONST {
            sym = get_sym();
        } else if sym == YY___CONST {
            sym = get_sym();
        } else {
            sym = get_sym();
        }
    }
    return sym;
}
unsafe extern "C" fn parse_initializer(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut sym2: ::core::ffi::c_int = 0;
    let mut save_pos: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_text: *const ::core::ffi::c_uchar = ::core::ptr::null::<
        ::core::ffi::c_uchar,
    >();
    let mut save_line: ::core::ffi::c_int = 0;
    let mut alt343: ::core::ffi::c_int = 0;
    let mut dummy: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    if sym != YY__EQUAL {
        yy_error_sym(
            b"'=' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_sym();
    if ::core::mem::transmute::<
        [u8; 14],
        [::core::ffi::c_char; 14],
    >(
        *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
    )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
    {
        sym = parse_assignment_expression(sym, &raw mut dummy);
    } else if sym == YY__LBRACE {
        sym = get_sym();
        if sym == YY__LBRACK || sym == YY__POINT {
            sym = parse_designation(sym);
        }
        sym = parse_initializer(sym);
        loop {
            save_pos = ffi_globals.pos;
            save_text = ffi_globals.text;
            save_line = ffi_globals.line;
            alt343 = -(2 as ::core::ffi::c_int);
            sym2 = sym;
            if sym2 == YY__COMMA {
                sym2 = get_sym();
                current_block = 3561113274709517716;
            } else if sym2 == YY__RBRACE {
                alt343 = 348 as ::core::ffi::c_int;
                current_block = 14848587477734579842;
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym2,
                );
                current_block = 3561113274709517716;
            }
            match current_block {
                3561113274709517716 => {
                    if sym2 == YY__LBRACK || sym2 == YY__POINT || sym2 == YY__EQUAL {
                        alt343 = 344 as ::core::ffi::c_int;
                    } else if sym2 == YY__RBRACE {
                        alt343 = 347 as ::core::ffi::c_int;
                    } else {
                        yy_error_sym(
                            b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                            sym2,
                        );
                    }
                }
                _ => {}
            }
            ffi_globals.pos = save_pos;
            ffi_globals.text = save_text;
            ffi_globals.line = save_line;
            if alt343 != 344 as ::core::ffi::c_int {
                break;
            }
            sym = get_sym();
            if sym == YY__LBRACK || sym == YY__POINT {
                sym = parse_designation(sym);
            }
            sym = parse_initializer(sym);
        }
        if alt343 == 347 as ::core::ffi::c_int {
            sym = get_sym();
        }
        if sym != YY__RBRACE {
            yy_error_sym(
                b"'}' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
    } else {
        yy_error_sym(b"unexpected\0" as *const u8 as *const ::core::ffi::c_char, sym);
    }
    return sym;
}
unsafe extern "C" fn parse_designation(
    mut sym: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut dummy: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    loop {
        if sym == YY__LBRACK {
            sym = get_sym();
            sym = parse_constant_expression(sym, &raw mut dummy);
            if sym != YY__RBRACK {
                yy_error_sym(
                    b"']' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
        } else if sym == YY__POINT {
            sym = get_sym();
            sym = parse_ID(sym, &raw mut name, &raw mut name_len);
        } else {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        if !(sym == YY__LBRACK || sym == YY__POINT) {
            break;
        }
    }
    if sym != YY__EQUAL {
        yy_error_sym(
            b"'=' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_expr_list(mut sym: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut dummy: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_assignment_expression(sym, &raw mut dummy);
    while sym == YY__COMMA {
        sym = get_sym();
        sym = parse_assignment_expression(sym, &raw mut dummy);
    }
    return sym;
}
unsafe extern "C" fn parse_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    sym = parse_assignment_expression(sym, val);
    while sym == YY__COMMA {
        sym = get_sym();
        sym = parse_assignment_expression(sym, val);
    }
    return sym;
}
unsafe extern "C" fn parse_assignment_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    sym = parse_conditional_expression(sym, val);
    return sym;
}
unsafe extern "C" fn parse_constant_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    sym = parse_conditional_expression(sym, val);
    return sym;
}
unsafe extern "C" fn parse_conditional_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    let mut op3: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_logical_or_expression(sym, val);
    if sym == YY__QUERY {
        sym = get_sym();
        sym = parse_expression(sym, &raw mut op2);
        if sym != YY__COLON {
            yy_error_sym(
                b"':' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        sym = parse_conditional_expression(sym, &raw mut op3);
        zend_ffi_expr_conditional(val, &raw mut op2, &raw mut op3);
    }
    return sym;
}
unsafe extern "C" fn parse_logical_or_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_logical_and_expression(sym, val);
    while sym == YY__BAR_BAR {
        sym = get_sym();
        sym = parse_logical_and_expression(sym, &raw mut op2);
        zend_ffi_expr_bool_or(val, &raw mut op2);
    }
    return sym;
}
unsafe extern "C" fn parse_logical_and_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_inclusive_or_expression(sym, val);
    while sym == YY__AND_AND {
        sym = get_sym();
        sym = parse_inclusive_or_expression(sym, &raw mut op2);
        zend_ffi_expr_bool_and(val, &raw mut op2);
    }
    return sym;
}
unsafe extern "C" fn parse_inclusive_or_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_exclusive_or_expression(sym, val);
    while sym == YY__BAR {
        sym = get_sym();
        sym = parse_exclusive_or_expression(sym, &raw mut op2);
        zend_ffi_expr_bw_or(val, &raw mut op2);
    }
    return sym;
}
unsafe extern "C" fn parse_exclusive_or_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_and_expression(sym, val);
    while sym == YY__UPARROW {
        sym = get_sym();
        sym = parse_and_expression(sym, &raw mut op2);
        zend_ffi_expr_bw_xor(val, &raw mut op2);
    }
    return sym;
}
unsafe extern "C" fn parse_and_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_equality_expression(sym, val);
    while sym == YY__AND {
        sym = get_sym();
        sym = parse_equality_expression(sym, &raw mut op2);
        zend_ffi_expr_bw_and(val, &raw mut op2);
    }
    return sym;
}
unsafe extern "C" fn parse_equality_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_relational_expression(sym, val);
    while sym == YY__EQUAL_EQUAL || sym == YY__BANG_EQUAL {
        if sym == YY__EQUAL_EQUAL {
            sym = get_sym();
            sym = parse_relational_expression(sym, &raw mut op2);
            zend_ffi_expr_is_equal(val, &raw mut op2);
        } else {
            sym = get_sym();
            sym = parse_relational_expression(sym, &raw mut op2);
            zend_ffi_expr_is_not_equal(val, &raw mut op2);
        }
    }
    return sym;
}
unsafe extern "C" fn parse_relational_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_shift_expression(sym, val);
    while sym == YY__LESS || sym == YY__GREATER || sym == YY__LESS_EQUAL
        || sym == YY__GREATER_EQUAL
    {
        if sym == YY__LESS {
            sym = get_sym();
            sym = parse_shift_expression(sym, &raw mut op2);
            zend_ffi_expr_is_less(val, &raw mut op2);
        } else if sym == YY__GREATER {
            sym = get_sym();
            sym = parse_shift_expression(sym, &raw mut op2);
            zend_ffi_expr_is_greater(val, &raw mut op2);
        } else if sym == YY__LESS_EQUAL {
            sym = get_sym();
            sym = parse_shift_expression(sym, &raw mut op2);
            zend_ffi_expr_is_less_or_equal(val, &raw mut op2);
        } else {
            sym = get_sym();
            sym = parse_shift_expression(sym, &raw mut op2);
            zend_ffi_expr_is_greater_or_equal(val, &raw mut op2);
        }
    }
    return sym;
}
unsafe extern "C" fn parse_shift_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_additive_expression(sym, val);
    while sym == YY__LESS_LESS || sym == YY__GREATER_GREATER {
        if sym == YY__LESS_LESS {
            sym = get_sym();
            sym = parse_additive_expression(sym, &raw mut op2);
            zend_ffi_expr_shift_left(val, &raw mut op2);
        } else {
            sym = get_sym();
            sym = parse_additive_expression(sym, &raw mut op2);
            zend_ffi_expr_shift_right(val, &raw mut op2);
        }
    }
    return sym;
}
unsafe extern "C" fn parse_additive_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_multiplicative_expression(sym, val);
    while sym == YY__PLUS || sym == YY__MINUS {
        if sym == YY__PLUS {
            sym = get_sym();
            sym = parse_multiplicative_expression(sym, &raw mut op2);
            zend_ffi_expr_add(val, &raw mut op2);
        } else {
            sym = get_sym();
            sym = parse_multiplicative_expression(sym, &raw mut op2);
            zend_ffi_expr_sub(val, &raw mut op2);
        }
    }
    return sym;
}
unsafe extern "C" fn parse_multiplicative_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut op2: zend_ffi_val = _zend_ffi_val {
        kind: ZEND_FFI_VAL_EMPTY,
        c2rust_unnamed: C2RustUnnamed_15 { u64_0: 0 },
    };
    sym = parse_cast_expression(sym, val);
    while sym == YY__STAR || sym == YY__SLASH || sym == YY__PERCENT {
        if sym == YY__STAR {
            sym = get_sym();
            sym = parse_cast_expression(sym, &raw mut op2);
            zend_ffi_expr_mul(val, &raw mut op2);
        } else if sym == YY__SLASH {
            sym = get_sym();
            sym = parse_cast_expression(sym, &raw mut op2);
            zend_ffi_expr_div(val, &raw mut op2);
        } else {
            sym = get_sym();
            sym = parse_cast_expression(sym, &raw mut op2);
            zend_ffi_expr_mod(val, &raw mut op2);
        }
    }
    return sym;
}
unsafe extern "C" fn parse_cast_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut do_cast: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    if sym == YY__LPAREN && synpred_4(sym) != 0 {
        sym = get_sym();
        sym = parse_type_name(sym, &raw mut dcl);
        if sym != YY__RPAREN {
            yy_error_sym(
                b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        sym = get_sym();
        do_cast = 1 as ::core::ffi::c_int;
    }
    sym = parse_unary_expression(sym, val);
    if php_zend_type_core::value_is_nonzero(do_cast) {
        zend_ffi_expr_cast(val, &raw mut dcl);
    }
    return sym;
}
unsafe extern "C" fn parse_unary_expression(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut name_len: size_t = 0;
    let mut dcl: zend_ffi_dcl = _zend_ffi_dcl {
        flags: 0 as uint32_t,
        align: 0 as uint32_t,
        attr: 0 as uint16_t,
        abi: 0 as uint16_t,
        type_0: ::core::ptr::null_mut::<zend_ffi_type>(),
    };
    match sym {
        YY_ID => {
            sym = parse_ID(sym, &raw mut name, &raw mut name_len);
            zend_ffi_resolve_const(name, name_len, val);
            while ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\x08\0\0\0\0\0\x02\x10\0\x80\x03\0\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                match sym {
                    YY__LBRACK => {
                        sym = get_sym();
                        sym = parse_expr_list(sym);
                        if sym != YY__RBRACK {
                            yy_error_sym(
                                b"']' expected, got\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                sym,
                            );
                        }
                        sym = get_sym();
                    }
                    YY__LPAREN => {
                        sym = get_sym();
                        if ::core::mem::transmute::<
                            [u8; 14],
                            [::core::ffi::c_char; 14],
                        >(
                            *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
                        )[(sym >> 3 as ::core::ffi::c_int) as usize]
                            as ::core::ffi::c_int
                            & (1 as ::core::ffi::c_int)
                                << (sym & 0x7 as ::core::ffi::c_int) != 0
                        {
                            sym = parse_expr_list(sym);
                        }
                        if sym != YY__RPAREN {
                            yy_error_sym(
                                b"')' expected, got\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                sym,
                            );
                        }
                        sym = get_sym();
                    }
                    YY__POINT => {
                        sym = get_sym();
                        sym = parse_ID(sym, &raw mut name, &raw mut name_len);
                    }
                    YY__MINUS_GREATER => {
                        sym = get_sym();
                        sym = parse_ID(sym, &raw mut name, &raw mut name_len);
                    }
                    YY__PLUS_PLUS => {
                        sym = get_sym();
                    }
                    _ => {
                        sym = get_sym();
                    }
                }
                zend_ffi_val_error(val);
            }
        }
        YY_OCTNUMBER => {
            sym = parse_OCTNUMBER(sym, val);
        }
        YY_DECNUMBER => {
            sym = parse_DECNUMBER(sym, val);
        }
        YY_HEXNUMBER => {
            sym = parse_HEXNUMBER(sym, val);
        }
        YY_FLOATNUMBER => {
            sym = parse_FLOATNUMBER(sym, val);
        }
        YY_STRING => {
            sym = parse_STRING(sym, val);
        }
        YY_CHARACTER => {
            sym = parse_CHARACTER(sym, val);
        }
        YY__LPAREN => {
            sym = get_sym();
            sym = parse_expression(sym, val);
            if sym != YY__RPAREN {
                yy_error_sym(
                    b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
        }
        YY__PLUS_PLUS => {
            sym = get_sym();
            sym = parse_unary_expression(sym, val);
            zend_ffi_val_error(val);
        }
        YY__MINUS_MINUS => {
            sym = get_sym();
            sym = parse_unary_expression(sym, val);
            zend_ffi_val_error(val);
        }
        YY__AND => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_val_error(val);
        }
        YY__STAR => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_val_error(val);
        }
        YY__PLUS => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_expr_plus(val);
        }
        YY__MINUS => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_expr_neg(val);
        }
        YY__TILDE => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_expr_bw_not(val);
        }
        YY__BANG => {
            sym = get_sym();
            sym = parse_cast_expression(sym, val);
            zend_ffi_expr_bool_not(val);
        }
        YY_SIZEOF => {
            sym = get_sym();
            if sym == YY__LPAREN && synpred_5(sym) != 0 {
                sym = get_sym();
                sym = parse_type_name(sym, &raw mut dcl);
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                zend_ffi_expr_sizeof_type(val, &raw mut dcl);
            } else if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_unary_expression(sym, val);
                zend_ffi_expr_sizeof_val(val);
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        }
        YY__ALIGNOF => {
            sym = get_sym();
            if sym != YY__LPAREN {
                yy_error_sym(
                    b"'(' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            sym = parse_type_name(sym, &raw mut dcl);
            if sym != YY__RPAREN {
                yy_error_sym(
                    b"')' expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
            sym = get_sym();
            zend_ffi_expr_alignof_type(val, &raw mut dcl);
        }
        YY___ALIGNOF | YY___ALIGNOF__ => {
            sym = get_sym();
            if sym == YY__LPAREN && synpred_6(sym) != 0 {
                sym = get_sym();
                sym = parse_type_name(sym, &raw mut dcl);
                if sym != YY__RPAREN {
                    yy_error_sym(
                        b"')' expected, got\0" as *const u8
                            as *const ::core::ffi::c_char,
                        sym,
                    );
                }
                sym = get_sym();
                zend_ffi_expr_alignof_type(val, &raw mut dcl);
            } else if ::core::mem::transmute::<
                [u8; 14],
                [::core::ffi::c_char; 14],
            >(
                *b"\x08\0\0\0\0\0\x01\0\x04\x18\xFF\xFE\0\0",
            )[(sym >> 3 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << (sym & 0x7 as ::core::ffi::c_int) != 0
            {
                sym = parse_unary_expression(sym, val);
                zend_ffi_expr_alignof_val(val);
            } else {
                yy_error_sym(
                    b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                    sym,
                );
            }
        }
        _ => {
            yy_error_sym(
                b"unexpected\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
    }
    return sym;
}
unsafe extern "C" fn parse_ID(
    mut sym: ::core::ffi::c_int,
    mut name: *mut *const ::core::ffi::c_char,
    mut name_len: *mut size_t,
) -> ::core::ffi::c_int {
    if sym != YY_ID {
        yy_error_sym(
            b"<ID> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    *name = ffi_globals.text as *const ::core::ffi::c_char;
    *name_len = ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long
        as size_t;
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_OCTNUMBER(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_OCTNUMBER {
        yy_error_sym(
            b"<OCTNUMBER> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_number(
        val,
        8 as ::core::ffi::c_int,
        ffi_globals.text as *const ::core::ffi::c_char,
        ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_DECNUMBER(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_DECNUMBER {
        yy_error_sym(
            b"<DECNUMBER> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_number(
        val,
        10 as ::core::ffi::c_int,
        ffi_globals.text as *const ::core::ffi::c_char,
        ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_HEXNUMBER(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_HEXNUMBER {
        yy_error_sym(
            b"<HEXNUMBER> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_number(
        val,
        16 as ::core::ffi::c_int,
        (ffi_globals.text as *const ::core::ffi::c_char)
            .offset(2 as ::core::ffi::c_int as isize),
        (ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long
            - 2 as ::core::ffi::c_long) as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_FLOATNUMBER(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_FLOATNUMBER {
        yy_error_sym(
            b"<FLOATNUMBER> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_float_number(
        val,
        ffi_globals.text as *const ::core::ffi::c_char,
        ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_STRING(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_STRING {
        yy_error_sym(
            b"<STRING> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_string(
        val,
        ffi_globals.text as *const ::core::ffi::c_char,
        ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse_CHARACTER(
    mut sym: ::core::ffi::c_int,
    mut val: *mut zend_ffi_val,
) -> ::core::ffi::c_int {
    if sym != YY_CHARACTER {
        yy_error_sym(
            b"<CHARACTER> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
    zend_ffi_val_character(
        val,
        ffi_globals.text as *const ::core::ffi::c_char,
        ffi_globals.pos.offset_from(ffi_globals.text) as ::core::ffi::c_long as size_t,
    );
    sym = get_sym();
    return sym;
}
unsafe extern "C" fn parse() {
    let mut sym: ::core::ffi::c_int = 0;
    ffi_globals.text = ffi_globals.buf;
    ffi_globals.pos = ffi_globals.text;
    ffi_globals.line = 1 as ::core::ffi::c_int;
    sym = parse_declarations(get_sym());
    if sym != YY_EOF {
        yy_error_sym(
            b"<EOF> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
            sym,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ffi_parse_decl(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_result {
    if __sigsetjmp(
        &raw mut ffi_globals.bailout as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        ffi_globals.allow_vla = 0 as ::core::ffi::c_int != 0;
        ffi_globals.attribute_parsing = 0 as ::core::ffi::c_int != 0;
        ffi_globals.buf = str as *mut ::core::ffi::c_uchar;
        ffi_globals.end = ffi_globals.buf.offset(len as isize);
        ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
        parse();
        if ffi_globals.parse_failed {
            ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
            return FAILURE;
        }
        return SUCCESS;
    } else {
        ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
        return FAILURE;
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_ffi_parse_type(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut dcl: *mut zend_ffi_dcl,
) -> zend_result {
    let mut sym: ::core::ffi::c_int = 0;
    if __sigsetjmp(
        &raw mut ffi_globals.bailout as *mut __jmp_buf_tag,
        0 as ::core::ffi::c_int,
    ) == 0 as ::core::ffi::c_int
    {
        ffi_globals.allow_vla = 0 as ::core::ffi::c_int != 0;
        ffi_globals.attribute_parsing = 0 as ::core::ffi::c_int != 0;
        ffi_globals.buf = str as *mut ::core::ffi::c_uchar;
        ffi_globals.text = ffi_globals.buf;
        ffi_globals.pos = ffi_globals.text;
        ffi_globals.end = ffi_globals.buf.offset(len as isize);
        ffi_globals.line = 1 as ::core::ffi::c_int;
        ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
        sym = parse_type_name(get_sym(), dcl);
        if sym != YY_EOF {
            yy_error_sym(
                b"<EOF> expected, got\0" as *const u8 as *const ::core::ffi::c_char,
                sym,
            );
        }
        zend_ffi_validate_type_name(dcl);
        if ffi_globals.parse_failed {
            ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
            return FAILURE;
        }
        return SUCCESS;
    } else {
        ffi_globals.parse_failed = 0 as ::core::ffi::c_int != 0;
        return FAILURE;
    };
}
unsafe extern "C" fn yy_error(mut msg: *const ::core::ffi::c_char) {
    zend_ffi_parser_error(
        b"%s at line %d\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
        ffi_globals.line,
    );
}
unsafe extern "C" fn yy_error_sym(
    mut msg: *const ::core::ffi::c_char,
    mut sym: ::core::ffi::c_int,
) {
    zend_ffi_parser_error(
        b"%s '%s' at line %d\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
        sym_name[sym as usize],
        ffi_globals.line,
    );
}
unsafe extern "C" fn yy_error_str(
    mut msg: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    zend_ffi_parser_error(
        b"%s '%s' at line %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
        str,
        ffi_globals.line,
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
