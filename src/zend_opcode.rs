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

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _zend_ini_parser_param {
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
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn zend_get_compiled_filename() -> *mut zend_string;
    fn zend_resolve_goto_label(op_array: *mut zend_op_array, opline: *mut zend_op);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _erealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree_2048(_: *mut ::core::ffi::c_void);
    fn _efree_256(_: *mut ::core::ffi::c_void);
    fn _efree_320(_: *mut ::core::ffi::c_void);
    fn _efree_384(_: *mut ::core::ffi::c_void);
    fn _efree_448(_: *mut ::core::ffi::c_void);
    fn _efree_512(_: *mut ::core::ffi::c_void);
    fn _efree_640(_: *mut ::core::ffi::c_void);
    fn _efree_768(_: *mut ::core::ffi::c_void);
    fn _efree_896(_: *mut ::core::ffi::c_void);
    fn _efree_1024(_: *mut ::core::ffi::c_void);
    fn _efree_1280(_: *mut ::core::ffi::c_void);
    fn _efree_1536(_: *mut ::core::ffi::c_void);
    fn _efree_8(_: *mut ::core::ffi::c_void);
    fn _efree_1792(_: *mut ::core::ffi::c_void);
    fn _efree_16(_: *mut ::core::ffi::c_void);
    fn _efree_24(_: *mut ::core::ffi::c_void);
    fn _efree_32(_: *mut ::core::ffi::c_void);
    fn _efree_40(_: *mut ::core::ffi::c_void);
    fn _efree_48(_: *mut ::core::ffi::c_void);
    fn _efree_56(_: *mut ::core::ffi::c_void);
    fn _efree_64(_: *mut ::core::ffi::c_void);
    fn _efree_80(_: *mut ::core::ffi::c_void);
    fn _efree_96(_: *mut ::core::ffi::c_void);
    fn _efree_2560(_: *mut ::core::ffi::c_void);
    fn _efree_112(_: *mut ::core::ffi::c_void);
    fn _efree_3072(_: *mut ::core::ffi::c_void);
    fn _efree_128(_: *mut ::core::ffi::c_void);
    fn _efree_160(_: *mut ::core::ffi::c_void);
    fn _efree_192(_: *mut ::core::ffi::c_void);
    fn _efree_224(_: *mut ::core::ffi::c_void);
    fn _efree_large(_: *mut ::core::ffi::c_void, size: size_t);
    fn _efree_huge(_: *mut ::core::ffi::c_void, size: size_t);
    fn zend_llist_apply_with_argument(
        l: *mut zend_llist,
        func: llist_apply_with_arg_func_t,
        arg: *mut ::core::ffi::c_void,
    );
    fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: compare_func_t,
        swp: swap_func_t,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_array_destroy(ht: *mut HashTable);
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn zval_internal_ptr_dtor(zvalue: *mut zval);
    fn gc_possible_root(ref_0: *mut zend_refcounted);
    fn add_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn sub_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn mul_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn pow_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn div_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn mod_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn boolean_xor_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn boolean_not_function(result: *mut zval, op1: *mut zval) -> zend_result;
    fn bitwise_not_function(result: *mut zval, op1: *mut zval) -> zend_result;
    fn bitwise_or_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn bitwise_and_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn bitwise_xor_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn shift_left_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn shift_right_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn concat_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_equal_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_identical_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_not_identical_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_not_equal_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_smaller_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    fn is_smaller_or_equal_function(
        result: *mut zval,
        op1: *mut zval,
        op2: *mut zval,
    ) -> zend_result;
    fn compare_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> zend_result;
    static mut compiler_globals: _zend_compiler_globals;
    fn zend_ref_del_type_source(
        source_list: *mut zend_property_info_source_list,
        prop: *const zend_property_info,
    );
    static mut zend_op_array_extension_handles: ::core::ffi::c_int;
    static mut zend_extensions: zend_llist;
    static mut zend_extension_flags: uint32_t;
    fn zend_vm_set_opcode_handler(opcode: *mut zend_op);
    static mut zend_observer_fcall_op_array_extension: ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type intptr_t = isize;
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
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type_list {
    pub num_types: uint32_t,
    pub types: [zend_type; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_property_info_list {
    pub num: size_t,
    pub num_allocated: size_t,
    pub ptr: [*mut _zend_property_info; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_llist_element {
    pub next: *mut _zend_llist_element,
    pub prev: *mut _zend_llist_element,
    pub data: [::core::ffi::c_char; 1],
}
pub type zend_llist_element = _zend_llist_element;
pub type llist_dtor_func_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type llist_apply_with_arg_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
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
pub struct _zend_class_constant {
    pub value: zval,
    pub doc_comment: *mut zend_string,
    pub attributes: *mut HashTable,
    pub ce: *mut zend_class_entry,
    pub type_0: zend_type,
}
pub type zend_class_constant = _zend_class_constant;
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
pub type unary_op_type = Option<unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result>;
pub type binary_op_type =
    Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_extension = _zend_extension;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_extension {
    pub name: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub author: *const ::core::ffi::c_char,
    pub URL: *const ::core::ffi::c_char,
    pub copyright: *const ::core::ffi::c_char,
    pub startup: startup_func_t,
    pub shutdown: shutdown_func_t,
    pub activate: activate_func_t,
    pub deactivate: deactivate_func_t,
    pub message_handler: message_handler_func_t,
    pub op_array_handler: op_array_handler_func_t,
    pub statement_handler: statement_handler_func_t,
    pub fcall_begin_handler: fcall_begin_handler_func_t,
    pub fcall_end_handler: fcall_end_handler_func_t,
    pub op_array_ctor: op_array_ctor_func_t,
    pub op_array_dtor: op_array_dtor_func_t,
    pub api_no_check: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
    pub build_id_check:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>,
    pub op_array_persist_calc: op_array_persist_calc_func_t,
    pub op_array_persist: op_array_persist_func_t,
    pub reserved5: *mut ::core::ffi::c_void,
    pub reserved6: *mut ::core::ffi::c_void,
    pub reserved7: *mut ::core::ffi::c_void,
    pub reserved8: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
    pub resource_number: ::core::ffi::c_int,
}
pub type op_array_persist_func_t =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut ::core::ffi::c_void) -> size_t>;
pub type op_array_persist_calc_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> size_t>;
pub type op_array_dtor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type op_array_ctor_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type fcall_end_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type fcall_begin_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type statement_handler_func_t = Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>;
pub type op_array_handler_func_t = Option<unsafe extern "C" fn(*mut zend_op_array) -> ()>;
pub type message_handler_func_t =
    Option<unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> ()>;
pub type deactivate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type activate_func_t = Option<unsafe extern "C" fn() -> ()>;
pub type shutdown_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ()>;
pub type startup_func_t = Option<unsafe extern "C" fn(*mut zend_extension) -> ::core::ffi::c_int>;
pub type zend_needs_live_range_cb =
    Option<unsafe extern "C" fn(*mut zend_op_array, *mut zend_op) -> bool>;
pub const ZEND_MAX_RESERVED_RESOURCES: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const _ZEND_TYPE_NAME_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_int;
pub const _ZEND_TYPE_LIST_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const _ZEND_TYPE_ARENA_BIT: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 20 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_PTR: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const IS_ALIAS_PTR: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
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
pub const IS_TYPE_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_ARRAY_IMMUTABLE: ::core::ffi::c_int = GC_IMMUTABLE;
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
pub const ZEND_USE_ABS_CONST_ADDR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_LIVE_TMPVAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_LIVE_LOOP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_LIVE_SILENCE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_LIVE_ROPE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ZEND_LIVE_NEW: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_ACC_IMMUTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_TYPE_HINTS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_PARENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 17 as ::core::ffi::c_int;
pub const ZEND_ACC_RESOLVED_INTERFACES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_ACC_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 22 as ::core::ffi::c_int;
pub const ZEND_ACC_FILE_CACHED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 27 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_RETURN_TYPE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 13 as ::core::ffi::c_int;
pub const ZEND_ACC_VARIADIC: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_FINALLY_BLOCK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_ACC_GENERATOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_DONE_PASS_TWO: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_ARENA_ALLOCATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_ACC_HEAP_RT_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int;
pub const ZEND_ACC_PTR_OPS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 28 as ::core::ffi::c_int;
pub const ZEND_PROPERTY_HOOK_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_FUNCTION: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ZEND_INTERNAL_CLASS: ::core::ffi::c_int = 1;
pub const ZEND_USER_CLASS: ::core::ffi::c_int = 2;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_ON_RETURN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_GOTO: ::core::ffi::c_int = 253;
pub const ZEND_BRK: ::core::ffi::c_int = 254 as ::core::ffi::c_int;
pub const ZEND_CONT: ::core::ffi::c_int = 255;
pub const ZEND_COMPILE_EXTENDED_STMT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_COMPILE_HANDLE_OP_ARRAY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_NOP: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ZEND_ADD: ::core::ffi::c_int = 1;
pub const ZEND_SUB: ::core::ffi::c_int = 2;
pub const ZEND_MUL: ::core::ffi::c_int = 3;
pub const ZEND_DIV: ::core::ffi::c_int = 4;
pub const ZEND_MOD: ::core::ffi::c_int = 5;
pub const ZEND_SL: ::core::ffi::c_int = 6;
pub const ZEND_SR: ::core::ffi::c_int = 7;
pub const ZEND_CONCAT: ::core::ffi::c_int = 8;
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
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_CASE: ::core::ffi::c_int = 48;
pub const ZEND_BOOL: ::core::ffi::c_int = 52;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53;
pub const ZEND_ROPE_INIT: ::core::ffi::c_int = 54;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55;
pub const ZEND_BEGIN_SILENCE: ::core::ffi::c_int = 57;
pub const ZEND_INIT_FCALL_BY_NAME: ::core::ffi::c_int = 59;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_INIT_FCALL: ::core::ffi::c_int = 61;
pub const ZEND_RETURN: ::core::ffi::c_int = 62;
pub const ZEND_RECV_INIT: ::core::ffi::c_int = 64;
pub const ZEND_NEW: ::core::ffi::c_int = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: ::core::ffi::c_int = 69;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78;
pub const ZEND_FETCH_LIST_R: ::core::ffi::c_int = 98 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101 as ::core::ffi::c_int;
pub const ZEND_EXT_FCALL_END: ::core::ffi::c_int = 103 as ::core::ffi::c_int;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_FETCH_CLASS: ::core::ffi::c_int = 109;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111;
pub const ZEND_INIT_METHOD_CALL: ::core::ffi::c_int = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: ::core::ffi::c_int = 113;
pub const ZEND_INIT_USER_CALL: ::core::ffi::c_int = 118;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_INIT_DYNAMIC_CALL: ::core::ffi::c_int = 128;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_OP_DATA: ::core::ffi::c_int = 137 as ::core::ffi::c_int;
pub const ZEND_DECLARE_ANON_CLASS: ::core::ffi::c_int = 146;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155 as ::core::ffi::c_int;
pub const ZEND_SEPARATE: ::core::ffi::c_int = 156 as ::core::ffi::c_int;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_COPY_TMP: ::core::ffi::c_int = 167 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_SPACESHIP: ::core::ffi::c_int = 170;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187 as ::core::ffi::c_int;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188 as ::core::ffi::c_int;
pub const ZEND_MATCH: ::core::ffi::c_int = 195 as ::core::ffi::c_int;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197 as ::core::ffi::c_int;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: ::core::ffi::c_int = 209;
pub const ZEND_DECLARE_ATTRIBUTED_CONST: ::core::ffi::c_int = 210 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_string_copy(mut s: *mut zend_string) -> *mut zend_string {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_addref(&raw mut (*s).gc);
    }
    return s;
}
#[inline(always)]
unsafe extern "C" fn zend_string_release(mut s: *mut zend_string) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_delref(&raw mut (*s).gc) == 0 as uint32_t {
            if zval_gc_flags((*s).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(s as *mut ::core::ffi::c_void);
            } else {
                _efree(s as *mut ::core::ffi::c_void);
            };
        }
    }
}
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
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_num_elements(mut ht: *const HashTable) -> uint32_t {
    return (*ht).nNumOfElements;
}
#[inline(always)]
unsafe extern "C" fn zend_hash_release(mut array: *mut zend_array) {
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&raw mut (*array).gc) == 0 as uint32_t {
            zend_hash_destroy(array as *mut HashTable);
            if zval_gc_flags((*array).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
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
unsafe extern "C" fn i_zval_ptr_dtor(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int) {
        let mut ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if zend_gc_delref(&raw mut (*ref_0).gc) == 0 {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
}
#[inline(always)]
unsafe extern "C" fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    if ((*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        let mut zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !(crate::zend_type_core::flags_any_set((*zv).u1.v.type_flags as ::core::ffi::c_int, IS_TYPE_COLLECTABLE))
        {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
    if ((*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        gc_possible_root(ref_0);
    }
}
unsafe extern "C" fn zend_extension_op_array_ctor_handler(
    mut extension: *mut zend_extension,
    mut op_array: *mut zend_op_array,
) {
    if (*extension).op_array_ctor.is_some() {
        (*extension)
            .op_array_ctor
            .expect("non-null function pointer")(op_array);
    }
}
unsafe extern "C" fn zend_extension_op_array_dtor_handler(
    mut extension: *mut zend_extension,
    mut op_array: *mut zend_op_array,
) {
    if (*extension).op_array_dtor.is_some() {
        (*extension)
            .op_array_dtor
            .expect("non-null function pointer")(op_array);
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_op_array(
    mut op_array: *mut zend_op_array,
    mut type_0: uint8_t,
    mut initial_ops_size: ::core::ffi::c_int,
) {
    (*op_array).type_0 = type_0;
    (*op_array).arg_flags[0 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*op_array).arg_flags[1 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*op_array).arg_flags[2 as ::core::ffi::c_int as usize] = 0 as uint8_t;
    (*op_array).refcount = (if 0 != 0 {
        if ::core::mem::size_of::<uint32_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<uint32_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(::core::mem::size_of::<uint32_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<uint32_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<uint32_t>() as size_t)
    }) as *mut uint32_t;
    *(*op_array).refcount = 1 as uint32_t;
    (*op_array).last = 0 as uint32_t;
    (*op_array).opcodes = (if 0 != 0 {
        if (initial_ops_size as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 8 as usize
        {
            _emalloc_8()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (initial_ops_size as usize)
            .wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (initial_ops_size as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_op>() as size_t),
            )
        } else {
            _emalloc_huge(
                (initial_ops_size as size_t)
                    .wrapping_mul(::core::mem::size_of::<zend_op>() as size_t),
            )
        }
    } else {
        _emalloc(
            (initial_ops_size as size_t).wrapping_mul(::core::mem::size_of::<zend_op>() as size_t),
        )
    }) as *mut zend_op;
    (*op_array).last_var = 0 as ::core::ffi::c_int;
    (*op_array).vars = ::core::ptr::null_mut::<*mut zend_string>();
    (*op_array).T = 0 as uint32_t;
    (*op_array).function_name = ::core::ptr::null_mut::<zend_string>();
    (*op_array).filename =
        zend_string_copy(zend_get_compiled_filename() as *mut zend_string) as *mut zend_string;
    (*op_array).doc_comment = ::core::ptr::null_mut::<zend_string>();
    (*op_array).attributes = ::core::ptr::null_mut::<HashTable>();
    (*op_array).arg_info = ::core::ptr::null_mut::<zend_arg_info>();
    (*op_array).num_args = 0 as uint32_t;
    (*op_array).required_num_args = 0 as uint32_t;
    (*op_array).scope = ::core::ptr::null_mut::<zend_class_entry>();
    (*op_array).prototype = ::core::ptr::null_mut::<zend_function>();
    (*op_array).prop_info = ::core::ptr::null::<zend_property_info>();
    (*op_array).live_range = ::core::ptr::null_mut::<zend_live_range>();
    (*op_array).try_catch_array = ::core::ptr::null_mut::<zend_try_catch_element>();
    (*op_array).last_live_range = 0 as ::core::ffi::c_int;
    (*op_array).static_variables = ::core::ptr::null_mut::<HashTable>();
    (*op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
    (*op_array).last_try_catch = 0 as ::core::ffi::c_int;
    (*op_array).fn_flags = 0 as uint32_t;
    (*op_array).last_literal = 0 as ::core::ffi::c_int;
    (*op_array).literals = ::core::ptr::null_mut::<zval>();
    (*op_array).num_dynamic_func_defs = 0 as uint32_t;
    (*op_array).dynamic_func_defs = ::core::ptr::null_mut::<*mut zend_op_array>();
    (*op_array).run_time_cache__ptr = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    (*op_array).cache_size = (zend_op_array_extension_handles as usize)
        .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
        as ::core::ffi::c_int;
    memset(
        &raw mut (*op_array).reserved as *mut *mut ::core::ffi::c_void as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (ZEND_MAX_RESERVED_RESOURCES as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
    );
    if crate::zend_type_core::flags_any_set(zend_extension_flags, ZEND_EXTENSIONS_HAVE_OP_ARRAY_CTOR as uint32_t) {
        zend_llist_apply_with_argument(
            &raw mut zend_extensions,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> ()>,
                llist_apply_with_arg_func_t,
            >(Some(
                zend_extension_op_array_ctor_handler
                    as unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> (),
            )),
            op_array as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn destroy_zend_function(mut function: *mut zend_function) {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    tmp.value.ptr = function as *mut ::core::ffi::c_void;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zend_function_dtor(&raw mut tmp);
}
#[no_mangle]
pub unsafe extern "C" fn zend_type_release(mut type_0: zend_type, mut persistent: bool) {
    if type_0.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut list_type: *mut zend_type = ::core::ptr::null_mut::<zend_type>();
        let mut _list: *mut zend_type =
            &raw mut (*(type_0.ptr as *mut zend_type_list)).types as *mut zend_type;
        let mut _end: *const zend_type =
            _list.offset((*(type_0.ptr as *mut zend_type_list)).num_types as isize);
        while _list < _end as *mut zend_type {
            list_type = _list;
            zend_type_release(*list_type, persistent);
            _list = _list.offset(1);
        }
        if !(type_0.type_mask & _ZEND_TYPE_ARENA_BIT as uint32_t != 0 as uint32_t) {
            if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                free(type_0.ptr as *mut zend_type_list as *mut ::core::ffi::c_void);
            } else {
                _efree(type_0.ptr as *mut zend_type_list as *mut ::core::ffi::c_void);
            };
        }
    } else if type_0.type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
        zend_string_release(type_0.ptr as *mut zend_string);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_free_internal_arg_info(mut function: *mut zend_internal_function) {
    if (*function).fn_flags & (ZEND_ACC_HAS_RETURN_TYPE | ZEND_ACC_HAS_TYPE_HINTS) as uint32_t != 0
        && crate::zend_type_core::ptr_is_present((*function).arg_info.is_null())
    {
        let mut i: uint32_t = 0;
        let mut num_args: uint32_t = (*function).num_args.wrapping_add(1 as uint32_t);
        let mut arg_info: *mut zend_internal_arg_info = (*function)
            .arg_info
            .offset(-(1 as ::core::ffi::c_int as isize));
        if crate::zend_type_core::flags_any_set((*function).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        i = 0 as uint32_t;
        while i < num_args {
            zend_type_release(
                (*arg_info.offset(i as isize)).type_0,
                1 as ::core::ffi::c_int != 0,
            );
            i = i.wrapping_add(1);
        }
        free(arg_info as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_function_dtor(mut zv: *mut zval) {
    let mut function: *mut zend_function = (*zv).value.ptr as *mut zend_function;
    if (*function).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        destroy_op_array(&raw mut (*function).op_array);
    } else {
        zend_string_release_ex(
            (*function).common.function_name as *mut zend_string,
            1 as ::core::ffi::c_int != 0,
        );
        if crate::zend_type_core::ptr_is_absent((*function).common.scope.is_null()) {
            zend_free_internal_arg_info(&raw mut (*function).internal_function);
            if crate::zend_type_core::ptr_is_present((*function).common.attributes.is_null()) {
                zend_hash_release((*function).common.attributes as *mut zend_array);
                (*function).common.attributes = ::core::ptr::null_mut::<HashTable>();
            }
        }
        if crate::zend_type_core::ptr_is_present((*function).common.doc_comment.is_null()) {
            zend_string_release_ex(
                (*function).common.doc_comment as *mut zend_string,
                1 as ::core::ffi::c_int != 0,
            );
            (*function).common.doc_comment = ::core::ptr::null_mut::<zend_string>();
        }
        if crate::zend_type_core::flags_are_clear((*function).common.fn_flags, ZEND_ACC_ARENA_ALLOCATED as uint32_t) {
            if 1 as ::core::ffi::c_int != 0 {
                free(function as *mut ::core::ffi::c_void);
            } else {
                _efree(function as *mut ::core::ffi::c_void);
            };
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_cleanup_internal_class_data(mut ce: *mut zend_class_entry) {
    if crate::zend_type_core::ptr_is_present((*ce).static_members_table__ptr.is_null())
        && !((if (*ce).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
        }) as *mut zval)
            .is_null()
    {
        let mut static_members: *mut zval = (if (*ce).static_members_table__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*ce).static_members_table__ptr as *mut ::core::ffi::c_void
        }) as *mut zval;
        let mut p: *mut zval = static_members;
        let mut end: *mut zval = p.offset((*ce).default_static_members_count as isize);
        if (*ce).static_members_table__ptr as uintptr_t & 1 as ::core::ffi::c_long as uintptr_t != 0
        {
            let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
                as *mut ::core::ffi::c_char)
                .offset((*ce).static_members_table__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void;
            *__p = ::core::ptr::null_mut::<::core::ffi::c_void>();
        } else {
            (*ce).static_members_table__ptr = ::core::ptr::null_mut::<zval>();
        }
        while p != end {
            if (zval_get_type(p) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                let mut prop_info: *mut zend_property_info =
                    ::core::ptr::null_mut::<zend_property_info>();
                let mut _source_list: *mut zend_property_info_source_list =
                    &raw mut (*(*p).value.ref_0).sources;
                let mut _prop: *mut *mut zend_property_info =
                    ::core::ptr::null_mut::<*mut zend_property_info>();
                let mut _end: *mut *mut zend_property_info =
                    ::core::ptr::null_mut::<*mut zend_property_info>();
                let mut _list: *mut zend_property_info_list =
                    ::core::ptr::null_mut::<zend_property_info_list>();
                if crate::zend_type_core::ptr_is_present((*_source_list).ptr.is_null()) {
                    if (*_source_list).list & 0x1 as ::core::ffi::c_int as uintptr_t != 0 {
                        _list = ((*_source_list).list & !(0x1 as ::core::ffi::c_int) as uintptr_t)
                            as *mut zend_property_info_list;
                        _prop = &raw mut (*_list).ptr as *mut *mut _zend_property_info
                            as *mut *mut zend_property_info;
                        _end = (&raw mut (*_list).ptr as *mut *mut _zend_property_info)
                            .offset((*_list).num as isize)
                            as *mut *mut zend_property_info;
                    } else {
                        _prop = &raw mut (*_source_list).ptr as *mut *mut zend_property_info;
                        _end = _prop.offset(1 as ::core::ffi::c_int as isize);
                    }
                    while _prop < _end {
                        prop_info = *_prop;
                        if (*prop_info).ce == ce
                            && p.offset_from(static_members) as ::core::ffi::c_long
                                == (*prop_info).offset as ::core::ffi::c_long
                        {
                            zend_ref_del_type_source(
                                &raw mut (*(*p).value.ref_0).sources,
                                prop_info,
                            );
                            break;
                        } else {
                            _prop = _prop.offset(1);
                        }
                    }
                }
            }
            i_zval_ptr_dtor(p as *mut zval);
            p = p.offset(1);
        }
        _efree(static_members as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn _destroy_zend_class_traits_info(mut ce: *mut zend_class_entry) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < (*ce).num_traits {
        zend_string_release_ex(
            (*(*ce).trait_names.offset(i as isize)).name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        zend_string_release_ex(
            (*(*ce).trait_names.offset(i as isize)).lc_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
        i = i.wrapping_add(1);
    }
    _efree((*ce).trait_names as *mut ::core::ffi::c_void);
    if crate::zend_type_core::ptr_is_present((*ce).trait_aliases.is_null()) {
        i = 0 as uint32_t;
        while !(*(*ce).trait_aliases.offset(i as isize)).is_null() {
            if !(**(*ce).trait_aliases.offset(i as isize))
                .trait_method
                .method_name
                .is_null()
            {
                zend_string_release_ex(
                    (**(*ce).trait_aliases.offset(i as isize))
                        .trait_method
                        .method_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if !(**(*ce).trait_aliases.offset(i as isize))
                .trait_method
                .class_name
                .is_null()
            {
                zend_string_release_ex(
                    (**(*ce).trait_aliases.offset(i as isize))
                        .trait_method
                        .class_name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            if !(**(*ce).trait_aliases.offset(i as isize)).alias.is_null() {
                zend_string_release_ex(
                    (**(*ce).trait_aliases.offset(i as isize)).alias as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            _efree(*(*ce).trait_aliases.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        _efree((*ce).trait_aliases as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present((*ce).trait_precedences.is_null()) {
        let mut j: uint32_t = 0;
        i = 0 as uint32_t;
        while !(*(*ce).trait_precedences.offset(i as isize)).is_null() {
            zend_string_release_ex(
                (**(*ce).trait_precedences.offset(i as isize))
                    .trait_method
                    .method_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            zend_string_release_ex(
                (**(*ce).trait_precedences.offset(i as isize))
                    .trait_method
                    .class_name as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
            j = 0 as uint32_t;
            while j < (**(*ce).trait_precedences.offset(i as isize)).num_excludes {
                zend_string_release_ex(
                    *(&raw mut (**(*ce).trait_precedences.offset(i as isize)).exclude_class_names
                        as *mut *mut zend_string)
                        .offset(j as isize) as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                j = j.wrapping_add(1);
            }
            _efree(*(*ce).trait_precedences.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        _efree((*ce).trait_precedences as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_cleanup_mutable_class_data(mut ce: *mut zend_class_entry) {
    let mut mutable_data: *mut zend_class_mutable_data =
        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
            .offset((*ce).mutable_data__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
    if crate::zend_type_core::ptr_is_present(mutable_data.is_null()) {
        let mut constants_table: *mut HashTable = ::core::ptr::null_mut::<HashTable>();
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        constants_table = (*mutable_data).constants_table;
        if crate::zend_type_core::ptr_is_present(constants_table.is_null()) && constants_table != &raw mut (*ce).constants_table {
            let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
            let mut __ht: *const HashTable = constants_table;
            let mut _p: *mut Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end: *const Bucket = (*__ht)
                .c2rust_unnamed
                .arData
                .offset((*__ht).nNumUsed as isize);
            while _p != _end as *mut Bucket {
                let mut _z: *mut zval = &raw mut (*_p).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z = (*_z).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    c = (*_z).value.ptr as *mut zend_class_constant;
                    if (*c).ce == ce || crate::zend_type_core::flags_any_set((*c).value.u2.constant_flags, CONST_OWNED as uint32_t)
                    {
                        zval_ptr_dtor_nogc(&raw mut (*c).value);
                    }
                }
                _p = _p.offset(1);
            }
            zend_hash_destroy(constants_table);
            (*mutable_data).constants_table = ::core::ptr::null_mut::<HashTable>();
        }
        p = (*mutable_data).default_properties_table as *mut zval;
        if crate::zend_type_core::ptr_is_present(p.is_null()) && p != (*ce).default_properties_table {
            let mut end: *mut zval = p.offset((*ce).default_properties_count as isize);
            while p < end {
                zval_ptr_dtor_nogc(p as *mut zval);
                p = p.offset(1);
            }
            (*mutable_data).default_properties_table = ::core::ptr::null_mut::<zval>();
        }
        if crate::zend_type_core::ptr_is_present((*mutable_data).backed_enum_table.is_null()) {
            zend_hash_release((*mutable_data).backed_enum_table as *mut zend_array);
            (*mutable_data).backed_enum_table = ::core::ptr::null_mut::<HashTable>();
        }
        let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
            as *mut ::core::ffi::c_char)
            .offset((*ce).mutable_data__ptr as intptr_t as isize)
            as *mut *mut ::core::ffi::c_void;
        *__p = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn destroy_zend_class(mut zv: *mut zval) {
    let mut prop_info: *mut zend_property_info = ::core::ptr::null_mut::<zend_property_info>();
    let mut ce: *mut zend_class_entry = (*zv).value.ptr as *mut zend_class_entry;
    let mut fn_0: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t) {
        return;
    }
    if ((*zv).u1.type_info == 14 as uint32_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        return;
    }
    if crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_FILE_CACHED as uint32_t) {
        let mut c: *mut zend_class_constant = ::core::ptr::null_mut::<zend_class_constant>();
        let mut p: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut end: *mut zval = ::core::ptr::null_mut::<zval>();
        let mut __ht: *const HashTable = &raw mut (*ce).constants_table;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                c = (*_z).value.ptr as *mut zend_class_constant;
                if (*c).ce == ce {
                    zval_ptr_dtor_nogc(&raw mut (*c).value);
                }
            }
            _p = _p.offset(1);
        }
        if crate::zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
            p = (*ce).default_properties_table as *mut zval;
            end = p.offset((*ce).default_properties_count as isize);
            while p < end {
                zval_ptr_dtor_nogc(p as *mut zval);
                p = p.offset(1);
            }
        }
        return;
    }
    (*ce).refcount -= 1;
    if (*ce).refcount > 0 as ::core::ffi::c_int {
        return;
    }
    match (*ce).type_0 as ::core::ffi::c_int {
        ZEND_USER_CLASS => {
            if crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_CACHED as uint32_t) {
                if crate::zend_type_core::ptr_is_present((*ce).c2rust_unnamed.parent_name.is_null())
                    && crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_RESOLVED_PARENT as uint32_t)
                {
                    zend_string_release_ex(
                        (*ce).c2rust_unnamed.parent_name as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                zend_string_release_ex(
                    (*ce).name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                zend_string_release_ex(
                    (*ce).info.user.filename as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
                if crate::zend_type_core::ptr_is_present((*ce).doc_comment.is_null()) {
                    zend_string_release_ex(
                        (*ce).doc_comment as *mut zend_string,
                        0 as ::core::ffi::c_int != 0,
                    );
                }
                if crate::zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
                    zend_hash_release((*ce).attributes as *mut zend_array);
                }
                if crate::zend_type_core::value_is_positive((*ce).num_interfaces)
                    && crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_RESOLVED_INTERFACES as uint32_t)
                {
                    let mut i: uint32_t = 0;
                    i = 0 as uint32_t;
                    while i < (*ce).num_interfaces {
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        zend_string_release_ex(
                            (*(*ce).c2rust_unnamed_1.interface_names.offset(i as isize)).lc_name
                                as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        i = i.wrapping_add(1);
                    }
                    _efree((*ce).c2rust_unnamed_1.interface_names as *mut ::core::ffi::c_void);
                }
                if crate::zend_type_core::value_is_positive((*ce).num_traits) {
                    _destroy_zend_class_traits_info(ce);
                }
            }
            if crate::zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
                let mut p_0: *mut zval = (*ce).default_properties_table as *mut zval;
                let mut end_0: *mut zval = p_0.offset((*ce).default_properties_count as isize);
                while p_0 != end_0 {
                    i_zval_ptr_dtor(p_0 as *mut zval);
                    p_0 = p_0.offset(1);
                }
                _efree((*ce).default_properties_table as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
                let mut p_1: *mut zval = (*ce).default_static_members_table as *mut zval;
                let mut end_1: *mut zval = p_1.offset((*ce).default_static_members_count as isize);
                while p_1 != end_1 {
                    i_zval_ptr_dtor(p_1 as *mut zval);
                    p_1 = p_1.offset(1);
                }
                _efree((*ce).default_static_members_table as *mut ::core::ffi::c_void);
            }
            let mut __ht_0: *const HashTable = &raw mut (*ce).properties_info;
            let mut _p_0: *mut Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_0: *const Bucket = (*__ht_0)
                .c2rust_unnamed
                .arData
                .offset((*__ht_0).nNumUsed as isize);
            while _p_0 != _end_0 as *mut Bucket {
                let mut _z_0: *mut zval = &raw mut (*_p_0).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_0 = (*_z_0).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    prop_info = (*_z_0).value.ptr as *mut zend_property_info;
                    if (*prop_info).ce == ce {
                        zend_string_release_ex(
                            (*prop_info).name as *mut zend_string,
                            0 as ::core::ffi::c_int != 0,
                        );
                        if crate::zend_type_core::ptr_is_present((*prop_info).doc_comment.is_null()) {
                            zend_string_release_ex(
                                (*prop_info).doc_comment as *mut zend_string,
                                0 as ::core::ffi::c_int != 0,
                            );
                        }
                        if crate::zend_type_core::ptr_is_present((*prop_info).attributes.is_null()) {
                            zend_hash_release((*prop_info).attributes as *mut zend_array);
                        }
                        zend_type_release((*prop_info).type_0, 0 as ::core::ffi::c_int != 0);
                        if crate::zend_type_core::ptr_is_present((*prop_info).hooks.is_null()) {
                            let mut i_0: uint32_t = 0 as uint32_t;
                            while i_0 < ZEND_PROPERTY_HOOK_COUNT as uint32_t {
                                if !(*(*prop_info).hooks.offset(i_0 as isize)).is_null() {
                                    destroy_op_array(
                                        &raw mut (**(*prop_info).hooks.offset(i_0 as isize))
                                            .op_array,
                                    );
                                }
                                i_0 = i_0.wrapping_add(1);
                            }
                        }
                    }
                }
                _p_0 = _p_0.offset(1);
            }
            zend_hash_destroy(&raw mut (*ce).properties_info);
            zend_hash_destroy(&raw mut (*ce).function_table);
            if zend_hash_num_elements(&raw mut (*ce).constants_table) != 0 {
                let mut c_0: *mut zend_class_constant =
                    ::core::ptr::null_mut::<zend_class_constant>();
                let mut __ht_1: *const HashTable = &raw mut (*ce).constants_table;
                let mut _p_1: *mut Bucket = (*__ht_1)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_1: *const Bucket = (*__ht_1)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_1).nNumUsed as isize);
                while _p_1 != _end_1 as *mut Bucket {
                    let mut _z_1: *mut zval = &raw mut (*_p_1).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_1) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_1 = (*_z_1).value.zv as *mut zval;
                    }
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_1) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        c_0 = (*_z_1).value.ptr as *mut zend_class_constant;
                        if (*c_0).ce == ce
                            || crate::zend_type_core::flags_any_set((*c_0).value.u2.constant_flags, CONST_OWNED as uint32_t)
                        {
                            zval_ptr_dtor_nogc(&raw mut (*c_0).value);
                            if crate::zend_type_core::ptr_is_present((*c_0).doc_comment.is_null()) {
                                zend_string_release_ex(
                                    (*c_0).doc_comment as *mut zend_string,
                                    0 as ::core::ffi::c_int != 0,
                                );
                            }
                            if crate::zend_type_core::ptr_is_present((*c_0).attributes.is_null()) {
                                zend_hash_release((*c_0).attributes as *mut zend_array);
                            }
                        }
                    }
                    _p_1 = _p_1.offset(1);
                }
            }
            zend_hash_destroy(&raw mut (*ce).constants_table);
            if crate::zend_type_core::value_is_positive((*ce).num_interfaces)
                && crate::zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_RESOLVED_INTERFACES as uint32_t)
            {
                _efree((*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).backed_enum_table.is_null()) {
                zend_hash_release((*ce).backed_enum_table as *mut zend_array);
            }
        }
        ZEND_INTERNAL_CLASS => {
            if crate::zend_type_core::ptr_is_present((*ce).doc_comment.is_null()) {
                zend_string_release_ex(
                    (*ce).doc_comment as *mut zend_string,
                    1 as ::core::ffi::c_int != 0,
                );
            }
            if crate::zend_type_core::ptr_is_present((*ce).backed_enum_table.is_null()) {
                zend_hash_release((*ce).backed_enum_table as *mut zend_array);
            }
            if crate::zend_type_core::ptr_is_present((*ce).default_properties_table.is_null()) {
                let mut p_2: *mut zval = (*ce).default_properties_table as *mut zval;
                let mut end_2: *mut zval = p_2.offset((*ce).default_properties_count as isize);
                while p_2 != end_2 {
                    zval_internal_ptr_dtor(p_2 as *mut zval);
                    p_2 = p_2.offset(1);
                }
                free((*ce).default_properties_table as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).default_static_members_table.is_null()) {
                let mut p_3: *mut zval = (*ce).default_static_members_table as *mut zval;
                let mut end_3: *mut zval = p_3.offset((*ce).default_static_members_count as isize);
                while p_3 != end_3 {
                    zval_internal_ptr_dtor(p_3 as *mut zval);
                    p_3 = p_3.offset(1);
                }
                free((*ce).default_static_members_table as *mut ::core::ffi::c_void);
            }
            let mut __ht_2: *const HashTable = &raw mut (*ce).properties_info;
            let mut _p_2: *mut Bucket = (*__ht_2)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_2: *const Bucket = (*__ht_2)
                .c2rust_unnamed
                .arData
                .offset((*__ht_2).nNumUsed as isize);
            while _p_2 != _end_2 as *mut Bucket {
                let mut _z_2: *mut zval = &raw mut (*_p_2).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_2) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_2 = (*_z_2).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_2) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    prop_info = (*_z_2).value.ptr as *mut zend_property_info;
                    if (*prop_info).ce == ce {
                        zend_string_release((*prop_info).name as *mut zend_string);
                        zend_type_release((*prop_info).type_0, 1 as ::core::ffi::c_int != 0);
                        if crate::zend_type_core::ptr_is_present((*prop_info).attributes.is_null()) {
                            zend_hash_release((*prop_info).attributes as *mut zend_array);
                        }
                        free(prop_info as *mut ::core::ffi::c_void);
                    }
                }
                _p_2 = _p_2.offset(1);
            }
            zend_hash_destroy(&raw mut (*ce).properties_info);
            zend_string_release_ex((*ce).name as *mut zend_string, 1 as ::core::ffi::c_int != 0);
            let mut __ht_3: *const HashTable = &raw mut (*ce).function_table;
            let mut _p_3: *mut Bucket = (*__ht_3)
                .c2rust_unnamed
                .arData
                .offset(0 as ::core::ffi::c_int as isize);
            let mut _end_3: *const Bucket = (*__ht_3)
                .c2rust_unnamed
                .arData
                .offset((*__ht_3).nNumUsed as isize);
            while _p_3 != _end_3 as *mut Bucket {
                let mut _z_3: *mut zval = &raw mut (*_p_3).val;
                if 0 as ::core::ffi::c_int != 0
                    && zval_get_type(_z_3) as ::core::ffi::c_int == IS_INDIRECT
                {
                    _z_3 = (*_z_3).value.zv as *mut zval;
                }
                if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_3) as ::core::ffi::c_int))
                    as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0)
                {
                    fn_0 = (*_z_3).value.ptr as *mut zend_function;
                    if (*fn_0).common.scope == ce {
                        if (*fn_0).common.fn_flags
                            & (ZEND_ACC_HAS_RETURN_TYPE | ZEND_ACC_HAS_TYPE_HINTS) as uint32_t
                            != 0
                        {
                            zend_free_internal_arg_info(&raw mut (*fn_0).internal_function);
                        }
                        if crate::zend_type_core::ptr_is_present((*fn_0).common.attributes.is_null()) {
                            zend_hash_release((*fn_0).common.attributes as *mut zend_array);
                            (*fn_0).common.attributes = ::core::ptr::null_mut::<HashTable>();
                        }
                    }
                }
                _p_3 = _p_3.offset(1);
            }
            zend_hash_destroy(&raw mut (*ce).function_table);
            if zend_hash_num_elements(&raw mut (*ce).constants_table) != 0 {
                let mut c_1: *mut zend_class_constant =
                    ::core::ptr::null_mut::<zend_class_constant>();
                let mut __ht_4: *const HashTable = &raw mut (*ce).constants_table;
                let mut _p_4: *mut Bucket = (*__ht_4)
                    .c2rust_unnamed
                    .arData
                    .offset(0 as ::core::ffi::c_int as isize);
                let mut _end_4: *const Bucket = (*__ht_4)
                    .c2rust_unnamed
                    .arData
                    .offset((*__ht_4).nNumUsed as isize);
                while _p_4 != _end_4 as *mut Bucket {
                    let mut _z_4: *mut zval = &raw mut (*_p_4).val;
                    if 0 as ::core::ffi::c_int != 0
                        && zval_get_type(_z_4) as ::core::ffi::c_int == IS_INDIRECT
                    {
                        _z_4 = (*_z_4).value.zv as *mut zval;
                    }
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z_4) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        c_1 = (*_z_4).value.ptr as *mut zend_class_constant;
                        if (*c_1).ce == ce {
                            if zval_get_type(&raw mut (*c_1).value) as ::core::ffi::c_int
                                == IS_CONSTANT_AST
                            {
                                free((*c_1).value.value.ast as *mut ::core::ffi::c_void);
                            } else {
                                zval_internal_ptr_dtor(&raw mut (*c_1).value);
                            }
                            if crate::zend_type_core::ptr_is_present((*c_1).doc_comment.is_null()) {
                                zend_string_release_ex(
                                    (*c_1).doc_comment as *mut zend_string,
                                    1 as ::core::ffi::c_int != 0,
                                );
                            }
                            if crate::zend_type_core::ptr_is_present((*c_1).attributes.is_null()) {
                                zend_hash_release((*c_1).attributes as *mut zend_array);
                            }
                        }
                        free(c_1 as *mut ::core::ffi::c_void);
                    }
                    _p_4 = _p_4.offset(1);
                }
                zend_hash_destroy(&raw mut (*ce).constants_table);
            }
            if crate::zend_type_core::ptr_is_present((*ce).iterator_funcs_ptr.is_null()) {
                free((*ce).iterator_funcs_ptr as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).arrayaccess_funcs_ptr.is_null()) {
                free((*ce).arrayaccess_funcs_ptr as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::value_is_positive((*ce).num_interfaces) {
                free((*ce).c2rust_unnamed_1.interfaces as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).properties_info_table.is_null()) {
                free((*ce).properties_info_table as *mut ::core::ffi::c_void);
            }
            if crate::zend_type_core::ptr_is_present((*ce).attributes.is_null()) {
                zend_hash_release((*ce).attributes as *mut zend_array);
            }
            free(ce as *mut ::core::ffi::c_void);
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_class_add_ref(mut zv: *mut zval) {
    let mut ce: *mut zend_class_entry = (*zv).value.ptr as *mut zend_class_entry;
    if zval_get_type(zv) as ::core::ffi::c_int != IS_ALIAS_PTR
        && crate::zend_type_core::flags_are_clear((*ce).ce_flags, ZEND_ACC_IMMUTABLE as uint32_t)
    {
        (*ce).refcount += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_destroy_static_vars(mut op_array: *mut zend_op_array) {
    if crate::zend_type_core::ptr_is_present((*op_array).static_variables_ptr__ptr.is_null()) {
        let mut ht: *mut HashTable = (if (*op_array).static_variables_ptr__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*op_array).static_variables_ptr__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*op_array).static_variables_ptr__ptr as *mut ::core::ffi::c_void
        }) as *mut HashTable;
        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
            zend_array_destroy(ht);
            if (*op_array).static_variables_ptr__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                let mut __p: *mut *mut ::core::ffi::c_void = (compiler_globals.map_ptr_base
                    as *mut ::core::ffi::c_char)
                    .offset((*op_array).static_variables_ptr__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void;
                *__p = ::core::ptr::null_mut::<::core::ffi::c_void>();
            } else {
                (*op_array).static_variables_ptr__ptr = ::core::ptr::null_mut::<HashTable>();
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn destroy_op_array(mut op_array: *mut zend_op_array) {
    let mut i: uint32_t = 0;
    if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HEAP_RT_CACHE as uint32_t)
        && crate::zend_type_core::ptr_is_present((*op_array).run_time_cache__ptr.is_null())
    {
        _efree((*op_array).run_time_cache__ptr as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).function_name.is_null()) {
        zend_string_release_ex(
            (*op_array).function_name as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if crate::zend_type_core::ptr_is_absent((*op_array).refcount.is_null()) || {
        *(*op_array).refcount = (*(*op_array).refcount).wrapping_sub(1);
        *(*op_array).refcount > 0 as uint32_t
    } {
        return;
    }
    if 0 != 0 {
        if ::core::mem::size_of::<uint32_t>() as usize <= 8 as usize {
            _efree_8((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 16 as usize {
            _efree_16((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 24 as usize {
            _efree_24((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 32 as usize {
            _efree_32((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 40 as usize {
            _efree_40((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 48 as usize {
            _efree_48((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 56 as usize {
            _efree_56((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 64 as usize {
            _efree_64((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 80 as usize {
            _efree_80((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 96 as usize {
            _efree_96((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 112 as usize {
            _efree_112((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 128 as usize {
            _efree_128((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 160 as usize {
            _efree_160((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 192 as usize {
            _efree_192((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 224 as usize {
            _efree_224((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 256 as usize {
            _efree_256((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 320 as usize {
            _efree_320((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 384 as usize {
            _efree_384((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 448 as usize {
            _efree_448((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 512 as usize {
            _efree_512((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 640 as usize {
            _efree_640((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 768 as usize {
            _efree_768((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 896 as usize {
            _efree_896((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1024 as usize {
            _efree_1024((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1280 as usize {
            _efree_1280((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1536 as usize {
            _efree_1536((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 1792 as usize {
            _efree_1792((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2048 as usize {
            _efree_2048((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 2560 as usize {
            _efree_2560((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= 3072 as usize {
            _efree_3072((*op_array).refcount as *mut ::core::ffi::c_void);
        } else if ::core::mem::size_of::<uint32_t>() as usize <= ZEND_MM_MAX_LARGE_SIZE {
            _efree_large(
                (*op_array).refcount as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<uint32_t>() as size_t,
            );
        } else {
            _efree_huge(
                (*op_array).refcount as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<uint32_t>() as size_t,
            );
        }
    } else {
        _efree((*op_array).refcount as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).vars.is_null()) {
        i = (*op_array).last_var as uint32_t;
        while crate::zend_type_core::value_is_positive(i) {
            i = i.wrapping_sub(1);
            zend_string_release_ex(
                *(*op_array).vars.offset(i as isize) as *mut zend_string,
                0 as ::core::ffi::c_int != 0,
            );
        }
        _efree((*op_array).vars as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_PTR_OPS as uint32_t)
        && crate::zend_type_core::ptr_is_absent((*op_array).function_name.is_null())
    {
        let mut op: *mut zend_op = (*op_array).opcodes as *mut zend_op;
        let mut end: *mut zend_op = op.offset((*op_array).last as isize);
        while op < end {
            if (*op).opcode as ::core::ffi::c_int == ZEND_DECLARE_ATTRIBUTED_CONST {
                let mut attributes: *mut HashTable = (*((op.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char)
                    .offset(
                        (*op.offset(1 as ::core::ffi::c_int as isize)).op1.constant as int32_t
                            as isize,
                    ) as *mut zval))
                    .value
                    .ptr as *mut HashTable;
                zend_hash_release(attributes as *mut zend_array);
            }
            op = op.offset(1);
        }
    }
    if crate::zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        let mut literal: *mut zval = (*op_array).literals;
        let mut end_0: *mut zval = literal.offset((*op_array).last_literal as isize);
        while literal < end_0 {
            zval_ptr_dtor_nogc(literal as *mut zval);
            literal = literal.offset(1);
        }
        if crate::zend_type_core::value_is_nonzero(ZEND_USE_ABS_CONST_ADDR)
            || crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t)
        {
            _efree((*op_array).literals as *mut ::core::ffi::c_void);
        }
    }
    _efree((*op_array).opcodes as *mut ::core::ffi::c_void);
    zend_string_release_ex(
        (*op_array).filename as *mut zend_string,
        0 as ::core::ffi::c_int != 0,
    );
    if crate::zend_type_core::ptr_is_present((*op_array).doc_comment.is_null()) {
        zend_string_release_ex(
            (*op_array).doc_comment as *mut zend_string,
            0 as ::core::ffi::c_int != 0,
        );
    }
    if crate::zend_type_core::ptr_is_present((*op_array).attributes.is_null()) {
        zend_hash_release((*op_array).attributes as *mut zend_array);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).live_range.is_null()) {
        _efree((*op_array).live_range as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).try_catch_array.is_null()) {
        _efree((*op_array).try_catch_array as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::flags_any_set(zend_extension_flags, ZEND_EXTENSIONS_HAVE_OP_ARRAY_DTOR as uint32_t) {
        if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_DONE_PASS_TWO as uint32_t) {
            zend_llist_apply_with_argument(
                &raw mut zend_extensions,
                ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> ()>,
                    llist_apply_with_arg_func_t,
                >(Some(
                    zend_extension_op_array_dtor_handler
                        as unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> (),
                )),
                op_array as *mut ::core::ffi::c_void,
            );
        }
    }
    if crate::zend_type_core::ptr_is_present((*op_array).arg_info.is_null()) {
        let mut num_args: uint32_t = (*op_array).num_args;
        let mut arg_info: *mut zend_arg_info = (*op_array).arg_info;
        if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_RETURN_TYPE as uint32_t) {
            arg_info = arg_info.offset(-1);
            num_args = num_args.wrapping_add(1);
        }
        if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_VARIADIC as uint32_t) {
            num_args = num_args.wrapping_add(1);
        }
        i = 0 as uint32_t;
        while i < num_args {
            if !(*arg_info.offset(i as isize)).name.is_null() {
                zend_string_release_ex(
                    (*arg_info.offset(i as isize)).name as *mut zend_string,
                    0 as ::core::ffi::c_int != 0,
                );
            }
            zend_type_release(
                (*arg_info.offset(i as isize)).type_0,
                0 as ::core::ffi::c_int != 0,
            );
            i = i.wrapping_add(1);
        }
        _efree(arg_info as *mut ::core::ffi::c_void);
    }
    if crate::zend_type_core::ptr_is_present((*op_array).static_variables.is_null()) {
        zend_array_destroy((*op_array).static_variables);
    }
    if crate::zend_type_core::value_is_nonzero((*op_array).num_dynamic_func_defs) {
        i = 0 as uint32_t;
        while i < (*op_array).num_dynamic_func_defs {
            destroy_op_array(*(*op_array).dynamic_func_defs.offset(i as isize));
            i = i.wrapping_add(1);
        }
        _efree((*op_array).dynamic_func_defs as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn zend_update_extended_stmts(mut op_array: *mut zend_op_array) {
    let mut opline: *mut zend_op = (*op_array).opcodes as *mut zend_op;
    let mut end: *mut zend_op = opline.offset((*op_array).last as isize);
    while opline < end {
        if (*opline).opcode as ::core::ffi::c_int == ZEND_EXT_STMT {
            if opline.offset(1 as ::core::ffi::c_int as isize) < end {
                if (*opline.offset(1 as ::core::ffi::c_int as isize)).opcode as ::core::ffi::c_int
                    == ZEND_EXT_STMT
                {
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    opline = opline.offset(1);
                    continue;
                } else if opline.offset(1 as ::core::ffi::c_int as isize) < end {
                    (*opline).lineno = (*opline.offset(1 as ::core::ffi::c_int as isize)).lineno;
                }
            } else {
                (*opline).opcode = ZEND_NOP as uint8_t;
            }
        }
        opline = opline.offset(1);
    }
}
unsafe extern "C" fn zend_extension_op_array_handler(
    mut extension: *mut zend_extension,
    mut op_array: *mut zend_op_array,
) {
    if (*extension).op_array_handler.is_some() {
        (*extension)
            .op_array_handler
            .expect("non-null function pointer")(op_array);
    }
}
unsafe extern "C" fn zend_check_finally_breakout(
    mut op_array: *mut zend_op_array,
    mut op_num: uint32_t,
    mut dst_num: uint32_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*op_array).last_try_catch {
        if !((*(*op_array).try_catch_array.offset(i as isize)).finally_op == 0) {
            if (op_num < (*(*op_array).try_catch_array.offset(i as isize)).finally_op
                || op_num >= (*(*op_array).try_catch_array.offset(i as isize)).finally_end)
                && (dst_num >= (*(*op_array).try_catch_array.offset(i as isize)).finally_op
                    && dst_num <= (*(*op_array).try_catch_array.offset(i as isize)).finally_end)
            {
                compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
                compiler_globals.active_op_array = op_array;
                compiler_globals.zend_lineno =
                    (*(*op_array).opcodes.offset(op_num as isize)).lineno as ::core::ffi::c_int;
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"jump into a finally block is disallowed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else if op_num >= (*(*op_array).try_catch_array.offset(i as isize)).finally_op
                && op_num <= (*(*op_array).try_catch_array.offset(i as isize)).finally_end
                && (dst_num > (*(*op_array).try_catch_array.offset(i as isize)).finally_end
                    || dst_num < (*(*op_array).try_catch_array.offset(i as isize)).finally_op)
            {
                compiler_globals.in_compilation = 1 as ::core::ffi::c_int != 0;
                compiler_globals.active_op_array = op_array;
                compiler_globals.zend_lineno =
                    (*(*op_array).opcodes.offset(op_num as isize)).lineno as ::core::ffi::c_int;
                zend_error_noreturn(
                    E_COMPILE_ERROR,
                    b"jump out of a finally block is disallowed\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn zend_get_brk_cont_target(mut opline: *const zend_op) -> uint32_t {
    let mut nest_levels: ::core::ffi::c_int = (*opline).op2.num as ::core::ffi::c_int;
    let mut array_offset: ::core::ffi::c_int = (*opline).op1.num as ::core::ffi::c_int;
    let mut jmp_to: *mut zend_brk_cont_element = ::core::ptr::null_mut::<zend_brk_cont_element>();
    loop {
        jmp_to = compiler_globals
            .context
            .brk_cont_array
            .offset(array_offset as isize) as *mut zend_brk_cont_element;
        if nest_levels > 1 as ::core::ffi::c_int {
            array_offset = (*jmp_to).parent;
        }
        nest_levels -= 1;
        if !(nest_levels > 0 as ::core::ffi::c_int) {
            break;
        }
    }
    return (if (*opline).opcode as ::core::ffi::c_int == ZEND_BRK {
        (*jmp_to).brk
    } else {
        (*jmp_to).cont
    }) as uint32_t;
}
unsafe extern "C" fn emit_live_range_raw(
    mut op_array: *mut zend_op_array,
    mut var_num: uint32_t,
    mut kind: uint32_t,
    mut start: uint32_t,
    mut end: uint32_t,
) {
    let mut range: *mut zend_live_range = ::core::ptr::null_mut::<zend_live_range>();
    (*op_array).last_live_range += 1;
    (*op_array).live_range = _erealloc(
        (*op_array).live_range as *mut ::core::ffi::c_void,
        (::core::mem::size_of::<zend_live_range>() as size_t)
            .wrapping_mul((*op_array).last_live_range as size_t),
    ) as *mut zend_live_range;
    range = (*op_array)
        .live_range
        .offset(((*op_array).last_live_range - 1 as ::core::ffi::c_int) as isize)
        as *mut zend_live_range;
    (*range).var = (((*op_array).last_var as uint32_t)
        .wrapping_add(var_num)
        .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t) as usize)
        .wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
    (*range).var |= kind;
    (*range).start = start;
    (*range).end = end;
}
unsafe extern "C" fn emit_live_range(
    mut op_array: *mut zend_op_array,
    mut var_num: uint32_t,
    mut start: uint32_t,
    mut end: uint32_t,
    mut needs_live_range: zend_needs_live_range_cb,
) {
    let mut def_opline: *mut zend_op = (*op_array).opcodes.offset(start as isize) as *mut zend_op;
    let mut orig_def_opline: *mut zend_op = def_opline;
    let mut use_opline: *mut zend_op = (*op_array).opcodes.offset(end as isize) as *mut zend_op;
    let mut kind: uint32_t = 0;
    let mut current_block_47: u64;
    match (*def_opline).opcode as ::core::ffi::c_int {
        ZEND_ADD_ARRAY_ELEMENT | ZEND_ADD_ARRAY_UNPACK | ZEND_ROPE_ADD => {
            unreachable!();
        }
        ZEND_JMPZ_EX
        | ZEND_JMPNZ_EX
        | ZEND_BOOL
        | ZEND_BOOL_NOT
        | ZEND_FETCH_CLASS
        | ZEND_DECLARE_ANON_CLASS
        | ZEND_FAST_CALL => return,
        ZEND_BEGIN_SILENCE => {
            kind = ZEND_LIVE_SILENCE as uint32_t;
            start = start.wrapping_add(1);
            current_block_47 = 1724319918354933278;
        }
        ZEND_ROPE_INIT => {
            kind = ZEND_LIVE_ROPE as uint32_t;
            def_opline = def_opline.offset(-1);
            current_block_47 = 1724319918354933278;
        }
        ZEND_FE_RESET_R | ZEND_FE_RESET_RW => {
            kind = ZEND_LIVE_LOOP as uint32_t;
            start = start.wrapping_add(1);
            current_block_47 = 1724319918354933278;
        }
        ZEND_NEW => {
            let mut level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut orig_start: uint32_t = start;
            while def_opline.offset(1 as ::core::ffi::c_int as isize) < use_opline {
                def_opline = def_opline.offset(1);
                start = start.wrapping_add(1);
                match (*def_opline).opcode as ::core::ffi::c_int {
                    ZEND_INIT_FCALL
                    | ZEND_INIT_FCALL_BY_NAME
                    | ZEND_INIT_NS_FCALL_BY_NAME
                    | ZEND_INIT_DYNAMIC_CALL
                    | ZEND_INIT_USER_CALL
                    | ZEND_INIT_METHOD_CALL
                    | ZEND_INIT_STATIC_METHOD_CALL
                    | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL
                    | ZEND_NEW => {
                        level += 1;
                    }
                    ZEND_DO_FCALL | ZEND_DO_FCALL_BY_NAME | ZEND_DO_ICALL | ZEND_DO_UCALL => {
                        if level == 0 as ::core::ffi::c_int {
                            break;
                        }
                        level -= 1;
                    }
                    _ => {}
                }
            }
            emit_live_range_raw(
                op_array,
                var_num,
                ZEND_LIVE_NEW as uint32_t,
                orig_start.wrapping_add(1 as uint32_t),
                start.wrapping_add(1 as uint32_t),
            );
            if start.wrapping_add(1 as uint32_t) == end {
                return;
            }
            current_block_47 = 205570505453830864;
        }
        ZEND_COPY_TMP => {
            let mut rt_var_num: uint32_t = (((*op_array).last_var as uint32_t)
                .wrapping_add(var_num)
                .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
            if needs_live_range.is_some()
                && !needs_live_range.expect("non-null function pointer")(
                    op_array,
                    orig_def_opline as *mut zend_op,
                )
            {
                return;
            }
            kind = ZEND_LIVE_TMPVAR as uint32_t;
            if (*use_opline).opcode as ::core::ffi::c_int != ZEND_FREE {
                start = start.wrapping_add(1);
            } else {
                let mut block_start_op: *mut zend_op = use_opline;
                while (*block_start_op.offset(-(1 as ::core::ffi::c_int as isize))).opcode
                    as ::core::ffi::c_int
                    == ZEND_FREE
                {
                    block_start_op = block_start_op.offset(-1);
                }
                start = block_start_op.offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as uint32_t;
                if start != end {
                    emit_live_range_raw(op_array, var_num, kind, start, end);
                }
                loop {
                    use_opline = use_opline.offset(-1);
                    if (*use_opline).opcode as ::core::ffi::c_int == ZEND_COPY_TMP
                        && (*use_opline).result.var == rt_var_num
                    {
                        start = def_opline
                            .offset(1 as ::core::ffi::c_int as isize)
                            .offset_from((*op_array).opcodes)
                            as ::core::ffi::c_long as uint32_t;
                        emit_live_range_raw(op_array, var_num, kind, start, end);
                        return;
                    }
                    if (*use_opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
                        && (*use_opline).op1.var == rt_var_num
                        || (*use_opline).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
                            && (*use_opline).op2.var == rt_var_num
                    {
                        break;
                    }
                }
                start = def_opline
                    .offset(1 as ::core::ffi::c_int as isize)
                    .offset_from((*op_array).opcodes) as ::core::ffi::c_long
                    as uint32_t;
                end =
                    use_opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t;
                emit_live_range_raw(op_array, var_num, kind, start, end);
                return;
            }
            current_block_47 = 1724319918354933278;
        }
        _ => {
            current_block_47 = 205570505453830864;
        }
    }
    match current_block_47 {
        205570505453830864 => {
            start = start.wrapping_add(1);
            kind = ZEND_LIVE_TMPVAR as uint32_t;
            if needs_live_range.is_some()
                && !needs_live_range.expect("non-null function pointer")(
                    op_array,
                    orig_def_opline as *mut zend_op,
                )
            {
                return;
            }
        }
        _ => {}
    }
    emit_live_range_raw(op_array, var_num, kind, start, end);
}
unsafe extern "C" fn is_fake_def(mut opline: *mut zend_op) -> bool {
    return (*opline).opcode as ::core::ffi::c_int == ZEND_ROPE_ADD
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ADD_ARRAY_ELEMENT
        || (*opline).opcode as ::core::ffi::c_int == ZEND_ADD_ARRAY_UNPACK;
}
unsafe extern "C" fn keeps_op1_alive(mut opline: *mut zend_op) -> bool {
    if (*opline).opcode as ::core::ffi::c_int == ZEND_CASE
        || (*opline).opcode as ::core::ffi::c_int == ZEND_CASE_STRICT
        || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
        || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
        || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
        || (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH_ERROR
        || (*opline).opcode as ::core::ffi::c_int == ZEND_FETCH_LIST_R
        || (*opline).opcode as ::core::ffi::c_int == ZEND_FETCH_LIST_W
        || (*opline).opcode as ::core::ffi::c_int == ZEND_COPY_TMP
        || (*opline).opcode as ::core::ffi::c_int == ZEND_EXT_STMT
    {
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn cmp_live_range(
    mut a: *const zend_live_range,
    mut b: *const zend_live_range,
) -> ::core::ffi::c_int {
    return (*a).start.wrapping_sub((*b).start) as ::core::ffi::c_int;
}
unsafe extern "C" fn swap_live_range(mut a: *mut zend_live_range, mut b: *mut zend_live_range) {
    let mut tmp: uint32_t = 0;
    tmp = (*a).var;
    (*a).var = (*b).var;
    (*b).var = tmp;
    tmp = (*a).start;
    (*a).start = (*b).start;
    (*b).start = tmp;
    tmp = (*a).end;
    (*a).end = (*b).end;
    (*b).end = tmp;
}
unsafe extern "C" fn zend_calc_live_ranges(
    mut op_array: *mut zend_op_array,
    mut needs_live_range: zend_needs_live_range_cb,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut opnum: uint32_t = (*op_array).last;
    let mut opline: *mut zend_op = (*op_array).opcodes.offset(opnum as isize) as *mut zend_op;
    let mut use_heap: bool = false;
    let mut var_offset: uint32_t = (*op_array).last_var as uint32_t;
    use_heap = ((::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).T as usize)
        > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0;
    let mut last_use: *mut uint32_t = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
        if 0 != 0 {
            if (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).T as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul((*op_array).T as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).T as size_t),
                )
            } else {
                _emalloc_huge(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).T as size_t),
                )
            }
        } else {
            _emalloc(
                (::core::mem::size_of::<uint32_t>() as size_t)
                    .wrapping_mul((*op_array).T as size_t),
            )
        }
    } else {
        alloca_allocations.push(::std::vec::from_elem(
            0,
            (::core::mem::size_of::<uint32_t>() as usize).wrapping_mul((*op_array).T as usize)
                as usize,
        ));
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
    }) as *mut uint32_t;
    memset(
        last_use as *mut ::core::ffi::c_void,
        -(1 as ::core::ffi::c_int),
        (::core::mem::size_of::<uint32_t>() as size_t).wrapping_mul((*op_array).T as size_t),
    );
    while crate::zend_type_core::value_is_positive(opnum) {
        opnum = opnum.wrapping_sub(1);
        opline = opline.offset(-1);
        if (*opline).opcode as ::core::ffi::c_int == ZEND_SEPARATE {
            continue;
        }
        if (*opline).result_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0
            && !is_fake_def(opline)
        {
            let mut var_num: uint32_t = (((*opline).result.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                as uint32_t)
                .wrapping_sub(var_offset);
            if (*last_use.offset(var_num as isize) != -(1 as ::core::ffi::c_int) as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if opnum.wrapping_add(1 as uint32_t) != *last_use.offset(var_num as isize) {
                    let mut num: uint32_t = 0;
                    num = opnum;
                    emit_live_range(
                        op_array,
                        var_num,
                        num,
                        *last_use.offset(var_num as isize),
                        needs_live_range,
                    );
                }
                *last_use.offset(var_num as isize) = -(1 as ::core::ffi::c_int) as uint32_t;
            }
        }
        if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
            let mut var_num_0: uint32_t = (((*opline).op1.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                as uint32_t)
                .wrapping_sub(var_offset);
            if (*last_use.offset(var_num_0 as isize) == -(1 as ::core::ffi::c_int) as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if !keeps_op1_alive(opline) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                    *last_use.offset(var_num_0 as isize) = opnum.wrapping_sub(
                        ((*opline).opcode as ::core::ffi::c_int == ZEND_OP_DATA)
                            as ::core::ffi::c_int as uint32_t,
                    );
                }
            } else if ((*opline).opcode as ::core::ffi::c_int == ZEND_FREE
                || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FREE)
                && crate::zend_type_core::flags_any_set((*opline).extended_value, ZEND_FREE_ON_RETURN as uint32_t)
            {
                let mut jump_offset: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
                while ((*opline.offset(jump_offset as isize)).opcode as ::core::ffi::c_int
                    == ZEND_FREE
                    || (*opline.offset(jump_offset as isize)).opcode as ::core::ffi::c_int
                        == ZEND_FE_FREE)
                    && crate::zend_type_core::flags_any_set((*opline.offset(jump_offset as isize)).extended_value, ZEND_FREE_ON_RETURN as uint32_t)
                {
                    jump_offset += 1;
                }
                if (*opline.offset(jump_offset as isize)).opcode as ::core::ffi::c_int
                    == ZEND_VERIFY_RETURN_TYPE
                {
                    jump_offset += 1;
                }
                let mut opnum_last_use: uint32_t = *last_use.offset(var_num_0 as isize);
                let mut opline_last_use: *mut zend_op =
                    (*op_array).opcodes.offset(opnum_last_use as isize);
                if opnum
                    .wrapping_add(jump_offset as uint32_t)
                    .wrapping_add(1 as uint32_t)
                    != opnum_last_use
                {
                    emit_live_range_raw(
                        op_array,
                        var_num_0,
                        (if (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FREE {
                            ZEND_LIVE_LOOP
                        } else {
                            ZEND_LIVE_TMPVAR
                        }) as uint32_t,
                        opnum
                            .wrapping_add(jump_offset as uint32_t)
                            .wrapping_add(1 as uint32_t),
                        opnum_last_use,
                    );
                }
                *last_use.offset(var_num_0 as isize) = opnum;
                (*opline).op2.opline_num = opnum_last_use.wrapping_sub(opnum);
                if crate::zend_type_core::flags_any_set((*opline_last_use).extended_value, ZEND_FREE_ON_RETURN as uint32_t) {
                    (*opline).op2.opline_num = (*opline)
                        .op2
                        .opline_num
                        .wrapping_add((*opline_last_use).op2.opline_num);
                }
            }
        }
        if (*opline).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
            let mut var_num_1: uint32_t = (((*opline).op2.var as usize)
                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                as uint32_t)
                .wrapping_sub(var_offset);
            if ((*opline).opcode as ::core::ffi::c_int == 78 as ::core::ffi::c_int
                || (*opline).opcode as ::core::ffi::c_int == 126 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                if *last_use.offset(var_num_1 as isize) != -(1 as ::core::ffi::c_int) as uint32_t {
                    if opnum.wrapping_add(1 as uint32_t) != *last_use.offset(var_num_1 as isize) {
                        emit_live_range(
                            op_array,
                            var_num_1,
                            opnum,
                            *last_use.offset(var_num_1 as isize),
                            needs_live_range,
                        );
                    }
                    *last_use.offset(var_num_1 as isize) = -(1 as ::core::ffi::c_int) as uint32_t;
                }
            } else if (*last_use.offset(var_num_1 as isize)
                == -(1 as ::core::ffi::c_int) as uint32_t)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0
            {
                *last_use.offset(var_num_1 as isize) = opnum;
            }
        }
    }
    if (*op_array).last_live_range > 1 as ::core::ffi::c_int {
        let mut r1: *mut zend_live_range = (*op_array).live_range;
        let mut r2: *mut zend_live_range = r1
            .offset((*op_array).last_live_range as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        while r1 < r2 {
            swap_live_range(r1, r2);
            r1 = r1.offset(1);
            r2 = r2.offset(-1);
        }
        r1 = (*op_array).live_range;
        r2 = r1
            .offset((*op_array).last_live_range as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        while r1 < r2 {
            if (*r1).start > (*r1.offset(1 as ::core::ffi::c_int as isize)).start {
                zend_sort(
                    r1 as *mut ::core::ffi::c_void,
                    (r2.offset_from(r1) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                        as size_t,
                    ::core::mem::size_of::<zend_live_range>() as size_t,
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(
                                *const zend_live_range,
                                *const zend_live_range,
                            ) -> ::core::ffi::c_int,
                        >,
                        compare_func_t,
                    >(Some(
                        cmp_live_range
                            as unsafe extern "C" fn(
                                *const zend_live_range,
                                *const zend_live_range,
                            )
                                -> ::core::ffi::c_int,
                    )),
                    ::core::mem::transmute::<
                        Option<
                            unsafe extern "C" fn(*mut zend_live_range, *mut zend_live_range) -> (),
                        >,
                        swap_func_t,
                    >(Some(
                        swap_live_range
                            as unsafe extern "C" fn(
                                *mut zend_live_range,
                                *mut zend_live_range,
                            ) -> (),
                    )),
                );
                break;
            } else {
                r1 = r1.offset(1);
            }
        }
    }
    if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        _efree(last_use as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_recalc_live_ranges(
    mut op_array: *mut zend_op_array,
    mut needs_live_range: zend_needs_live_range_cb,
) {
    _efree((*op_array).live_range as *mut ::core::ffi::c_void);
    (*op_array).live_range = ::core::ptr::null_mut::<zend_live_range>();
    (*op_array).last_live_range = 0 as ::core::ffi::c_int;
    zend_calc_live_ranges(op_array, needs_live_range);
}
#[no_mangle]
pub unsafe extern "C" fn pass_two(mut op_array: *mut zend_op_array) {
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if !((*op_array).type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION) {
        return;
    }
    if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_EXTENDED_STMT as uint32_t) {
        zend_update_extended_stmts(op_array);
    }
    if crate::zend_type_core::flags_any_set(compiler_globals.compiler_options, ZEND_COMPILE_HANDLE_OP_ARRAY as uint32_t) {
        if crate::zend_type_core::flags_any_set(zend_extension_flags, ZEND_EXTENSIONS_HAVE_OP_ARRAY_HANDLER as uint32_t) {
            zend_llist_apply_with_argument(
                &raw mut zend_extensions,
                ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> ()>,
                    llist_apply_with_arg_func_t,
                >(Some(
                    zend_extension_op_array_handler
                        as unsafe extern "C" fn(*mut zend_extension, *mut zend_op_array) -> (),
                )),
                op_array as *mut ::core::ffi::c_void,
            );
        }
    }
    if compiler_globals.context.vars_size != (*op_array).last_var {
        (*op_array).vars = _erealloc(
            (*op_array).vars as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut zend_string>() as size_t)
                .wrapping_mul((*op_array).last_var as size_t),
        ) as *mut *mut zend_string;
        compiler_globals.context.vars_size = (*op_array).last_var;
    }
    (*op_array).opcodes = _erealloc(
        (*op_array).opcodes as *mut ::core::ffi::c_void,
        ((::core::mem::size_of::<zend_op>() as size_t)
            .wrapping_mul((*op_array).last as size_t)
            .wrapping_add((16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            & !(16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t)
            .wrapping_add(
                (::core::mem::size_of::<zval>() as size_t)
                    .wrapping_mul((*op_array).last_literal as size_t),
            ),
    ) as *mut zend_op as *mut zend_op;
    if crate::zend_type_core::ptr_is_present((*op_array).literals.is_null()) {
        memcpy(
            ((*op_array).opcodes as *mut ::core::ffi::c_char).offset(
                ((::core::mem::size_of::<zend_op>() as usize)
                    .wrapping_mul((*op_array).last as usize)
                    .wrapping_add((16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                    & !(16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                    as isize,
            ) as *mut ::core::ffi::c_void,
            (*op_array).literals as *const ::core::ffi::c_void,
            (::core::mem::size_of::<zval>() as size_t)
                .wrapping_mul((*op_array).last_literal as size_t),
        );
        _efree((*op_array).literals as *mut ::core::ffi::c_void);
        (*op_array).literals = ((*op_array).opcodes as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_op>() as usize)
                .wrapping_mul((*op_array).last as usize)
                .wrapping_add((16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                & !(16 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize)
                as isize,
        ) as *mut zval;
    }
    compiler_globals.context.opcodes_size = (*op_array).last;
    compiler_globals.context.literals_size = (*op_array).last_literal;
    (*op_array).T = (*op_array).T.wrapping_add(
        (zend_observer_fcall_op_array_extension != -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int
            as uint32_t,
    );
    (*op_array).fn_flags |= ZEND_ACC_DONE_PASS_TWO as uint32_t;
    opline = (*op_array).opcodes as *mut zend_op;
    end = opline.offset((*op_array).last as isize);
    while opline < end {
        let mut current_block_82: u64;
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_RECV_INIT => {
                let mut val: *mut zval = (*compiler_globals.active_op_array)
                    .literals
                    .offset((*opline).op2.constant as isize);
                if zval_get_type(val) as ::core::ffi::c_int == IS_CONSTANT_AST {
                    let mut slot: uint32_t = ((*op_array).cache_size
                        + (8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                        & !(8 as ::core::ffi::c_int - 1 as ::core::ffi::c_int))
                        as uint32_t;
                    (*val).u2.cache_slot = slot;
                    (*op_array).cache_size =
                        ((*op_array).cache_size as ::core::ffi::c_ulong).wrapping_add(
                            ::core::mem::size_of::<zval>() as usize as ::core::ffi::c_ulong,
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                }
                current_block_82 = 8062065914618164218;
            }
            ZEND_FAST_CALL => {
                (*opline).op1.opline_num = (*(*op_array)
                    .try_catch_array
                    .offset((*opline).op1.num as isize))
                .finally_op;
                (*opline).op1.jmp_offset = ((*op_array)
                    .opcodes
                    .offset((*opline).op1.opline_num as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            ZEND_BRK | ZEND_CONT => {
                let mut jmp_target: uint32_t = zend_get_brk_cont_target(opline);
                if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_FINALLY_BLOCK as uint32_t) {
                    zend_check_finally_breakout(
                        op_array,
                        opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t,
                        jmp_target,
                    );
                }
                (*opline).opcode = ZEND_JMP as uint8_t;
                (*opline).op1.opline_num = jmp_target;
                (*opline).op2.num = 0 as uint32_t;
                (*opline).op1.jmp_offset = ((*op_array)
                    .opcodes
                    .offset((*opline).op1.opline_num as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            ZEND_GOTO => {
                zend_resolve_goto_label(op_array, opline as *mut zend_op);
                if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_FINALLY_BLOCK as uint32_t) {
                    zend_check_finally_breakout(
                        op_array,
                        opline.offset_from((*op_array).opcodes) as ::core::ffi::c_long as uint32_t,
                        (*opline).op1.opline_num,
                    );
                }
                current_block_82 = 3682767570194728978;
            }
            ZEND_JMP => {
                current_block_82 = 3682767570194728978;
            }
            ZEND_JMPZ
            | ZEND_JMPNZ
            | ZEND_JMPZ_EX
            | ZEND_JMPNZ_EX
            | ZEND_JMP_SET
            | ZEND_COALESCE
            | ZEND_FE_RESET_R
            | ZEND_FE_RESET_RW
            | ZEND_JMP_NULL
            | ZEND_BIND_INIT_STATIC_OR_JMP
            | ZEND_JMP_FRAMELESS => {
                (*opline).op2.jmp_offset = ((*op_array)
                    .opcodes
                    .offset((*opline).op2.opline_num as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            ZEND_ASSERT_CHECK => {
                let mut call: *mut zend_op = (*op_array)
                    .opcodes
                    .offset((*opline).op2.opline_num.wrapping_sub(1 as uint32_t) as isize)
                    as *mut zend_op;
                if (*call).opcode as ::core::ffi::c_int == ZEND_EXT_FCALL_END {
                    call = call.offset(-1);
                }
                if (*call).result_type as ::core::ffi::c_int == IS_UNUSED {
                    (*opline).result_type = IS_UNUSED as uint8_t;
                }
                (*opline).op2.jmp_offset = ((*op_array)
                    .opcodes
                    .offset((*opline).op2.opline_num as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                (*opline).extended_value = ((*op_array)
                    .opcodes
                    .offset((*opline).extended_value as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            ZEND_CATCH => {
                if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                    (*opline).op2.jmp_offset =
                        ((*op_array)
                            .opcodes
                            .offset((*opline).op2.opline_num as isize)
                            as *mut zend_op as *mut ::core::ffi::c_char)
                            .offset_from(opline as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long as uint32_t;
                }
                current_block_82 = 8062065914618164218;
            }
            ZEND_RETURN | ZEND_RETURN_BY_REF => {
                if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_GENERATOR as uint32_t) {
                    (*opline).opcode = ZEND_GENERATOR_RETURN as uint8_t;
                }
                current_block_82 = 8062065914618164218;
            }
            ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                let mut jumptable: *mut HashTable = (*(*compiler_globals.active_op_array)
                    .literals
                    .offset((*opline).op2.constant as isize))
                .value
                .arr as *mut HashTable;
                let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                let mut __ht: *const HashTable = jumptable;
                let mut _count: uint32_t = (*__ht).nNumUsed;
                let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t).wrapping_add(
                    ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t).wrapping_mul(
                        (::core::mem::size_of::<Bucket>() as size_t)
                            .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                            .wrapping_div(HASH_FLAG_PACKED as size_t),
                    ),
                );
                let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                while crate::zend_type_core::value_is_positive(_count) {
                    if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                        as ::core::ffi::c_int as ::core::ffi::c_long
                        != 0)
                    {
                        zv = _z;
                        (*zv).value.lval =
                            ((*op_array).opcodes.offset((*zv).value.lval as isize) as *mut zend_op
                                as *mut ::core::ffi::c_char)
                                .offset_from(opline as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long as zend_long;
                    }
                    _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                    _count = _count.wrapping_sub(1);
                }
                (*opline).extended_value = ((*op_array)
                    .opcodes
                    .offset((*opline).extended_value as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
                current_block_82 = 8062065914618164218;
            }
            _ => {
                current_block_82 = 8062065914618164218;
            }
        }
        match current_block_82 {
            3682767570194728978 => {
                (*opline).op1.jmp_offset = ((*op_array)
                    .opcodes
                    .offset((*opline).op1.opline_num as isize)
                    as *mut zend_op
                    as *mut ::core::ffi::c_char)
                    .offset_from(opline as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_long as uint32_t;
            }
            _ => {}
        }
        if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op1.constant = ((*op_array).literals.offset((*opline).op1.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        } else if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            (*opline).op1.var = (((*op_array).last_var as uint32_t)
                .wrapping_add((*opline).op1.var)
                .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_CONST {
            (*opline).op2.constant = ((*op_array).literals.offset((*opline).op2.constant as isize)
                as *mut ::core::ffi::c_char)
                .offset_from(opline as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as uint32_t;
        } else if (*opline).op2_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            (*opline).op2.var = (((*op_array).last_var as uint32_t)
                .wrapping_add((*opline).op2.var)
                .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        if (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            (*opline).result.var = (((*op_array).last_var as uint32_t)
                .wrapping_add((*opline).result.var)
                .wrapping_add(ZEND_CALL_FRAME_SLOT as uint32_t)
                as usize)
                .wrapping_mul(::core::mem::size_of::<zval>() as usize)
                as uint32_t;
        }
        zend_vm_set_opcode_handler(opline);
        opline = opline.offset(1);
    }
    zend_calc_live_ranges(op_array, None);
}
#[no_mangle]
pub unsafe extern "C" fn get_unary_op(mut opcode: ::core::ffi::c_int) -> unary_op_type {
    match opcode {
        ZEND_BW_NOT => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result>,
                unary_op_type,
            >(Some(
                bitwise_not_function as unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_BOOL_NOT => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result>,
                unary_op_type,
            >(Some(
                boolean_not_function as unsafe extern "C" fn(*mut zval, *mut zval) -> zend_result,
            ));
        }
        _ => {
            return ::core::mem::transmute::<*mut ::core::ffi::c_void, unary_op_type>(NULL);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn get_binary_op(mut opcode: ::core::ffi::c_int) -> binary_op_type {
    match opcode {
        ZEND_ADD => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                add_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_SUB => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                sub_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_MUL => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                mul_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_POW => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                pow_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_DIV => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                div_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_MOD => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                mod_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_SL => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                shift_left_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_SR => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                shift_right_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_FAST_CONCAT | ZEND_CONCAT => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                concat_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_IDENTICAL | ZEND_CASE_STRICT => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_identical_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_NOT_IDENTICAL => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_not_identical_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_EQUAL | ZEND_CASE => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_equal_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_NOT_EQUAL => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_not_equal_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_SMALLER => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_smaller_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_IS_SMALLER_OR_EQUAL => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                is_smaller_or_equal_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_SPACESHIP => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                compare_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_BW_OR => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                bitwise_or_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_BW_AND => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                bitwise_and_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_BW_XOR => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                bitwise_xor_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        ZEND_BOOL_XOR => {
            return ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result>,
                binary_op_type,
            >(Some(
                boolean_xor_function
                    as unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> zend_result,
            ));
        }
        _ => {
            unreachable!();
        }
    };
}
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_CTOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_DTOR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_EXTENSIONS_HAVE_OP_ARRAY_HANDLER: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const CONST_OWNED: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const E_COMPILE_ERROR: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
