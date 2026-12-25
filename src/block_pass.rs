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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
    fn _femalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut zend_new_interned_string: zend_new_interned_string_func_t;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn rc_dtor_func(p: *mut zend_refcounted);
    fn _convert_to_string(op: *mut zval);
    fn zend_is_true(op: *const zval) -> bool;
    static mut compiler_globals: _zend_compiler_globals;
    static mut executor_globals: zend_executor_globals;
    fn zend_build_cfg(
        arena: *mut *mut zend_arena,
        op_array: *const zend_op_array,
        build_flags: uint32_t,
        cfg: *mut zend_cfg,
    );
    fn zend_cfg_remark_reachable_blocks(op_array: *const zend_op_array, cfg: *mut zend_cfg);
    fn zend_optimizer_convert_to_free_op1(op_array: *mut zend_op_array, opline: *mut zend_op);
    fn zend_optimizer_add_literal(
        op_array: *mut zend_op_array,
        zv: *const zval,
    ) -> ::core::ffi::c_int;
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
    fn zend_optimizer_update_op1_const(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        val: *mut zval,
    ) -> bool;
    fn zend_optimizer_update_op2_const(
        op_array: *mut zend_op_array,
        opline: *mut zend_op,
        val: *mut zval,
    ) -> bool;
    fn _zend_get_special_const(
        name: *const ::core::ffi::c_char,
        name_len: size_t,
    ) -> *mut zend_constant;
    fn zend_dump_op_array(
        op_array: *const zend_op_array,
        dump_flags: uint32_t,
        msg: *const ::core::ffi::c_char,
        data: *const ::core::ffi::c_void,
    );
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub type zend_new_interned_string_func_t =
    Option<unsafe extern "C" fn(*mut zend_string) -> *mut zend_string>;
pub type zend_error_handling_t = ::core::ffi::c_uint;
pub const EH_THROW: zend_error_handling_t = 1;
pub const EH_NORMAL: zend_error_handling_t = 0;
pub type zend_property_hook_kind = ::core::ffi::c_uint;
pub const ZEND_PROPERTY_HOOK_SET: zend_property_hook_kind = 1;
pub const ZEND_PROPERTY_HOOK_GET: zend_property_hook_kind = 0;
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
pub type __jmp_buf = [::core::ffi::c_long; 8];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __jmp_buf_tag {
    pub __jmpbuf: __jmp_buf,
    pub __mask_was_saved: ::core::ffi::c_int,
    pub __saved_mask: __sigset_t,
}
pub type sigjmp_buf = [__jmp_buf_tag; 1];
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
pub struct _zend_optimizer_ctx {
    pub arena: *mut zend_arena,
    pub script: *mut zend_script,
    pub constants: *mut HashTable,
    pub optimization_level: zend_long,
    pub debug_level: zend_long,
}
pub type zend_optimizer_ctx = _zend_optimizer_ctx;
pub type zend_constant = _zend_constant;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
pub type zend_bitset = *mut zend_ulong;
pub const IS_NULL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IS_FALSE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_STRING: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_get_type(mut pz: *const zval) -> uint8_t {
    return (*pz).u1.v.type_0;
}
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0 as ::core::ffi::c_int;
pub const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zval_gc_flags(mut gc_type_info: uint32_t) -> uint32_t {
    return gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as uint32_t;
}
pub const GC_NOT_COLLECTABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const GC_IMMUTABLE: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const GC_PERSISTENT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
pub const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;
#[inline(always)]
unsafe extern "C" fn zend_gc_refcount(mut p: *const zend_refcounted_h) -> uint32_t {
    return (*p).refcount;
}
#[inline(always)]
unsafe extern "C" fn zend_gc_set_refcount(
    mut p: *mut zend_refcounted_h,
    mut rc: uint32_t,
) -> uint32_t {
    (*p).refcount = rc;
    return (*p).refcount;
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
unsafe extern "C" fn zval_addref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_addref(&raw mut (*(*pz).value.counted).gc);
}
#[inline(always)]
unsafe extern "C" fn zval_delref_p(mut pz: *mut zval) -> uint32_t {
    return zend_gc_delref(&raw mut (*(*pz).value.counted).gc);
}
pub const ZEND_ACC_HAS_FINALLY_BLOCK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int =
    (::core::mem::size_of::<zend_execute_data>() as usize)
        .wrapping_add(::core::mem::size_of::<zval>() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_div(::core::mem::size_of::<zval>() as usize) as ::core::ffi::c_int;
pub const IS_UNUSED: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IS_CONST: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const IS_TMP_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const IS_VAR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_LAST_CATCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_ON_RETURN: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_FREE_SWITCH: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_FREE_VOID_CAST: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_COMPILE_WITH_FILE_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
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
pub const ZEND_BW_NOT: ::core::ffi::c_int = 13;
pub const ZEND_BOOL_NOT: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const ZEND_BOOL_XOR: ::core::ffi::c_int = 15;
pub const ZEND_IS_IDENTICAL: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_IDENTICAL: ::core::ffi::c_int = 17;
pub const ZEND_IS_EQUAL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub const ZEND_IS_NOT_EQUAL: ::core::ffi::c_int = 19;
pub const ZEND_IS_SMALLER: ::core::ffi::c_int = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: ::core::ffi::c_int = 21;
pub const ZEND_ASSIGN: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const ZEND_ASSIGN_DIM: ::core::ffi::c_int = 23;
pub const ZEND_ASSIGN_OBJ: ::core::ffi::c_int = 24;
pub const ZEND_ASSIGN_STATIC_PROP: ::core::ffi::c_int = 25;
pub const ZEND_ASSIGN_OP: ::core::ffi::c_int = 26;
pub const ZEND_ASSIGN_DIM_OP: ::core::ffi::c_int = 27;
pub const ZEND_ASSIGN_OBJ_OP: ::core::ffi::c_int = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: ::core::ffi::c_int = 29;
pub const ZEND_ASSIGN_REF: ::core::ffi::c_int = 30;
pub const ZEND_QM_ASSIGN: ::core::ffi::c_int = 31;
pub const ZEND_PRE_INC: ::core::ffi::c_int = 34;
pub const ZEND_PRE_DEC: ::core::ffi::c_int = 35;
pub const ZEND_POST_INC: ::core::ffi::c_int = 36;
pub const ZEND_POST_DEC: ::core::ffi::c_int = 37;
pub const ZEND_PRE_INC_STATIC_PROP: ::core::ffi::c_int = 38;
pub const ZEND_PRE_DEC_STATIC_PROP: ::core::ffi::c_int = 39;
pub const ZEND_POST_INC_STATIC_PROP: ::core::ffi::c_int = 40;
pub const ZEND_POST_DEC_STATIC_PROP: ::core::ffi::c_int = 41;
pub const ZEND_JMP: ::core::ffi::c_int = 42;
pub const ZEND_JMPZ: ::core::ffi::c_int = 43;
pub const ZEND_JMPNZ: ::core::ffi::c_int = 44;
pub const ZEND_JMPZ_EX: ::core::ffi::c_int = 46;
pub const ZEND_JMPNZ_EX: ::core::ffi::c_int = 47;
pub const ZEND_CASE: ::core::ffi::c_int = 48;
pub const ZEND_CAST: ::core::ffi::c_int = 51;
pub const ZEND_BOOL: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const ZEND_FAST_CONCAT: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const ZEND_ROPE_ADD: ::core::ffi::c_int = 55;
pub const ZEND_ROPE_END: ::core::ffi::c_int = 56 as ::core::ffi::c_int;
pub const ZEND_DO_FCALL: ::core::ffi::c_int = 60;
pub const ZEND_RETURN: ::core::ffi::c_int = 62 as ::core::ffi::c_int;
pub const ZEND_NEW: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const ZEND_FREE: ::core::ffi::c_int = 70 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_ELEMENT: ::core::ffi::c_int = 72 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_R: ::core::ffi::c_int = 77;
pub const ZEND_FE_FETCH_R: ::core::ffi::c_int = 78 as ::core::ffi::c_int;
pub const ZEND_FETCH_R: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const ZEND_FETCH_DIM_R: ::core::ffi::c_int = 81 as ::core::ffi::c_int;
pub const ZEND_FETCH_OBJ_R: ::core::ffi::c_int = 82 as ::core::ffi::c_int;
pub const ZEND_FETCH_LIST_R: ::core::ffi::c_int = 98;
pub const ZEND_FETCH_CONSTANT: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
pub const ZEND_EXT_STMT: ::core::ffi::c_int = 101;
pub const ZEND_CATCH: ::core::ffi::c_int = 107;
pub const ZEND_RETURN_BY_REF: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_VAR: ::core::ffi::c_int = 114;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: ::core::ffi::c_int = 115;
pub const ZEND_STRLEN: ::core::ffi::c_int = 121;
pub const ZEND_DEFINED: ::core::ffi::c_int = 122;
pub const ZEND_TYPE_CHECK: ::core::ffi::c_int = 123;
pub const ZEND_VERIFY_RETURN_TYPE: ::core::ffi::c_int = 124 as ::core::ffi::c_int;
pub const ZEND_FE_RESET_RW: ::core::ffi::c_int = 125;
pub const ZEND_FE_FETCH_RW: ::core::ffi::c_int = 126 as ::core::ffi::c_int;
pub const ZEND_FE_FREE: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const ZEND_DO_ICALL: ::core::ffi::c_int = 129;
pub const ZEND_DO_UCALL: ::core::ffi::c_int = 130;
pub const ZEND_DO_FCALL_BY_NAME: ::core::ffi::c_int = 131;
pub const ZEND_PRE_INC_OBJ: ::core::ffi::c_int = 132;
pub const ZEND_PRE_DEC_OBJ: ::core::ffi::c_int = 133;
pub const ZEND_POST_INC_OBJ: ::core::ffi::c_int = 134;
pub const ZEND_POST_DEC_OBJ: ::core::ffi::c_int = 135;
pub const ZEND_ECHO: ::core::ffi::c_int = 136;
pub const ZEND_INSTANCEOF: ::core::ffi::c_int = 138;
pub const ZEND_DECLARE_LAMBDA_FUNCTION: ::core::ffi::c_int = 142 as ::core::ffi::c_int;
pub const ZEND_ADD_ARRAY_UNPACK: ::core::ffi::c_int = 147 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_PROP_OBJ: ::core::ffi::c_int = 148;
pub const ZEND_ASSERT_CHECK: ::core::ffi::c_int = 151;
pub const ZEND_JMP_SET: ::core::ffi::c_int = 152;
pub const ZEND_ISSET_ISEMPTY_CV: ::core::ffi::c_int = 154;
pub const ZEND_FETCH_LIST_W: ::core::ffi::c_int = 155;
pub const ZEND_GENERATOR_RETURN: ::core::ffi::c_int = 161 as ::core::ffi::c_int;
pub const ZEND_FAST_CALL: ::core::ffi::c_int = 162;
pub const ZEND_FAST_RET: ::core::ffi::c_int = 163 as ::core::ffi::c_int;
pub const ZEND_COPY_TMP: ::core::ffi::c_int = 167 as ::core::ffi::c_int;
pub const ZEND_COALESCE: ::core::ffi::c_int = 169;
pub const ZEND_FETCH_STATIC_PROP_R: ::core::ffi::c_int = 173 as ::core::ffi::c_int;
pub const ZEND_ISSET_ISEMPTY_STATIC_PROP: ::core::ffi::c_int = 180;
pub const ZEND_FETCH_CLASS_CONSTANT: ::core::ffi::c_int = 181 as ::core::ffi::c_int;
pub const ZEND_FETCH_THIS: ::core::ffi::c_int = 184 as ::core::ffi::c_int;
pub const ZEND_SWITCH_LONG: ::core::ffi::c_int = 187;
pub const ZEND_SWITCH_STRING: ::core::ffi::c_int = 188;
pub const ZEND_IN_ARRAY: ::core::ffi::c_int = 189;
pub const ZEND_ARRAY_KEY_EXISTS: ::core::ffi::c_int = 194;
pub const ZEND_MATCH: ::core::ffi::c_int = 195;
pub const ZEND_CASE_STRICT: ::core::ffi::c_int = 196;
pub const ZEND_MATCH_ERROR: ::core::ffi::c_int = 197;
pub const ZEND_JMP_NULL: ::core::ffi::c_int = 198;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: ::core::ffi::c_int = 203;
pub const ZEND_JMP_FRAMELESS: ::core::ffi::c_int = 208;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
#[inline(always)]
unsafe extern "C" fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    (*s).h = 0 as zend_ulong;
    (*s).gc.u.type_info &=
        !(((1 as ::core::ffi::c_int) << 9 as ::core::ffi::c_int) << GC_FLAGS_SHIFT) as uint32_t;
}
#[inline(always)]
unsafe extern "C" fn zend_string_falloc(
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    } else if 0 != 0 {
        if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(len)
            .wrapping_add(1 as size_t)
            .wrapping_add(8 as ::core::ffi::c_int as size_t)
            .wrapping_sub(1 as size_t)
            & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(len)
                    .wrapping_add(1 as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(len)
                .wrapping_add(1 as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
    }) as *mut zend_string;
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ret;
    }
    zend_gc_set_refcount(&raw mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = (GC_STRING
        | (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = len;
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_alloc(mut len: size_t, mut persistent: bool) -> *mut zend_string {
    return zend_string_falloc(len, persistent, false_0 != 0);
}
#[inline(always)]
unsafe extern "C" fn zend_string_fextend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if (zend_gc_refcount(&raw mut (*s).gc) == 1 as uint32_t) as ::core::ffi::c_int
            as ::core::ffi::c_long
            != 0
        {
            ret = (if crate::zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if crate::zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    1 as size_t,
                    len,
                    (24 as size_t)
                        .wrapping_add(0 as size_t)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if 0 != 0 {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0
                && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = len;
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_falloc(len, persistent, fallible);
    if (if 0 != 0 {
        fallible as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    }) != 0
        && crate::zend_type_core::ptr_is_absent(ret.is_null()) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1 as size_t),
    );
    if crate::zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&raw mut (*s).gc);
    }
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_string_extend(
    mut s: *mut zend_string,
    mut len: size_t,
    mut persistent: bool,
) -> *mut zend_string {
    return zend_string_fextend(s, len, persistent, false_0 != 0);
}
pub const HASH_FLAG_PACKED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_hash_find_ptr(
    mut ht: *const HashTable,
    mut key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_find(ht, key);
    if crate::zend_type_core::ptr_is_present(zv.is_null()) {
        return (*zv).value.ptr;
    } else {
        return NULL;
    };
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
unsafe extern "C" fn zval_ptr_dtor_str(mut zval_ptr: *mut zval) {
    if crate::zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags as ::core::ffi::c_int)
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
}
#[inline(always)]
unsafe extern "C" fn zend_safe_address(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
    mut overflow: *mut bool,
) -> size_t {
    // Faithful replacement for the x86-64 inline-asm version in
    // Zend/zend_multiply.h: res = nmemb * size + offset, with overflow
    // detected by the mul/adc carry chain. Checked arithmetic gives
    // exactly the same result (overflow iff the product or the sum wraps).
    // (Same replacement as round 3's fixup-zend_alloc.py.)
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}
#[inline(always)]
unsafe extern "C" fn zend_arena_alloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK;
    if (size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t)
        as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let mut arena_size: size_t =
            if (size.wrapping_add(
                (::core::mem::size_of::<zend_arena>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            ) > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as size_t) as ::core::ffi::c_int
                as ::core::ffi::c_long
                != 0
            {
                size.wrapping_add(
                    (::core::mem::size_of::<zend_arena>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t)
                        & ZEND_MM_ALIGNMENT_MASK,
                )
            } else {
                (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                    as size_t
            };
        let mut new_arena: *mut zend_arena = (if 0 != 0 {
            if arena_size <= 8 as size_t {
                _emalloc_8()
            } else if arena_size <= 16 as size_t {
                _emalloc_16()
            } else if arena_size <= 24 as size_t {
                _emalloc_24()
            } else if arena_size <= 32 as size_t {
                _emalloc_32()
            } else if arena_size <= 40 as size_t {
                _emalloc_40()
            } else if arena_size <= 48 as size_t {
                _emalloc_48()
            } else if arena_size <= 56 as size_t {
                _emalloc_56()
            } else if arena_size <= 64 as size_t {
                _emalloc_64()
            } else if arena_size <= 80 as size_t {
                _emalloc_80()
            } else if arena_size <= 96 as size_t {
                _emalloc_96()
            } else if arena_size <= 112 as size_t {
                _emalloc_112()
            } else if arena_size <= 128 as size_t {
                _emalloc_128()
            } else if arena_size <= 160 as size_t {
                _emalloc_160()
            } else if arena_size <= 192 as size_t {
                _emalloc_192()
            } else if arena_size <= 224 as size_t {
                _emalloc_224()
            } else if arena_size <= 256 as size_t {
                _emalloc_256()
            } else if arena_size <= 320 as size_t {
                _emalloc_320()
            } else if arena_size <= 384 as size_t {
                _emalloc_384()
            } else if arena_size <= 448 as size_t {
                _emalloc_448()
            } else if arena_size <= 512 as size_t {
                _emalloc_512()
            } else if arena_size <= 640 as size_t {
                _emalloc_640()
            } else if arena_size <= 768 as size_t {
                _emalloc_768()
            } else if arena_size <= 896 as size_t {
                _emalloc_896()
            } else if arena_size <= 1024 as size_t {
                _emalloc_1024()
            } else if arena_size <= 1280 as size_t {
                _emalloc_1280()
            } else if arena_size <= 1536 as size_t {
                _emalloc_1536()
            } else if arena_size <= 1792 as size_t {
                _emalloc_1792()
            } else if arena_size <= 2048 as size_t {
                _emalloc_2048()
            } else if arena_size <= 2560 as size_t {
                _emalloc_2560()
            } else if arena_size <= 3072 as size_t {
                _emalloc_3072()
            } else if arena_size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(arena_size)
            } else {
                _emalloc_huge(arena_size)
            }
        } else {
            _emalloc(arena_size)
        }) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(
            ((::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        );
        (*new_arena).ptr = (new_arena as *mut ::core::ffi::c_char)
            .offset(
                ((::core::mem::size_of::<zend_arena>() as usize)
                    .wrapping_add(ZEND_MM_ALIGNMENT)
                    .wrapping_sub(1 as usize)
                    & ZEND_MM_ALIGNMENT_MASK) as isize,
            )
            .offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    return ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_calloc(
    mut arena_ptr: *mut *mut zend_arena,
    mut count: size_t,
    mut unit_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut overflow: bool = false;
    let mut size: size_t = 0;
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    size = zend_safe_address(unit_size, count, 0 as size_t, &raw mut overflow);
    if overflow as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in zend_arena_calloc() (%zu * %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            unit_size,
            count,
        );
    }
    ret = zend_arena_alloc(arena_ptr, size);
    memset(ret, 0 as ::core::ffi::c_int, size);
    return ret;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_checkpoint(mut arena: *mut zend_arena) -> *mut ::core::ffi::c_void {
    return (*arena).ptr as *mut ::core::ffi::c_void;
}
#[inline(always)]
unsafe extern "C" fn zend_arena_release(
    mut arena_ptr: *mut *mut zend_arena,
    mut checkpoint: *mut ::core::ffi::c_void,
) {
    let mut arena: *mut zend_arena = *arena_ptr;
    while (checkpoint as *mut ::core::ffi::c_char > (*arena).end) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
        || (checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
    {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
}
pub const ZEND_DUMP_BEFORE_BLOCK_PASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int;
pub const ZEND_DUMP_AFTER_BLOCK_PASS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int;
pub const ZEND_DUMP_BLOCK_PASS_VARS: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int;
pub const ZEND_BB_FOLLOW: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ZEND_BB_TARGET: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BB_EXIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const ZEND_BB_ENTRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const ZEND_BB_TRY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const ZEND_BB_CATCH: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const ZEND_BB_FINALLY_END: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
pub const ZEND_BB_UNREACHABLE_FREE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_BB_RECV_ENTRY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 12 as ::core::ffi::c_int;
pub const ZEND_BB_REACHABLE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_BB_PROTECTED: ::core::ffi::c_int = ZEND_BB_ENTRY
    | ZEND_BB_RECV_ENTRY
    | ZEND_BB_TRY
    | ZEND_BB_CATCH
    | ZEND_BB_FINALLY
    | ZEND_BB_FINALLY_END
    | ZEND_BB_UNREACHABLE_FREE;
#[inline]
unsafe extern "C" fn zend_optimizer_is_loop_var_free(mut opline: *const zend_op) -> bool {
    return (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FREE
        && (*opline).extended_value != ZEND_FREE_ON_RETURN as uint32_t
        || (*opline).opcode as ::core::ffi::c_int == ZEND_FREE
            && (*opline).extended_value == ZEND_FREE_SWITCH as uint32_t;
}
pub const CONST_PERSISTENT: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const CONST_NO_FILE_CACHE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const CONST_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
#[inline(always)]
unsafe extern "C" fn zend_get_special_const(
    mut name: *const ::core::ffi::c_char,
    mut name_len: size_t,
) -> *mut zend_constant {
    if name_len == 4 as size_t || name_len == 5 as size_t {
        return _zend_get_special_const(name, name_len);
    }
    return ::core::ptr::null_mut::<zend_constant>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_DUMP_HIDE_UNREACHABLE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const ZEND_DUMP_CFG: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn zend_bitset_len(mut n: uint32_t) -> uint32_t {
    return (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t;
}
#[inline]
unsafe extern "C" fn zend_bitset_in(mut set: zend_bitset, mut n: uint32_t) -> bool {
    return *set.offset(
        (n as usize)
            .wrapping_div((::core::mem::size_of::<zend_ulong>() as usize).wrapping_mul(8 as usize))
            as isize,
    ) >> (n as usize
        & (::core::mem::size_of::<zend_ulong>() as usize)
            .wrapping_mul(8 as usize)
            .wrapping_sub(1 as usize))
        & 1 as zend_ulong
        != 0;
}
#[inline]
unsafe extern "C" fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh48 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh48 = (*fresh48 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_excl(mut set: zend_bitset, mut n: uint32_t) {
    let ref mut fresh49 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh49 = (*fresh49 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong)))
        as zend_ulong;
}
#[inline]
unsafe extern "C" fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_copy(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    memcpy(
        set1 as *mut ::core::ffi::c_void,
        set2 as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
}
#[inline]
unsafe extern "C" fn zend_bitset_union(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) |= *set2.offset(i as isize);
        i = i.wrapping_add(1);
    }
}
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
#[no_mangle]
pub unsafe extern "C" fn zend_optimizer_get_persistent_constant(
    mut name: *mut zend_string,
    mut result: *mut zval,
    mut copy: ::core::ffi::c_int,
) -> bool {
    let mut c: *mut zend_constant =
        zend_hash_find_ptr(executor_globals.zend_constants, name as *mut zend_string)
            as *mut zend_constant;
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        if crate::zend_type_core::flags_any_set((*c).value.u2.constant_flags & 0xff as uint32_t, CONST_PERSISTENT as uint32_t)
            && crate::zend_type_core::flags_are_clear((*c).value.u2.constant_flags & 0xff as uint32_t, CONST_DEPRECATED as uint32_t)
            && (crate::zend_type_core::flags_are_clear((*c).value.u2.constant_flags & 0xff as uint32_t, CONST_NO_FILE_CACHE as uint32_t)
                || crate::zend_type_core::flags_are_clear(compiler_globals.compiler_options, ZEND_COMPILE_WITH_FILE_CACHE as uint32_t))
        {
            let mut _z1: *mut zval = result;
            let mut _z2: *const zval = &raw mut (*c).value;
            let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
            let mut _t: uint32_t = (*_z2).u1.type_info;
            (*_z1).value.counted = _gc;
            (*_z1).u1.type_info = _t;
            if crate::zend_type_core::value_is_nonzero(copy) {
                let mut _pz: *mut zval = result;
                if crate::zend_type_core::value_is_nonzero((*_pz).u1.v.type_flags as ::core::ffi::c_int) {
                    zval_addref_p(_pz as *mut zval);
                }
            }
            return 1 as ::core::ffi::c_int != 0;
        } else {
            return 0 as ::core::ffi::c_int != 0;
        }
    }
    c = zend_get_special_const(
        &raw mut (*name).val as *mut ::core::ffi::c_char,
        (*name).len,
    );
    if crate::zend_type_core::ptr_is_present(c.is_null()) {
        let mut _z1_0: *mut zval = result;
        let mut _z2_0: *const zval = &raw mut (*c).value;
        let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
        let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
        (*_z1_0).value.counted = _gc_0;
        (*_z1_0).u1.type_info = _t_0;
        return 1 as ::core::ffi::c_int != 0;
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn strip_leading_nops(
    mut op_array: *mut zend_op_array,
    mut b: *mut zend_basic_block,
) {
    let mut opcodes: *mut zend_op = (*op_array).opcodes as *mut zend_op;
    loop {
        (*b).start = (*b).start.wrapping_add(1);
        (*b).len = (*b).len.wrapping_sub(1);
        if !(crate::zend_type_core::value_is_positive((*b).len)
            && (*opcodes.offset((*b).start as isize)).opcode as ::core::ffi::c_int == ZEND_NOP)
        {
            break;
        }
    }
}
unsafe extern "C" fn strip_nops(mut op_array: *mut zend_op_array, mut b: *mut zend_basic_block) {
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    if crate::zend_type_core::value_is_zero((*b).len) {
        return;
    }
    if (*(*op_array).opcodes.offset((*b).start as isize)).opcode as ::core::ffi::c_int == ZEND_NOP {
        strip_leading_nops(op_array, b);
    }
    if crate::zend_type_core::value_is_zero((*b).len) {
        return;
    }
    j = (*b).start.wrapping_add(1 as uint32_t);
    i = j;
    while i < (*b).start.wrapping_add((*b).len) {
        if (*(*op_array).opcodes.offset(i as isize)).opcode as ::core::ffi::c_int != ZEND_NOP {
            if i != j {
                *(*op_array).opcodes.offset(j as isize) = *(*op_array).opcodes.offset(i as isize);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    (*b).len = j.wrapping_sub((*b).start);
    while j < i {
        (*(*op_array).opcodes.offset(j as isize)).opcode = ZEND_NOP as uint8_t;
        (*(*op_array).opcodes.offset(j as isize)).op1_type = IS_UNUSED as uint8_t;
        (*(*op_array).opcodes.offset(j as isize)).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*(*op_array).opcodes.offset(j as isize)).op2_type = IS_UNUSED as uint8_t;
        (*(*op_array).opcodes.offset(j as isize)).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
        (*(*op_array).opcodes.offset(j as isize)).result_type = IS_UNUSED as uint8_t;
        (*(*op_array).opcodes.offset(j as isize)).result.num =
            -(1 as ::core::ffi::c_int) as uint32_t;
        j = j.wrapping_add(1);
    }
}
unsafe extern "C" fn get_const_switch_target(
    mut cfg: *mut zend_cfg,
    mut op_array: *mut zend_op_array,
    mut block: *mut zend_basic_block,
    mut opline: *mut zend_op,
    mut val: *mut zval,
) -> ::core::ffi::c_int {
    let mut jumptable: *mut HashTable =
        (*(*op_array).literals.offset((*opline).op2.constant as isize))
            .value
            .arr as *mut HashTable;
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    if (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_LONG
        && zval_get_type(val) as ::core::ffi::c_int != IS_LONG
        || (*opline).opcode as ::core::ffi::c_int == ZEND_SWITCH_STRING
            && zval_get_type(val) as ::core::ffi::c_int != IS_STRING
    {
        return *(*block)
            .successors
            .offset(((*block).successors_count - 1 as ::core::ffi::c_int) as isize);
    }
    if (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH
        && zval_get_type(val) as ::core::ffi::c_int != IS_LONG
        && zval_get_type(val) as ::core::ffi::c_int != IS_STRING
    {
        return *(*block)
            .successors
            .offset(((*block).successors_count - 1 as ::core::ffi::c_int) as isize);
    }
    if zval_get_type(val) as ::core::ffi::c_int == IS_LONG {
        zv = zend_hash_index_find(jumptable, (*val).value.lval as zend_ulong) as *mut zval;
    } else {
        zv = zend_hash_find(jumptable, (*val).value.str_0 as *mut zend_string) as *mut zval;
    }
    if crate::zend_type_core::ptr_is_absent(zv.is_null()) {
        return *(*block).successors.offset(
            ((*block).successors_count
                - (if (*opline).opcode as ::core::ffi::c_int == ZEND_MATCH {
                    1 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                })) as isize,
        );
    }
    return *(*cfg).map.offset(
        ((opline as *mut ::core::ffi::c_char)
            .offset((*zv).value.lval as ::core::ffi::c_int as isize) as *mut zend_op)
            .offset_from((*op_array).opcodes) as ::core::ffi::c_long as isize,
    ) as ::core::ffi::c_int;
}
unsafe extern "C" fn zend_optimize_block(
    mut block: *mut zend_basic_block,
    mut op_array: *mut zend_op_array,
    mut used_ext: zend_bitset,
    mut cfg: *mut zend_cfg,
    mut Tsource: *mut *mut zend_op,
    mut opt_count: *mut uint32_t,
) {
    let mut result: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut result_0: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut current_block: u64;
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut src: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut last_op: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if crate::zend_type_core::value_is_zero((*block).len) {
        return;
    }
    if (*(*op_array).opcodes.offset((*block).start as isize)).opcode as ::core::ffi::c_int
        == ZEND_NOP
    {
        strip_leading_nops(op_array, block);
    }
    opline = (*op_array).opcodes.offset((*block).start as isize) as *mut zend_op;
    end = opline.offset((*block).len as isize);
    while opline < end {
        if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
            && (*opline).opcode as ::core::ffi::c_int != ZEND_FREE
        {
            src = *Tsource.offset(
                ((*opline).op1.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            );
            if crate::zend_type_core::ptr_is_present(src.is_null())
                && (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
                && (*src).op1_type as ::core::ffi::c_int == IS_CONST
            {
                let mut op1: znode_op = (*opline).op1;
                if (*opline).opcode as ::core::ffi::c_int == ZEND_VERIFY_RETURN_TYPE {
                    (*opline).result_type = (*opline).op1_type;
                    (*opline).result = (*opline).op1;
                    (*opline).op1_type = (*src).op1_type;
                    (*opline).op1 = (*src).op1;
                    let ref mut fresh12 = *Tsource.offset(
                        (op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh12 = ::core::ptr::null_mut::<zend_op>();
                    (*src).opcode = ZEND_NOP as uint8_t;
                    (*src).op1_type = IS_UNUSED as uint8_t;
                    (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*src).op2_type = IS_UNUSED as uint8_t;
                    (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*src).result_type = IS_UNUSED as uint8_t;
                    (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                } else {
                    let mut c: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    let mut _z1: *mut zval = &raw mut c;
                    let mut _z2: *const zval =
                        (*op_array).literals.offset((*src).op1.constant as isize) as *mut zval;
                    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                    let mut _t: uint32_t = (*_z2).u1.type_info;
                    (*_z1).value.counted = _gc;
                    (*_z1).u1.type_info = _t;
                    if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                        zend_gc_addref(&raw mut (*_gc).gc);
                    }
                    if (*opline).opcode as ::core::ffi::c_int != ZEND_CASE
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_CASE_STRICT
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_FETCH_LIST_R
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_SWITCH_LONG
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_SWITCH_STRING
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH
                        && (*opline).opcode as ::core::ffi::c_int != ZEND_MATCH_ERROR
                        && zend_optimizer_update_op1_const(
                            op_array,
                            opline as *mut zend_op,
                            &raw mut c,
                        ) as ::core::ffi::c_int
                            != 0
                    {
                        let ref mut fresh13 = *Tsource.offset(
                            (op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh13 = ::core::ptr::null_mut::<zend_op>();
                        if (*opline).opcode as ::core::ffi::c_int != ZEND_JMP_NULL
                            && !zend_bitset_in(
                                used_ext,
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t,
                            )
                        {
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*src).op1.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*src).op1.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        }
                        *opt_count = (*opt_count).wrapping_add(1);
                    } else {
                        zval_ptr_dtor_nogc(&raw mut c);
                    }
                }
            }
        }
        if (*opline).op2_type as ::core::ffi::c_int == IS_TMP_VAR {
            src = *Tsource.offset(
                ((*opline).op2.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            );
            if crate::zend_type_core::ptr_is_present(src.is_null())
                && (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN
                && (*src).op1_type as ::core::ffi::c_int == IS_CONST
            {
                let mut op2: znode_op = (*opline).op2;
                let mut c_0: zval = _zval_struct {
                    value: _zend_value { lval: 0 },
                    u1: C2RustUnnamed_0 { type_info: 0 },
                    u2: C2RustUnnamed { next: 0 },
                };
                let mut _z1_0: *mut zval = &raw mut c_0;
                let mut _z2_0: *const zval =
                    (*op_array).literals.offset((*src).op1.constant as isize) as *mut zval;
                let mut _gc_0: *mut zend_refcounted = (*_z2_0).value.counted;
                let mut _t_0: uint32_t = (*_z2_0).u1.type_info;
                (*_z1_0).value.counted = _gc_0;
                (*_z1_0).u1.type_info = _t_0;
                if crate::zend_type_core::flags_any_set(_t_0, Z_TYPE_FLAGS_MASK as uint32_t) {
                    zend_gc_addref(&raw mut (*_gc_0).gc);
                }
                if zend_optimizer_update_op2_const(op_array, opline as *mut zend_op, &raw mut c_0) {
                    let ref mut fresh14 = *Tsource.offset(
                        (op2.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh14 = ::core::ptr::null_mut::<zend_op>();
                    if !zend_bitset_in(
                        used_ext,
                        ((*src).result.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t,
                    ) {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*src).op1.constant as isize) as *mut zval,
                        );
                        (*(*op_array).literals.offset((*src).op1.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        (*src).opcode = ZEND_NOP as uint8_t;
                        (*src).op1_type = IS_UNUSED as uint8_t;
                        (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).op2_type = IS_UNUSED as uint8_t;
                        (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).result_type = IS_UNUSED as uint8_t;
                        (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    }
                    *opt_count = (*opt_count).wrapping_add(1);
                } else {
                    zval_ptr_dtor_nogc(&raw mut c_0);
                }
            }
        }
        match (*opline).opcode as ::core::ffi::c_int {
            ZEND_ECHO => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    src = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    if crate::zend_type_core::ptr_is_present(src.is_null())
                        && (*src).opcode as ::core::ffi::c_int == ZEND_CAST
                        && (*src).extended_value == IS_STRING as uint32_t
                    {
                        let ref mut fresh15 = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh15 = ::core::ptr::null_mut::<zend_op>();
                        (*opline).op1_type = (*src).op1_type;
                        (*opline).op1 = (*src).op1;
                        (*src).opcode = ZEND_NOP as uint8_t;
                        (*src).op1_type = IS_UNUSED as uint8_t;
                        (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).op2_type = IS_UNUSED as uint8_t;
                        (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).result_type = IS_UNUSED as uint8_t;
                        (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        != IS_DOUBLE
                {
                    if last_op == opline.offset(-(1 as ::core::ffi::c_int as isize)) {
                        let mut l: size_t = 0;
                        let mut old_len: size_t = 0;
                        if zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            != IS_STRING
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
                        if zval_get_type(
                            (*op_array)
                                .literals
                                .offset((*last_op).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            != IS_STRING
                        {
                            if zval_get_type(
                                (*op_array)
                                    .literals
                                    .offset((*last_op).op1.constant as isize)
                                    as *mut zval,
                            ) as ::core::ffi::c_int
                                != IS_STRING
                            {
                                _convert_to_string(
                                    (*op_array)
                                        .literals
                                        .offset((*last_op).op1.constant as isize)
                                        as *mut zval,
                                );
                            }
                        }
                        old_len = (*(*(*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize))
                        .value
                        .str_0)
                            .len;
                        l = old_len.wrapping_add(
                            (*(*(*op_array).literals.offset((*opline).op1.constant as isize))
                                .value
                                .str_0)
                                .len,
                        );
                        if !((*(*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize))
                        .u1
                        .v
                        .type_flags as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int)
                        {
                            let mut tmp: *mut zend_string =
                                zend_string_alloc(l, 0 as ::core::ffi::c_int != 0)
                                    as *mut zend_string;
                            memcpy(
                                &raw mut (*tmp).val as *mut ::core::ffi::c_char
                                    as *mut ::core::ffi::c_void,
                                &raw mut (*(*(*op_array)
                                    .literals
                                    .offset((*last_op).op1.constant as isize))
                                .value
                                .str_0)
                                    .val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                old_len,
                            );
                            let ref mut fresh16 = (*(*op_array)
                                .literals
                                .offset((*last_op).op1.constant as isize))
                            .value
                            .str_0;
                            *fresh16 = tmp as *mut zend_string;
                        } else {
                            let ref mut fresh17 = (*(*op_array)
                                .literals
                                .offset((*last_op).op1.constant as isize))
                            .value
                            .str_0;
                            *fresh17 = zend_string_extend(
                                (*(*op_array)
                                    .literals
                                    .offset((*last_op).op1.constant as isize))
                                .value
                                .str_0 as *mut zend_string,
                                l,
                                0 as ::core::ffi::c_int != 0,
                            ) as *mut zend_string;
                        }
                        (*(*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize))
                        .u1
                        .type_info = IS_STRING_EX as uint32_t;
                        memcpy(
                            (&raw mut (*(*(*op_array)
                                .literals
                                .offset((*last_op).op1.constant as isize))
                            .value
                            .str_0)
                                .val as *mut ::core::ffi::c_char)
                                .offset(old_len as isize)
                                as *mut ::core::ffi::c_void,
                            &raw mut (*(*(*op_array)
                                .literals
                                .offset((*opline).op1.constant as isize))
                            .value
                            .str_0)
                                .val as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (*(*(*op_array).literals.offset((*opline).op1.constant as isize))
                                .value
                                .str_0)
                                .len,
                        );
                        *(&raw mut (*(*(*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize))
                        .value
                        .str_0)
                            .val as *mut ::core::ffi::c_char)
                            .offset(l as isize) = '\0' as i32 as ::core::ffi::c_char;
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        let mut __z: *mut zval =
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval;
                        let mut __s: *mut zend_string =
                            zend_new_interned_string.expect("non-null function pointer")(
                                (*(*op_array)
                                    .literals
                                    .offset((*last_op).op1.constant as isize))
                                .value
                                .str_0 as *mut zend_string,
                            ) as *mut zend_string;
                        (*__z).value.str_0 = __s as *mut zend_string;
                        (*__z).u1.type_info = (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                        {
                            IS_INTERNED_STRING_EX
                        } else {
                            IS_STRING_EX
                        }) as uint32_t;
                        (*(*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                        (*last_op).opcode = ZEND_NOP as uint8_t;
                        (*last_op).op1_type = IS_UNUSED as uint8_t;
                        (*last_op).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*last_op).op2_type = IS_UNUSED as uint8_t;
                        (*last_op).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*last_op).result_type = IS_UNUSED as uint8_t;
                        (*last_op).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                    last_op = opline;
                }
                current_block = 4187073793469983967;
            }
            ZEND_MATCH_ERROR => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    src = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    let ref mut fresh18 = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh18 = ::core::ptr::null_mut::<zend_op>();
                }
                current_block = 4187073793469983967;
            }
            ZEND_FREE => {
                if !((*opline).extended_value == ZEND_FREE_VOID_CAST as uint32_t) {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR {
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_present(src.is_null()) {
                            match (*src).opcode as ::core::ffi::c_int {
                                ZEND_BOOL | ZEND_BOOL_NOT => {
                                    let ref mut fresh19 = *Tsource.offset(
                                        ((*opline).op1.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    );
                                    *fresh19 = ::core::ptr::null_mut::<zend_op>();
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    *opt_count = (*opt_count).wrapping_add(1);
                                }
                                ZEND_ASSIGN
                                | ZEND_ASSIGN_DIM
                                | ZEND_ASSIGN_OBJ
                                | ZEND_ASSIGN_STATIC_PROP
                                | ZEND_ASSIGN_OP
                                | ZEND_ASSIGN_DIM_OP
                                | ZEND_ASSIGN_OBJ_OP
                                | ZEND_ASSIGN_STATIC_PROP_OP
                                | ZEND_PRE_INC
                                | ZEND_PRE_DEC
                                | ZEND_PRE_INC_OBJ
                                | ZEND_PRE_DEC_OBJ
                                | ZEND_PRE_INC_STATIC_PROP
                                | ZEND_PRE_DEC_STATIC_PROP => {
                                    if !(src < (*op_array).opcodes.offset((*block).start as isize))
                                    {
                                        (*src).result_type = IS_UNUSED as uint8_t;
                                        let ref mut fresh20 = *Tsource.offset(
                                            ((*opline).op1.var as usize)
                                                .wrapping_div(
                                                    ::core::mem::size_of::<zval>() as usize
                                                )
                                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                                as uint32_t
                                                as isize,
                                        );
                                        *fresh20 = ::core::ptr::null_mut::<zend_op>();
                                        (*opline).opcode = ZEND_NOP as uint8_t;
                                        (*opline).op1_type = IS_UNUSED as uint8_t;
                                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                        (*opline).op2_type = IS_UNUSED as uint8_t;
                                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                        (*opline).result_type = IS_UNUSED as uint8_t;
                                        (*opline).result.num =
                                            -(1 as ::core::ffi::c_int) as uint32_t;
                                        *opt_count = (*opt_count).wrapping_add(1);
                                    }
                                }
                                _ => {}
                            }
                        }
                    } else if (*opline).op1_type as ::core::ffi::c_int == IS_VAR {
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if src >= (*op_array).opcodes.offset((*block).start as isize)
                            && (*src).opcode as ::core::ffi::c_int != ZEND_FETCH_R
                            && (*src).opcode as ::core::ffi::c_int != ZEND_FETCH_STATIC_PROP_R
                            && (*src).opcode as ::core::ffi::c_int != ZEND_FETCH_DIM_R
                            && (*src).opcode as ::core::ffi::c_int != ZEND_FETCH_OBJ_R
                            && (*src).opcode as ::core::ffi::c_int != ZEND_NEW
                            && (*src).opcode as ::core::ffi::c_int != ZEND_FETCH_THIS
                        {
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            if (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN {
                                if (*src).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR)
                                    != 0
                                {
                                    (*src).opcode = ZEND_FREE as uint8_t;
                                } else {
                                    (*src).opcode = ZEND_NOP as uint8_t;
                                    (*src).op1_type = IS_UNUSED as uint8_t;
                                    (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*src).op2_type = IS_UNUSED as uint8_t;
                                    (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*src).result_type = IS_UNUSED as uint8_t;
                                    (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                }
                            }
                        }
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_FETCH_LIST_R | ZEND_FETCH_LIST_W => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    let ref mut fresh21 = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh21 = ::core::ptr::null_mut::<zend_op>();
                }
                current_block = 4187073793469983967;
            }
            ZEND_FAST_CALL => {
                if (*opline).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    let ref mut fresh22 = *Tsource.offset(
                        ((*opline).op2.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh22 = ::core::ptr::null_mut::<zend_op>();
                }
                current_block = 4187073793469983967;
            }
            ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    let ref mut fresh23 = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh23 = ::core::ptr::null_mut::<zend_op>();
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    let mut target: ::core::ffi::c_int = get_const_switch_target(
                        cfg,
                        op_array,
                        block,
                        opline,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op2.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    (*opline).opcode = ZEND_JMP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*block).successors_count = 1 as ::core::ffi::c_int;
                    *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = target;
                }
                current_block = 4187073793469983967;
            }
            ZEND_EXT_STMT => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    let ref mut fresh24 = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh24 = ::core::ptr::null_mut::<zend_op>();
                    current_block = 4187073793469983967;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_CASE | ZEND_CASE_STRICT | ZEND_COPY_TMP => {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                    let ref mut fresh25 = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    *fresh25 = ::core::ptr::null_mut::<zend_op>();
                    current_block = 4187073793469983967;
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                {
                    current_block = 13364955594635188212;
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == IS_FALSE
                        || zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_TRUE)
                {
                    (*opline).opcode = (if ((*opline).opcode as ::core::ffi::c_int
                        != ZEND_IS_NOT_EQUAL)
                        as ::core::ffi::c_int
                        == (zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_TRUE) as ::core::ffi::c_int
                    {
                        ZEND_BOOL
                    } else {
                        ZEND_BOOL_NOT
                    }) as uint8_t;
                    (*opline).op1_type = (*opline).op2_type;
                    (*opline).op1 = (*opline).op2;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                    current_block = 12717666219052991185;
                } else if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && (zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        == IS_FALSE
                        || zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_TRUE)
                {
                    (*opline).opcode = (if ((*opline).opcode as ::core::ffi::c_int
                        != ZEND_IS_NOT_EQUAL)
                        as ::core::ffi::c_int
                        == (zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_TRUE) as ::core::ffi::c_int
                    {
                        ZEND_BOOL
                    } else {
                        ZEND_BOOL_NOT
                    }) as uint8_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                    current_block = 12717666219052991185;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_IS_EQUAL | ZEND_IS_NOT_EQUAL => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                {
                    current_block = 13364955594635188212;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_IS_IDENTICAL => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                {
                    current_block = 13364955594635188212;
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (zval_get_type(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        <= IS_TRUE
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            >= IS_NULL)
                {
                    (*opline).opcode = ZEND_TYPE_CHECK as uint8_t;
                    (*opline).extended_value = ((1 as ::core::ffi::c_int)
                        << zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int)
                        as uint32_t;
                    (*opline).op1_type = (*opline).op2_type;
                    (*opline).op1 = (*opline).op2;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                    current_block = 9497109352828989567;
                } else if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                    && (zval_get_type(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval
                    ) as ::core::ffi::c_int
                        <= IS_TRUE
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            >= IS_NULL)
                {
                    (*opline).opcode = ZEND_TYPE_CHECK as uint8_t;
                    (*opline).extended_value = ((1 as ::core::ffi::c_int)
                        << zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int)
                        as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                    current_block = 9497109352828989567;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_TYPE_CHECK => {
                current_block = 9497109352828989567;
            }
            ZEND_BOOL | ZEND_BOOL_NOT => {
                current_block = 12717666219052991185;
            }
            ZEND_JMPZ | ZEND_JMPNZ => {
                loop {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                        *opt_count = (*opt_count).wrapping_add(1);
                        (*block).successors_count = 1 as ::core::ffi::c_int;
                        if zend_is_true(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == ((*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ)
                                as ::core::ffi::c_int
                        {
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                                *(*block).successors.offset(1 as ::core::ffi::c_int as isize);
                            (*block).len = (*block).len.wrapping_sub(1);
                            (*(*cfg).blocks.offset(
                                *(*block).successors.offset(0 as ::core::ffi::c_int as isize)
                                    as isize,
                            ))
                            .flags |= ZEND_BB_FOLLOW as uint32_t;
                            break;
                        } else {
                            let mut next: *mut zend_basic_block = (*cfg).blocks.offset(
                                *(*block).successors.offset(1 as ::core::ffi::c_int as isize)
                                    as isize,
                            );
                            (*next).flags &= !ZEND_BB_FOLLOW as uint32_t;
                            if (*next).flags & (ZEND_BB_TARGET | ZEND_BB_PROTECTED) as uint32_t == 0
                            {
                                (*next).flags = ((*next).flags as ::core::ffi::c_uint
                                    & !ZEND_BB_REACHABLE)
                                    as uint32_t;
                            }
                            (*opline).opcode = ZEND_JMP as uint8_t;
                            (*opline).op1_type = (*opline).op2_type;
                            (*opline).op1 = (*opline).op2;
                            break;
                        }
                    } else {
                        if !((*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                            && !zend_bitset_in(
                                used_ext,
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t,
                            ))
                        {
                            break;
                        }
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_absent(src.is_null()) {
                            break;
                        }
                        if (*src).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                            let ref mut fresh36 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh36 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*opline).opcode =
                                (if (*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ {
                                    ZEND_JMPNZ
                                } else {
                                    ZEND_JMPZ
                                }) as uint8_t;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        } else {
                            if !((*src).opcode as ::core::ffi::c_int == ZEND_BOOL
                                || (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN)
                            {
                                break;
                            }
                            let ref mut fresh37 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh37 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_JMPZ_EX | ZEND_JMPNZ_EX => {
                loop {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                        let mut is_jmpz_ex: bool =
                            (*opline).opcode as ::core::ffi::c_int == ZEND_JMPZ_EX;
                        if !(zend_is_true(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == is_jmpz_ex as ::core::ffi::c_int)
                        {
                            break;
                        }
                        *opt_count = (*opt_count).wrapping_add(1);
                        (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .u1
                            .type_info = (if crate::zend_type_core::value_is_nonzero(is_jmpz_ex as ::core::ffi::c_int) {
                            IS_TRUE
                        } else {
                            IS_FALSE
                        }) as uint32_t;
                        (*opline).op2.num = 0 as uint32_t;
                        (*block).successors_count = 1 as ::core::ffi::c_int;
                        *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                            *(*block).successors.offset(1 as ::core::ffi::c_int as isize);
                        (*(*cfg).blocks.offset(
                            *(*block).successors.offset(0 as ::core::ffi::c_int as isize) as isize,
                        ))
                        .flags |= ZEND_BB_FOLLOW as uint32_t;
                        break;
                    } else {
                        if !((*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                            && (!zend_bitset_in(
                                used_ext,
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t,
                            ) || (*opline).result.var == (*opline).op1.var))
                        {
                            break;
                        }
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_absent(src.is_null()) {
                            break;
                        }
                        if !((*src).opcode as ::core::ffi::c_int == ZEND_BOOL
                            || (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN)
                        {
                            break;
                        }
                        let ref mut fresh38 = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh38 = ::core::ptr::null_mut::<zend_op>();
                        (*opline).op1_type = (*src).op1_type;
                        (*opline).op1 = (*src).op1;
                        (*src).opcode = ZEND_NOP as uint8_t;
                        (*src).op1_type = IS_UNUSED as uint8_t;
                        (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).op2_type = IS_UNUSED as uint8_t;
                        (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*src).result_type = IS_UNUSED as uint8_t;
                        (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_CONCAT | ZEND_FAST_CONCAT => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                {
                    current_block = 13364955594635188212;
                } else {
                    if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                        && (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                    {
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_present(src.is_null())
                            && ((*src).opcode as ::core::ffi::c_int == ZEND_CONCAT
                                || (*src).opcode as ::core::ffi::c_int == ZEND_FAST_CONCAT)
                            && (*src).op2_type as ::core::ffi::c_int == IS_CONST
                        {
                            let mut l_0: size_t = 0;
                            let mut old_len_0: size_t = 0;
                            if zval_get_type(
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval,
                            ) as ::core::ffi::c_int
                                != IS_STRING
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
                            if zval_get_type(
                                (*op_array).literals.offset((*src).op2.constant as isize)
                                    as *mut zval,
                            ) as ::core::ffi::c_int
                                != IS_STRING
                            {
                                if zval_get_type(
                                    (*op_array).literals.offset((*src).op2.constant as isize)
                                        as *mut zval,
                                ) as ::core::ffi::c_int
                                    != IS_STRING
                                {
                                    _convert_to_string(
                                        (*op_array).literals.offset((*src).op2.constant as isize)
                                            as *mut zval,
                                    );
                                }
                            }
                            let ref mut fresh39 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh39 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            old_len_0 =
                                (*(*(*op_array).literals.offset((*src).op2.constant as isize))
                                    .value
                                    .str_0)
                                    .len;
                            l_0 = old_len_0.wrapping_add(
                                (*(*(*op_array).literals.offset((*opline).op2.constant as isize))
                                    .value
                                    .str_0)
                                    .len,
                            );
                            if !((*(*op_array).literals.offset((*src).op2.constant as isize))
                                .u1
                                .v
                                .type_flags as ::core::ffi::c_int
                                != 0 as ::core::ffi::c_int)
                            {
                                let mut tmp_2: *mut zend_string =
                                    zend_string_alloc(l_0, 0 as ::core::ffi::c_int != 0)
                                        as *mut zend_string;
                                memcpy(
                                    &raw mut (*tmp_2).val as *mut ::core::ffi::c_char
                                        as *mut ::core::ffi::c_void,
                                    &raw mut (*(*(*op_array)
                                        .literals
                                        .offset((*src).op2.constant as isize))
                                    .value
                                    .str_0)
                                        .val
                                        as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    old_len_0,
                                );
                                let ref mut fresh40 =
                                    (*(*op_array).literals.offset((*src).op2.constant as isize))
                                        .value
                                        .str_0;
                                *fresh40 = tmp_2 as *mut zend_string;
                            } else {
                                let ref mut fresh41 =
                                    (*(*op_array).literals.offset((*src).op2.constant as isize))
                                        .value
                                        .str_0;
                                *fresh41 = zend_string_extend(
                                    (*(*op_array).literals.offset((*src).op2.constant as isize))
                                        .value
                                        .str_0
                                        as *mut zend_string,
                                    l_0,
                                    0 as ::core::ffi::c_int != 0,
                                ) as *mut zend_string;
                            }
                            (*(*op_array).literals.offset((*src).op2.constant as isize))
                                .u1
                                .type_info = IS_STRING_EX as uint32_t;
                            memcpy(
                                (&raw mut (*(*(*op_array)
                                    .literals
                                    .offset((*src).op2.constant as isize))
                                .value
                                .str_0)
                                    .val
                                    as *mut ::core::ffi::c_char)
                                    .offset(old_len_0 as isize)
                                    as *mut ::core::ffi::c_void,
                                &raw mut (*(*(*op_array)
                                    .literals
                                    .offset((*opline).op2.constant as isize))
                                .value
                                .str_0)
                                    .val as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                (*(*(*op_array).literals.offset((*opline).op2.constant as isize))
                                    .value
                                    .str_0)
                                    .len,
                            );
                            *(&raw mut (*(*(*op_array)
                                .literals
                                .offset((*src).op2.constant as isize))
                            .value
                            .str_0)
                                .val as *mut ::core::ffi::c_char)
                                .offset(l_0 as isize) = '\0' as i32 as ::core::ffi::c_char;
                            zval_ptr_dtor_str(
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval,
                            );
                            let mut __z_0: *mut zval =
                                (*op_array).literals.offset((*opline).op2.constant as isize)
                                    as *mut zval;
                            let mut __s_0: *mut zend_string = zend_new_interned_string
                                .expect("non-null function pointer")(
                                (*(*op_array).literals.offset((*src).op2.constant as isize))
                                    .value
                                    .str_0 as *mut zend_string,
                            )
                                as *mut zend_string;
                            (*__z_0).value.str_0 = __s_0 as *mut zend_string;
                            (*__z_0).u1.type_info = (if crate::zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
                            {
                                IS_INTERNED_STRING_EX
                            } else {
                                IS_STRING_EX
                            }) as uint32_t;
                            (*(*op_array).literals.offset((*src).op2.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                    }
                    if (*opline).op1_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_present(src.is_null())
                            && (*src).opcode as ::core::ffi::c_int == ZEND_CAST
                            && (*src).extended_value == IS_STRING as uint32_t
                            && (*src).op1_type as ::core::ffi::c_int != IS_CONST
                        {
                            let ref mut fresh42 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh42 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                    }
                    if (*opline).op2_type as ::core::ffi::c_int & (IS_TMP_VAR | IS_VAR) != 0 {
                        src = *Tsource.offset(
                            ((*opline).op2.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_present(src.is_null())
                            && (*src).opcode as ::core::ffi::c_int == ZEND_CAST
                            && (*src).extended_value == IS_STRING as uint32_t
                            && (*src).op1_type as ::core::ffi::c_int != IS_CONST
                        {
                            let mut src_0: *mut zend_op = *Tsource.offset(
                                ((*opline).op2.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            let ref mut fresh43 = *Tsource.offset(
                                ((*opline).op2.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh43 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op2_type = (*src_0).op1_type;
                            (*opline).op2 = (*src_0).op1;
                            (*src_0).opcode = ZEND_NOP as uint8_t;
                            (*src_0).op1_type = IS_UNUSED as uint8_t;
                            (*src_0).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src_0).op2_type = IS_UNUSED as uint8_t;
                            (*src_0).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src_0).result_type = IS_UNUSED as uint8_t;
                            (*src_0).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                    }
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_STRING
                        && (*(*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .value
                            .str_0)
                            .len
                            == 0 as size_t
                    {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        (*opline).opcode = ZEND_CAST as uint8_t;
                        (*opline).extended_value = IS_STRING as uint32_t;
                        (*opline).op1_type = (*opline).op2_type;
                        (*opline).op1 = (*opline).op2;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.var = 0 as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    } else if (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                        && zval_get_type(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        ) as ::core::ffi::c_int
                            == IS_STRING
                        && (*(*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .str_0)
                            .len
                            == 0 as size_t
                    {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op2.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        (*opline).opcode = ZEND_CAST as uint8_t;
                        (*opline).extended_value = IS_STRING as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.var = 0 as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    } else if (*opline).opcode as ::core::ffi::c_int == ZEND_CONCAT
                        && ((*opline).op1_type as ::core::ffi::c_int == IS_CONST
                            || (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                                && !(*Tsource.offset(
                                    ((*opline).op1.var as usize)
                                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                        as uint32_t as isize,
                                ))
                                .is_null()
                                && ((**Tsource.offset(
                                    ((*opline).op1.var as usize)
                                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                        as uint32_t as isize,
                                ))
                                .opcode as ::core::ffi::c_int
                                    == ZEND_FAST_CONCAT
                                    || (**Tsource.offset(
                                        ((*opline).op1.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_ROPE_END
                                    || (**Tsource.offset(
                                        ((*opline).op1.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_FETCH_CONSTANT
                                    || (**Tsource.offset(
                                        ((*opline).op1.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_FETCH_CLASS_CONSTANT))
                        && ((*opline).op2_type as ::core::ffi::c_int == IS_CONST
                            || (*opline).op2_type as ::core::ffi::c_int == IS_TMP_VAR
                                && !(*Tsource.offset(
                                    ((*opline).op2.var as usize)
                                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                        as uint32_t as isize,
                                ))
                                .is_null()
                                && ((**Tsource.offset(
                                    ((*opline).op2.var as usize)
                                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                        as uint32_t as isize,
                                ))
                                .opcode as ::core::ffi::c_int
                                    == ZEND_FAST_CONCAT
                                    || (**Tsource.offset(
                                        ((*opline).op2.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_ROPE_END
                                    || (**Tsource.offset(
                                        ((*opline).op2.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_FETCH_CONSTANT
                                    || (**Tsource.offset(
                                        ((*opline).op2.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    ))
                                    .opcode
                                        as ::core::ffi::c_int
                                        == ZEND_FETCH_CLASS_CONSTANT))
                    {
                        (*opline).opcode = ZEND_FAST_CONCAT as uint8_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                    current_block = 4187073793469983967;
                }
            }
            ZEND_ADD
            | ZEND_SUB
            | ZEND_MUL
            | ZEND_DIV
            | ZEND_MOD
            | ZEND_SL
            | ZEND_SR
            | ZEND_IS_SMALLER
            | ZEND_IS_SMALLER_OR_EQUAL
            | ZEND_IS_NOT_IDENTICAL
            | ZEND_BOOL_XOR
            | ZEND_BW_OR
            | ZEND_BW_AND
            | ZEND_BW_XOR => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST
                    && (*opline).op2_type as ::core::ffi::c_int == IS_CONST
                {
                    result = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    current_block = 13364955594635188212;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_BW_NOT => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    result_0 = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    current_block = 12920282219853634171;
                } else {
                    current_block = 4187073793469983967;
                }
            }
            ZEND_CAST => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    let mut result_1: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    if zend_optimizer_eval_cast(
                        &raw mut result_1,
                        (*opline).extended_value,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                        (*opline).extended_value = 0 as uint32_t;
                        zend_optimizer_update_op1_const(
                            op_array,
                            opline as *mut zend_op,
                            &raw mut result_1,
                        );
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_STRLEN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                    let mut result_2: zval = _zval_struct {
                        value: _zend_value { lval: 0 },
                        u1: C2RustUnnamed_0 { type_info: 0 },
                        u2: C2RustUnnamed { next: 0 },
                    };
                    if zend_optimizer_eval_strlen(
                        &raw mut result_2,
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    ) as ::core::ffi::c_int
                        == SUCCESS as ::core::ffi::c_int
                    {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*opline).op1.constant as isize)
                                as *mut zval,
                        );
                        (*(*op_array).literals.offset((*opline).op1.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                        (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                        zend_optimizer_update_op1_const(
                            op_array,
                            opline as *mut zend_op,
                            &raw mut result_2,
                        );
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_RETURN => {
                if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR {
                    src = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    if crate::zend_type_core::ptr_is_present(src.is_null()) && (*src).opcode as ::core::ffi::c_int == ZEND_QM_ASSIGN {
                        let mut op: *mut zend_op = src.offset(1 as ::core::ffi::c_int as isize);
                        let mut optimize: bool = 1 as ::core::ffi::c_int != 0;
                        while op < opline {
                            if (*op).op1_type as ::core::ffi::c_int
                                == (*opline).op1_type as ::core::ffi::c_int
                                && (*op).op1.var == (*opline).op1.var
                                || (*op).op2_type as ::core::ffi::c_int
                                    == (*opline).op1_type as ::core::ffi::c_int
                                    && (*op).op2.var == (*opline).op1.var
                            {
                                optimize = 0 as ::core::ffi::c_int != 0;
                                break;
                            } else {
                                op = op.offset(1);
                            }
                        }
                        if optimize {
                            let ref mut fresh44 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh44 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                    }
                }
                current_block = 4187073793469983967;
            }
            ZEND_QM_ASSIGN => {
                if (*opline).op1_type as ::core::ffi::c_int
                    == (*opline).result_type as ::core::ffi::c_int
                    && (*opline).op1.var == (*opline).result.var
                {
                    (*opline).opcode = ZEND_NOP as uint8_t;
                    (*opline).op1_type = IS_UNUSED as uint8_t;
                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*opline).result_type = IS_UNUSED as uint8_t;
                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    *opt_count = (*opt_count).wrapping_add(1);
                } else if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                    && (*opline).result_type as ::core::ffi::c_int == IS_TMP_VAR
                    && !zend_bitset_in(
                        used_ext,
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t,
                    )
                {
                    src = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    if crate::zend_type_core::ptr_is_present(src.is_null())
                        && (*src).opcode as ::core::ffi::c_int != ZEND_COPY_TMP
                        && (*src).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_ELEMENT
                        && (*src).opcode as ::core::ffi::c_int != ZEND_ADD_ARRAY_UNPACK
                        && ((*src).opcode as ::core::ffi::c_int != ZEND_DECLARE_LAMBDA_FUNCTION
                            || src == opline.offset(-(1 as ::core::ffi::c_int as isize)))
                    {
                        (*src).result.var = (*opline).result.var;
                        let ref mut fresh45 = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh45 = ::core::ptr::null_mut::<zend_op>();
                        let ref mut fresh46 = *Tsource.offset(
                            ((*opline).result.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh46 = src;
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                    }
                }
                current_block = 4187073793469983967;
            }
            _ => {
                current_block = 4187073793469983967;
            }
        }
        match current_block {
            12717666219052991185 => {
                loop {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_CONST {
                        current_block = 12920282219853634171;
                        break;
                    }
                    if !((*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                        && !zend_bitset_in(
                            used_ext,
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t,
                        ))
                    {
                        current_block = 4187073793469983967;
                        break;
                    }
                    src = *Tsource.offset(
                        ((*opline).op1.var as usize)
                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                            as uint32_t as isize,
                    );
                    if crate::zend_type_core::ptr_is_absent(src.is_null()) {
                        current_block = 4187073793469983967;
                        break;
                    }
                    match (*src).opcode as ::core::ffi::c_int {
                        ZEND_BOOL_NOT => {
                            let ref mut fresh27 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh27 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*opline).opcode =
                                (if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL {
                                    ZEND_BOOL_NOT
                                } else {
                                    ZEND_BOOL
                                }) as uint8_t;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                        ZEND_BOOL => {
                            let ref mut fresh28 = *Tsource.offset(
                                ((*opline).op1.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh28 = ::core::ptr::null_mut::<zend_op>();
                            (*opline).op1_type = (*src).op1_type;
                            (*opline).op1 = (*src).op1;
                            (*src).opcode = ZEND_NOP as uint8_t;
                            (*src).op1_type = IS_UNUSED as uint8_t;
                            (*src).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).op2_type = IS_UNUSED as uint8_t;
                            (*src).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*src).result_type = IS_UNUSED as uint8_t;
                            (*src).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                        }
                        ZEND_IS_EQUAL => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                (*src).opcode = ZEND_IS_NOT_EQUAL as uint8_t;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh29 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh29 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_IS_NOT_EQUAL => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                (*src).opcode = ZEND_IS_EQUAL as uint8_t;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh30 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh30 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_IS_IDENTICAL => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                (*src).opcode = ZEND_IS_NOT_IDENTICAL as uint8_t;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh31 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh31 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_IS_NOT_IDENTICAL => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                (*src).opcode = ZEND_IS_IDENTICAL as uint8_t;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh32 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh32 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_IS_SMALLER => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                let mut tmp_type: uint8_t = 0;
                                let mut tmp_0: uint32_t = 0;
                                (*src).opcode = ZEND_IS_SMALLER_OR_EQUAL as uint8_t;
                                tmp_type = (*src).op1_type;
                                (*src).op1_type = (*src).op2_type;
                                (*src).op2_type = tmp_type;
                                tmp_0 = (*src).op1.num;
                                (*src).op1.num = (*src).op2.num;
                                (*src).op2.num = tmp_0;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh33 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh33 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_IS_SMALLER_OR_EQUAL => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                let mut tmp_type_0: uint8_t = 0;
                                let mut tmp_1: uint32_t = 0;
                                (*src).opcode = ZEND_IS_SMALLER as uint8_t;
                                tmp_type_0 = (*src).op1_type;
                                (*src).op1_type = (*src).op2_type;
                                (*src).op2_type = tmp_type_0;
                                tmp_1 = (*src).op1.num;
                                (*src).op1.num = (*src).op2.num;
                                (*src).op2.num = tmp_1;
                            }
                            (*src).result_type = (*opline).result_type;
                            (*src).result = (*opline).result;
                            let ref mut fresh34 = *Tsource.offset(
                                ((*src).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t as isize,
                            );
                            *fresh34 = src;
                            (*opline).opcode = ZEND_NOP as uint8_t;
                            (*opline).op1_type = IS_UNUSED as uint8_t;
                            (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).op2_type = IS_UNUSED as uint8_t;
                            (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            *opt_count = (*opt_count).wrapping_add(1);
                            current_block = 4187073793469983967;
                            break;
                        }
                        ZEND_ISSET_ISEMPTY_CV
                        | ZEND_ISSET_ISEMPTY_VAR
                        | ZEND_ISSET_ISEMPTY_DIM_OBJ
                        | ZEND_ISSET_ISEMPTY_PROP_OBJ
                        | ZEND_ISSET_ISEMPTY_STATIC_PROP
                        | ZEND_INSTANCEOF
                        | ZEND_TYPE_CHECK
                        | ZEND_DEFINED
                        | ZEND_IN_ARRAY
                        | ZEND_ARRAY_KEY_EXISTS => {
                            if (*opline).opcode as ::core::ffi::c_int == ZEND_BOOL_NOT {
                                current_block = 4187073793469983967;
                                break;
                            } else {
                                current_block = 17297573105595541569;
                                break;
                            }
                        }
                        _ => {
                            current_block = 4187073793469983967;
                            break;
                        }
                    }
                }
                match current_block {
                    12920282219853634171 => {}
                    4187073793469983967 => {}
                    _ => {
                        (*src).result_type = (*opline).result_type;
                        (*src).result = (*opline).result;
                        let ref mut fresh35 = *Tsource.offset(
                            ((*src).result.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        *fresh35 = src;
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        *opt_count = (*opt_count).wrapping_add(1);
                        current_block = 4187073793469983967;
                    }
                }
            }
            9497109352828989567 => {
                if (*opline).extended_value == ((1 as ::core::ffi::c_int) << IS_TRUE) as uint32_t
                    || (*opline).extended_value
                        == ((1 as ::core::ffi::c_int) << IS_FALSE) as uint32_t
                {
                    if (*opline).op1_type as ::core::ffi::c_int == IS_TMP_VAR
                        && !zend_bitset_in(
                            used_ext,
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t,
                        )
                    {
                        src = *Tsource.offset(
                            ((*opline).op1.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t as isize,
                        );
                        if crate::zend_type_core::ptr_is_present(src.is_null()) {
                            match (*src).opcode as ::core::ffi::c_int {
                                ZEND_BOOL | ZEND_BOOL_NOT => {
                                    (*src).opcode = (if ((*src).opcode as ::core::ffi::c_int
                                        == ZEND_BOOL)
                                        as ::core::ffi::c_int
                                        == ((*opline).extended_value
                                            == ((1 as ::core::ffi::c_int) << IS_TRUE) as uint32_t)
                                            as ::core::ffi::c_int
                                    {
                                        ZEND_BOOL
                                    } else {
                                        ZEND_BOOL_NOT
                                    })
                                        as uint8_t;
                                    (*src).result_type = (*opline).result_type;
                                    (*src).result = (*opline).result;
                                    let ref mut fresh26 = *Tsource.offset(
                                        ((*src).result.var as usize)
                                            .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                            .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                            as uint32_t
                                            as isize,
                                    );
                                    *fresh26 = src;
                                    (*opline).opcode = ZEND_NOP as uint8_t;
                                    (*opline).op1_type = IS_UNUSED as uint8_t;
                                    (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).op2_type = IS_UNUSED as uint8_t;
                                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    (*opline).result_type = IS_UNUSED as uint8_t;
                                    (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                                    *opt_count = (*opt_count).wrapping_add(1);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                current_block = 4187073793469983967;
            }
            13364955594635188212 => {
                if zend_optimizer_eval_binary_op(
                    &raw mut result,
                    (*opline).opcode,
                    (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval,
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op2.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op2.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                    (*opline).op2_type = IS_UNUSED as uint8_t;
                    (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    zend_optimizer_update_op1_const(
                        op_array,
                        opline as *mut zend_op,
                        &raw mut result,
                    );
                    *opt_count = (*opt_count).wrapping_add(1);
                }
                current_block = 4187073793469983967;
            }
            _ => {}
        }
        match current_block {
            12920282219853634171 => {
                if zend_optimizer_eval_unary_op(
                    &raw mut result_0,
                    (*opline).opcode,
                    (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int
                {
                    zval_ptr_dtor_nogc(
                        (*op_array).literals.offset((*opline).op1.constant as isize) as *mut zval,
                    );
                    (*(*op_array).literals.offset((*opline).op1.constant as isize))
                        .u1
                        .type_info = IS_NULL as uint32_t;
                    (*opline).opcode = ZEND_QM_ASSIGN as uint8_t;
                    zend_optimizer_update_op1_const(
                        op_array,
                        opline as *mut zend_op,
                        &raw mut result_0,
                    );
                    *opt_count = (*opt_count).wrapping_add(1);
                }
            }
            _ => {}
        }
        if (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
            let ref mut fresh47 = *Tsource.offset(
                ((*opline).result.var as usize)
                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize) as uint32_t
                    as isize,
            );
            *fresh47 = opline;
        }
        opline = opline.offset(1);
    }
}
unsafe extern "C" fn assemble_code_blocks(
    mut cfg: *mut zend_cfg,
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut blocks: *mut zend_basic_block = (*cfg).blocks;
    let mut end: *mut zend_basic_block = blocks.offset((*cfg).blocks_count as isize);
    let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut new_opcodes: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut len: uint32_t = 0 as uint32_t;
    b = blocks;
    while b < end {
        if !(crate::zend_type_core::value_is_zero((*b).len)) {
            if (*b).flags & (ZEND_BB_REACHABLE as uint32_t | ZEND_BB_UNREACHABLE_FREE as uint32_t)
                != 0
            {
                opline = (*op_array)
                    .opcodes
                    .offset((*b).start as isize)
                    .offset((*b).len as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize))
                    as *mut zend_op;
                if (*opline).opcode as ::core::ffi::c_int == ZEND_JMP {
                    let mut next: *mut zend_basic_block =
                        b.offset(1 as ::core::ffi::c_int as isize);
                    while next < end && crate::zend_type_core::flags_are_clear((*next).flags, ZEND_BB_REACHABLE as uint32_t) {
                        next = next.offset(1);
                    }
                    if next < end
                        && next
                            == blocks
                                .offset(*(*b).successors.offset(0 as ::core::ffi::c_int as isize)
                                    as isize)
                    {
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*b).len = (*b).len.wrapping_sub(1);
                    }
                } else if crate::zend_type_core::value_is_one((*b).len)
                    && (*opline).opcode as ::core::ffi::c_int == ZEND_NOP
                {
                    (*b).len = (*b).len.wrapping_sub(1);
                }
                len = len.wrapping_add((*b).len);
            } else {
                let mut op: *mut zend_op = (*op_array).opcodes.offset((*b).start as isize);
                let mut end_0: *mut zend_op = op.offset((*b).len as isize);
                while op < end_0 {
                    if (*op).op1_type as ::core::ffi::c_int == IS_CONST {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*op).op1.constant as isize) as *mut zval,
                        );
                        (*(*op_array).literals.offset((*op).op1.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                    }
                    if (*op).op2_type as ::core::ffi::c_int == IS_CONST {
                        zval_ptr_dtor_nogc(
                            (*op_array).literals.offset((*op).op2.constant as isize) as *mut zval,
                        );
                        (*(*op_array).literals.offset((*op).op2.constant as isize))
                            .u1
                            .type_info = IS_NULL as uint32_t;
                    }
                    op = op.offset(1);
                }
            }
        }
        b = b.offset(1);
    }
    new_opcodes = (if 0 != 0 {
        if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize) <= 8 as usize {
            _emalloc_8()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 16 as usize
        {
            _emalloc_16()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 24 as usize
        {
            _emalloc_24()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 32 as usize
        {
            _emalloc_32()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 40 as usize
        {
            _emalloc_40()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 48 as usize
        {
            _emalloc_48()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 56 as usize
        {
            _emalloc_56()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 64 as usize
        {
            _emalloc_64()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 80 as usize
        {
            _emalloc_80()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 96 as usize
        {
            _emalloc_96()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 112 as usize
        {
            _emalloc_112()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 128 as usize
        {
            _emalloc_128()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 160 as usize
        {
            _emalloc_160()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 192 as usize
        {
            _emalloc_192()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 224 as usize
        {
            _emalloc_224()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 256 as usize
        {
            _emalloc_256()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 320 as usize
        {
            _emalloc_320()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 384 as usize
        {
            _emalloc_384()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 448 as usize
        {
            _emalloc_448()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 512 as usize
        {
            _emalloc_512()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 640 as usize
        {
            _emalloc_640()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 768 as usize
        {
            _emalloc_768()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 896 as usize
        {
            _emalloc_896()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1024 as usize
        {
            _emalloc_1024()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1280 as usize
        {
            _emalloc_1280()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1536 as usize
        {
            _emalloc_1536()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 1792 as usize
        {
            _emalloc_1792()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 2048 as usize
        {
            _emalloc_2048()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 2560 as usize
        {
            _emalloc_2560()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= 3072 as usize
        {
            _emalloc_3072()
        } else if (len as usize).wrapping_mul(::core::mem::size_of::<zend_op>() as usize)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (len as size_t).wrapping_mul(::core::mem::size_of::<zend_op>() as size_t),
            )
        } else {
            _emalloc_huge((len as size_t).wrapping_mul(::core::mem::size_of::<zend_op>() as size_t))
        }
    } else {
        _emalloc((len as size_t).wrapping_mul(::core::mem::size_of::<zend_op>() as size_t))
    }) as *mut zend_op;
    opline = new_opcodes;
    b = blocks;
    while b < end {
        if (*b).flags & (ZEND_BB_REACHABLE as uint32_t | ZEND_BB_UNREACHABLE_FREE as uint32_t) != 0
        {
            memcpy(
                opline as *mut ::core::ffi::c_void,
                (*op_array).opcodes.offset((*b).start as isize) as *const ::core::ffi::c_void,
                ((*b).len as size_t).wrapping_mul(::core::mem::size_of::<zend_op>() as size_t),
            );
            (*b).start = opline.offset_from(new_opcodes) as ::core::ffi::c_long as uint32_t;
            opline = opline.offset((*b).len as isize);
        }
        b = b.offset(1);
    }
    _efree((*op_array).opcodes as *mut ::core::ffi::c_void);
    (*op_array).opcodes = new_opcodes as *mut zend_op;
    (*op_array).last = len;
    b = blocks;
    while b < end {
        if !((*b).flags & ZEND_BB_REACHABLE as uint32_t == 0 || crate::zend_type_core::value_is_zero((*b).len)) {
            opline = (*op_array)
                .opcodes
                .offset((*b).start as isize)
                .offset((*b).len as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)) as *mut zend_op;
            match (*opline).opcode as ::core::ffi::c_int {
                ZEND_FAST_CALL | ZEND_JMP => {
                    (*opline).op1.jmp_offset = (new_opcodes.offset(
                        (*blocks.offset(
                            *(*b).successors.offset(0 as ::core::ffi::c_int as isize) as isize
                        ))
                        .start as isize,
                    ) as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as uint32_t;
                }
                ZEND_JMPZ
                | ZEND_JMPNZ
                | ZEND_JMPZ_EX
                | ZEND_JMPNZ_EX
                | ZEND_FE_RESET_R
                | ZEND_FE_RESET_RW
                | ZEND_JMP_SET
                | ZEND_COALESCE
                | ZEND_ASSERT_CHECK
                | ZEND_JMP_NULL
                | ZEND_BIND_INIT_STATIC_OR_JMP
                | ZEND_JMP_FRAMELESS => {
                    (*opline).op2.jmp_offset = (new_opcodes.offset(
                        (*blocks.offset(
                            *(*b).successors.offset(0 as ::core::ffi::c_int as isize) as isize
                        ))
                        .start as isize,
                    ) as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as uint32_t;
                }
                ZEND_CATCH => {
                    if crate::zend_type_core::flags_are_clear((*opline).extended_value, ZEND_LAST_CATCH as uint32_t) {
                        (*opline).op2.jmp_offset = (new_opcodes.offset(
                            (*blocks
                                .offset(*(*b).successors.offset(0 as ::core::ffi::c_int as isize)
                                    as isize))
                            .start as isize,
                        )
                            as *mut ::core::ffi::c_char)
                            .offset_from(opline as *mut ::core::ffi::c_char)
                            as ::core::ffi::c_long
                            as uint32_t;
                    }
                }
                ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                    (*opline).extended_value = (new_opcodes.offset(
                        (*blocks.offset(
                            *(*b).successors.offset(0 as ::core::ffi::c_int as isize) as isize
                        ))
                        .start as isize,
                    ) as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as uint32_t;
                }
                ZEND_SWITCH_LONG | ZEND_SWITCH_STRING | ZEND_MATCH => {
                    let mut jumptable: *mut HashTable =
                        (*(*op_array).literals.offset((*opline).op2.constant as isize))
                            .value
                            .arr as *mut HashTable;
                    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
                    let mut s: uint32_t = 0 as uint32_t;
                    let mut __ht: *const HashTable = jumptable;
                    let mut _count: uint32_t = (*__ht).nNumUsed;
                    let mut _size: size_t = (::core::mem::size_of::<zval>() as size_t)
                        .wrapping_add(
                            ((!(*__ht).u.flags & HASH_FLAG_PACKED as uint32_t) as size_t)
                                .wrapping_mul(
                                    (::core::mem::size_of::<Bucket>() as size_t)
                                        .wrapping_sub(::core::mem::size_of::<zval>() as size_t)
                                        .wrapping_div(HASH_FLAG_PACKED as size_t),
                                ),
                        );
                    let mut _z: *mut zval = (*__ht).c2rust_unnamed.arPacked as *mut zval;
                    while crate::zend_type_core::value_is_positive(_count) {
                        if !((crate::zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int))
                            as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0)
                        {
                            zv = _z;
                            let fresh6 = s;
                            s = s.wrapping_add(1);
                            (*zv).value.lval = (new_opcodes.offset(
                                (*blocks.offset(*(*b).successors.offset(fresh6 as isize) as isize))
                                    .start as isize,
                            )
                                as *mut ::core::ffi::c_char)
                                .offset_from(opline as *mut ::core::ffi::c_char)
                                as ::core::ffi::c_long
                                as zend_long;
                        }
                        _z = (_z as *mut ::core::ffi::c_char).offset(_size as isize) as *mut zval;
                        _count = _count.wrapping_sub(1);
                    }
                    let fresh7 = s;
                    s = s.wrapping_add(1);
                    (*opline).extended_value = (new_opcodes.offset(
                        (*blocks.offset(*(*b).successors.offset(fresh7 as isize) as isize)).start
                            as isize,
                    ) as *mut ::core::ffi::c_char)
                        .offset_from(opline as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long
                        as uint32_t;
                }
                _ => {}
            }
        }
        b = b.offset(1);
    }
    if crate::zend_type_core::value_is_nonzero((*op_array).last_try_catch) {
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut map: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
        let mut use_heap: bool = false;
        use_heap = ((::core::mem::size_of::<uint32_t>() as usize)
            .wrapping_mul((*op_array).last_try_catch as usize)
            > (32 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as usize)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0;
        map = (if crate::zend_type_core::value_is_nonzero(use_heap as ::core::ffi::c_int) {
            if 0 != 0 {
                if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 8 as usize
                {
                    _emalloc_8()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 16 as usize
                {
                    _emalloc_16()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 24 as usize
                {
                    _emalloc_24()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 32 as usize
                {
                    _emalloc_32()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 40 as usize
                {
                    _emalloc_40()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 48 as usize
                {
                    _emalloc_48()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 56 as usize
                {
                    _emalloc_56()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 64 as usize
                {
                    _emalloc_64()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 80 as usize
                {
                    _emalloc_80()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 96 as usize
                {
                    _emalloc_96()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 112 as usize
                {
                    _emalloc_112()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 128 as usize
                {
                    _emalloc_128()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 160 as usize
                {
                    _emalloc_160()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 192 as usize
                {
                    _emalloc_192()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 224 as usize
                {
                    _emalloc_224()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 256 as usize
                {
                    _emalloc_256()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 320 as usize
                {
                    _emalloc_320()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 384 as usize
                {
                    _emalloc_384()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 448 as usize
                {
                    _emalloc_448()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 512 as usize
                {
                    _emalloc_512()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 640 as usize
                {
                    _emalloc_640()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 768 as usize
                {
                    _emalloc_768()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 896 as usize
                {
                    _emalloc_896()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 1024 as usize
                {
                    _emalloc_1024()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 1280 as usize
                {
                    _emalloc_1280()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 1536 as usize
                {
                    _emalloc_1536()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 1792 as usize
                {
                    _emalloc_1792()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 2048 as usize
                {
                    _emalloc_2048()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 2560 as usize
                {
                    _emalloc_2560()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= 3072 as usize
                {
                    _emalloc_3072()
                } else if (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize)
                    <= ZEND_MM_MAX_LARGE_SIZE
                {
                    _emalloc_large(
                        (::core::mem::size_of::<uint32_t>() as size_t)
                            .wrapping_mul((*op_array).last_try_catch as size_t),
                    )
                } else {
                    _emalloc_huge(
                        (::core::mem::size_of::<uint32_t>() as size_t)
                            .wrapping_mul((*op_array).last_try_catch as size_t),
                    )
                }
            } else {
                _emalloc(
                    (::core::mem::size_of::<uint32_t>() as size_t)
                        .wrapping_mul((*op_array).last_try_catch as size_t),
                )
            }
        } else {
            alloca_allocations.push(::std::vec::from_elem(
                0,
                (::core::mem::size_of::<uint32_t>() as usize)
                    .wrapping_mul((*op_array).last_try_catch as usize) as usize,
            ));
            alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void
        }) as *mut uint32_t;
        i = 0 as ::core::ffi::c_int;
        j = 0 as ::core::ffi::c_int;
        while i < (*op_array).last_try_catch {
            if (*blocks.offset(
                *(*cfg)
                    .map
                    .offset((*(*op_array).try_catch_array.offset(i as isize)).try_op as isize)
                    as isize,
            )).flags & ZEND_BB_REACHABLE as uint32_t != 0
            {
                *map.offset(i as isize) = j as uint32_t;
                (*(*op_array).try_catch_array.offset(j as isize)).try_op = (*blocks.offset(
                    *(*cfg)
                        .map
                        .offset((*(*op_array).try_catch_array.offset(i as isize)).try_op as isize)
                        as isize,
                ))
                .start;
                if (*(*op_array).try_catch_array.offset(i as isize)).catch_op != 0 {
                    (*(*op_array).try_catch_array.offset(j as isize)).catch_op =
                        (*blocks.offset(*(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i as isize)).catch_op as isize,
                        ) as isize))
                        .start;
                } else {
                    (*(*op_array).try_catch_array.offset(j as isize)).catch_op = 0 as uint32_t;
                }
                if (*(*op_array).try_catch_array.offset(i as isize)).finally_op != 0 {
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_op = (*blocks
                        .offset(*(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i as isize)).finally_op as isize,
                        ) as isize))
                    .start;
                } else {
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_op = 0 as uint32_t;
                }
                if (*(*op_array).try_catch_array.offset(i as isize)).finally_end == 0 {
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_end = 0 as uint32_t;
                } else {
                    (*(*op_array).try_catch_array.offset(j as isize)).finally_end = (*blocks
                        .offset(*(*cfg).map.offset(
                            (*(*op_array).try_catch_array.offset(i as isize)).finally_end as isize,
                        ) as isize))
                    .start;
                }
                j += 1;
            }
            i += 1;
        }
        if i != j {
            (*op_array).last_try_catch = j;
            if j == 0 as ::core::ffi::c_int {
                _efree((*op_array).try_catch_array as *mut ::core::ffi::c_void);
                (*op_array).try_catch_array = ::core::ptr::null_mut::<zend_try_catch_element>();
            }
            if crate::zend_type_core::flags_any_set((*op_array).fn_flags, ZEND_ACC_HAS_FINALLY_BLOCK as uint32_t) {
                let mut opline_0: *mut zend_op = new_opcodes;
                let mut end_1: *mut zend_op = opline_0.offset(len as isize);
                while opline_0 < end_1 {
                    if (*opline_0).opcode as ::core::ffi::c_int == ZEND_FAST_RET
                        && (*opline_0).op2.num != -(1 as ::core::ffi::c_int) as uint32_t
                        && (*opline_0).op2.num < j as uint32_t
                    {
                        (*opline_0).op2.num = *map.offset((*opline_0).op2.num as isize);
                    }
                    opline_0 = opline_0.offset(1);
                }
            }
        }
        if use_heap as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            _efree(map as *mut ::core::ffi::c_void);
        }
    }
    memset(
        (*cfg).map as *mut ::core::ffi::c_void,
        -(1 as ::core::ffi::c_int),
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((*op_array).last as size_t),
    );
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while n < (*cfg).blocks_count {
        if (*(*cfg).blocks.offset(n as isize)).flags
            & (ZEND_BB_REACHABLE as uint32_t | ZEND_BB_UNREACHABLE_FREE as uint32_t)
            != 0
        {
            *(*cfg)
                .map
                .offset((*(*cfg).blocks.offset(n as isize)).start as isize) = n as uint32_t;
        }
        n += 1;
    }
}
#[inline(always)]
unsafe extern "C" fn get_target_block(
    mut cfg: *const zend_cfg,
    mut block: *mut zend_basic_block,
    mut n: ::core::ffi::c_int,
    mut opt_count: *mut uint32_t,
) -> *mut zend_basic_block {
    let mut b: ::core::ffi::c_int = 0;
    let mut target_block: *mut zend_basic_block = (*cfg)
        .blocks
        .offset(*(*block).successors.offset(n as isize) as isize);
    if crate::zend_type_core::value_is_zero((*target_block).len)
        && crate::zend_type_core::flags_are_clear((*target_block).flags, ZEND_BB_PROTECTED as uint32_t)
    {
        loop {
            b = *(*target_block)
                .successors
                .offset(0 as ::core::ffi::c_int as isize);
            target_block = (*cfg).blocks.offset(b as isize);
            if !(crate::zend_type_core::value_is_zero((*target_block).len)
                && crate::zend_type_core::flags_are_clear((*target_block).flags, ZEND_BB_PROTECTED as uint32_t))
            {
                break;
            }
        }
        *(*block).successors.offset(n as isize) = b;
        *opt_count = (*opt_count).wrapping_add(1);
    }
    return target_block;
}
#[inline(always)]
unsafe extern "C" fn get_follow_block(
    mut cfg: *const zend_cfg,
    mut block: *mut zend_basic_block,
    mut n: ::core::ffi::c_int,
    mut opt_count: *mut uint32_t,
) -> *mut zend_basic_block {
    let mut b: ::core::ffi::c_int = 0;
    let mut target_block: *mut zend_basic_block = (*cfg)
        .blocks
        .offset(*(*block).successors.offset(n as isize) as isize);
    if crate::zend_type_core::value_is_zero((*target_block).len)
        && crate::zend_type_core::flags_are_clear((*target_block).flags, ZEND_BB_PROTECTED as uint32_t)
    {
        loop {
            b = *(*target_block)
                .successors
                .offset(0 as ::core::ffi::c_int as isize);
            target_block = (*cfg).blocks.offset(b as isize);
            if !(crate::zend_type_core::value_is_zero((*target_block).len)
                && crate::zend_type_core::flags_are_clear((*target_block).flags, ZEND_BB_PROTECTED as uint32_t))
            {
                break;
            }
        }
        *(*block).successors.offset(n as isize) = b;
        *opt_count = (*opt_count).wrapping_add(1);
    }
    return target_block;
}
#[inline(always)]
unsafe extern "C" fn get_next_block(
    mut cfg: *const zend_cfg,
    mut block: *mut zend_basic_block,
) -> *mut zend_basic_block {
    let mut next_block: *mut zend_basic_block = block.offset(1 as ::core::ffi::c_int as isize);
    let mut end: *mut zend_basic_block = (*cfg).blocks.offset((*cfg).blocks_count as isize);
    loop {
        if next_block == end {
            return ::core::ptr::null_mut::<zend_basic_block>();
        } else {
            if crate::zend_type_core::flags_any_set((*next_block).flags, ZEND_BB_REACHABLE as uint32_t) {
                break;
            }
            next_block = next_block.offset(1);
        }
    }
    while crate::zend_type_core::value_is_zero((*next_block).len)
        && (*next_block).flags & (ZEND_BB_TARGET | ZEND_BB_PROTECTED) as uint32_t == 0
    {
        next_block = (*cfg).blocks.offset(
            *(*next_block)
                .successors
                .offset(0 as ::core::ffi::c_int as isize) as isize,
        );
    }
    return next_block;
}
#[inline(always)]
unsafe extern "C" fn in_hitlist(
    mut target: ::core::ffi::c_int,
    mut jmp_hitlist: *mut ::core::ffi::c_int,
    mut jmp_hitlist_count: ::core::ffi::c_int,
) -> bool {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < jmp_hitlist_count {
        if *jmp_hitlist.offset(i as isize) == target {
            return 1 as ::core::ffi::c_int != 0;
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn zend_jmp_optimization(
    mut block: *mut zend_basic_block,
    mut op_array: *mut zend_op_array,
    mut cfg: *const zend_cfg,
    mut jmp_hitlist: *mut ::core::ffi::c_int,
    mut opt_count: *mut uint32_t,
) {
    let mut target_block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut follow_block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut next_block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut last_op: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut target: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut next: ::core::ffi::c_int = 0;
    let mut jmp_hitlist_count: ::core::ffi::c_int = 0;
    if crate::zend_type_core::value_is_zero((*block).len) {
        return;
    }
    last_op = (*op_array)
        .opcodes
        .offset((*block).start as isize)
        .offset((*block).len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize)) as *mut zend_op;
    match (*last_op).opcode as ::core::ffi::c_int {
        ZEND_JMP => {
            jmp_hitlist_count = 0 as ::core::ffi::c_int;
            target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            while crate::zend_type_core::value_is_one((*target_block).len) {
                target = (*op_array).opcodes.offset((*target_block).start as isize) as *mut zend_op;
                if !((*target).opcode as ::core::ffi::c_int == ZEND_JMP) {
                    break;
                }
                next = *(*target_block)
                    .successors
                    .offset(0 as ::core::ffi::c_int as isize);
                if !(!in_hitlist(next, jmp_hitlist, jmp_hitlist_count) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
                {
                    break;
                }
                let fresh8 = jmp_hitlist_count;
                jmp_hitlist_count = jmp_hitlist_count + 1;
                *jmp_hitlist.offset(fresh8 as isize) = next;
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = next;
                *opt_count = (*opt_count).wrapping_add(1);
                target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            }
            next_block = get_next_block(cfg, block);
            if target_block == next_block {
                (*last_op).opcode = ZEND_NOP as uint8_t;
                (*last_op).op1_type = IS_UNUSED as uint8_t;
                (*last_op).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*last_op).op2_type = IS_UNUSED as uint8_t;
                (*last_op).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                (*last_op).result_type = IS_UNUSED as uint8_t;
                (*last_op).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                *opt_count = (*opt_count).wrapping_add(1);
                (*block).len = (*block).len.wrapping_sub(1);
            } else if crate::zend_type_core::value_is_one((*target_block).len) {
                target = (*op_array).opcodes.offset((*target_block).start as isize) as *mut zend_op;
                if ((*target).opcode as ::core::ffi::c_int == ZEND_RETURN
                    || (*target).opcode as ::core::ffi::c_int == ZEND_RETURN_BY_REF
                    || (*target).opcode as ::core::ffi::c_int == ZEND_GENERATOR_RETURN)
                    && crate::zend_type_core::flags_are_clear((*op_array).fn_flags, ZEND_ACC_HAS_FINALLY_BLOCK as uint32_t)
                {
                    *last_op = *target;
                    if (*last_op).op1_type as ::core::ffi::c_int == IS_CONST {
                        let mut zv: zval = _zval_struct {
                            value: _zend_value { lval: 0 },
                            u1: C2RustUnnamed_0 { type_info: 0 },
                            u2: C2RustUnnamed { next: 0 },
                        };
                        let mut _z1: *mut zval = &raw mut zv;
                        let mut _z2: *const zval = (*op_array)
                            .literals
                            .offset((*last_op).op1.constant as isize)
                            as *mut zval;
                        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
                        let mut _t: uint32_t = (*_z2).u1.type_info;
                        (*_z1).value.counted = _gc;
                        (*_z1).u1.type_info = _t;
                        if crate::zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
                            zend_gc_addref(&raw mut (*_gc).gc);
                        }
                        (*last_op).op1.constant =
                            zend_optimizer_add_literal(op_array, &raw mut zv) as uint32_t;
                    }
                    (*block).successors_count = 0 as ::core::ffi::c_int;
                    *opt_count = (*opt_count).wrapping_add(1);
                }
            }
        }
        ZEND_JMP_SET | ZEND_COALESCE | ZEND_JMP_NULL => {
            jmp_hitlist_count = 0 as ::core::ffi::c_int;
            target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            while crate::zend_type_core::value_is_one((*target_block).len) {
                target = (*op_array).opcodes.offset((*target_block).start as isize) as *mut zend_op;
                if !((*target).opcode as ::core::ffi::c_int == ZEND_JMP) {
                    break;
                }
                next = *(*target_block)
                    .successors
                    .offset(0 as ::core::ffi::c_int as isize);
                if !(!in_hitlist(next, jmp_hitlist, jmp_hitlist_count) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
                {
                    break;
                }
                let fresh9 = jmp_hitlist_count;
                jmp_hitlist_count = jmp_hitlist_count + 1;
                *jmp_hitlist.offset(fresh9 as isize) = next;
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = next;
                *opt_count = (*opt_count).wrapping_add(1);
                target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            }
        }
        ZEND_JMPZ | ZEND_JMPNZ => {
            jmp_hitlist_count = 0 as ::core::ffi::c_int;
            target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            while crate::zend_type_core::value_is_one((*target_block).len) {
                target = (*op_array).opcodes.offset((*target_block).start as isize) as *mut zend_op;
                if (*target).opcode as ::core::ffi::c_int == ZEND_JMP {
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                } else if (*target).opcode as ::core::ffi::c_int
                    == (*last_op).opcode as ::core::ffi::c_int
                    && ((*target).op1_type as ::core::ffi::c_int
                        == (*last_op).op1_type as ::core::ffi::c_int
                        && (*target).op1.var == (*last_op).op1.var)
                {
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                } else {
                    if !((*target).opcode as ::core::ffi::c_int
                        == (if (*last_op).opcode as ::core::ffi::c_int == ZEND_JMPZ {
                            ZEND_JMPNZ
                        } else {
                            ZEND_JMPZ
                        })
                        && ((*target).op1_type as ::core::ffi::c_int
                            == (*last_op).op1_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).op1.var))
                    {
                        break;
                    }
                    next = *(*target_block)
                        .successors
                        .offset(1 as ::core::ffi::c_int as isize);
                }
                if !(!in_hitlist(next, jmp_hitlist, jmp_hitlist_count) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
                {
                    break;
                }
                let fresh10 = jmp_hitlist_count;
                jmp_hitlist_count = jmp_hitlist_count + 1;
                *jmp_hitlist.offset(fresh10 as isize) = next;
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = next;
                *opt_count = (*opt_count).wrapping_add(1);
                target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            }
            follow_block = get_follow_block(cfg, block, 1 as ::core::ffi::c_int, opt_count);
            if target_block == follow_block {
                zend_optimizer_convert_to_free_op1(op_array, last_op as *mut zend_op);
                if (*last_op).opcode as ::core::ffi::c_int == ZEND_NOP {
                    (*block).len = (*block).len.wrapping_sub(1);
                }
                (*block).successors_count = 1 as ::core::ffi::c_int;
                *opt_count = (*opt_count).wrapping_add(1);
            } else if crate::zend_type_core::value_is_one((*follow_block).len) {
                target = (*op_array).opcodes.offset((*follow_block).start as isize) as *mut zend_op;
                if (*target).opcode as ::core::ffi::c_int == ZEND_JMP {
                    if *(*block).successors.offset(0 as ::core::ffi::c_int as isize)
                        == *(*follow_block)
                            .successors
                            .offset(0 as ::core::ffi::c_int as isize)
                    {
                        zend_optimizer_convert_to_free_op1(op_array, last_op as *mut zend_op);
                        if (*last_op).opcode as ::core::ffi::c_int == ZEND_NOP {
                            (*block).len = (*block).len.wrapping_sub(1);
                        }
                        *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                            follow_block.offset_from((*cfg).blocks) as ::core::ffi::c_long
                                as ::core::ffi::c_int;
                        (*block).successors_count = 1 as ::core::ffi::c_int;
                        *opt_count = (*opt_count).wrapping_add(1);
                    } else if (*follow_block).flags
                        & (ZEND_BB_TARGET | ZEND_BB_PROTECTED) as uint32_t
                        == 0
                    {
                        next_block = get_next_block(cfg, follow_block);
                        if target_block == next_block {
                            (*last_op).opcode =
                                (if (*last_op).opcode as ::core::ffi::c_int == ZEND_JMPZ {
                                    ZEND_JMPNZ
                                } else {
                                    ZEND_JMPZ
                                }) as uint8_t;
                            *(*block).successors.offset(0 as ::core::ffi::c_int as isize) =
                                *(*follow_block)
                                    .successors
                                    .offset(0 as ::core::ffi::c_int as isize);
                            *(*block).successors.offset(1 as ::core::ffi::c_int as isize) =
                                next_block.offset_from((*cfg).blocks) as ::core::ffi::c_long
                                    as ::core::ffi::c_int;
                            (*follow_block).flags = ((*follow_block).flags as ::core::ffi::c_uint
                                & !ZEND_BB_REACHABLE)
                                as uint32_t;
                            (*target).opcode = ZEND_NOP as uint8_t;
                            (*target).op1_type = IS_UNUSED as uint8_t;
                            (*target).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*target).op2_type = IS_UNUSED as uint8_t;
                            (*target).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*target).result_type = IS_UNUSED as uint8_t;
                            (*target).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                            (*follow_block).len = 0 as uint32_t;
                            (*next_block).flags |= ZEND_BB_FOLLOW as uint32_t;
                        }
                    }
                }
            }
        }
        ZEND_JMPNZ_EX | ZEND_JMPZ_EX => {
            jmp_hitlist_count = 0 as ::core::ffi::c_int;
            target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            while crate::zend_type_core::value_is_one((*target_block).len) {
                target = (*op_array).opcodes.offset((*target_block).start as isize) as *mut zend_op;
                if (*target).opcode as ::core::ffi::c_int == ZEND_JMP {
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                } else if (*target).opcode as ::core::ffi::c_int
                    == (*last_op).opcode as ::core::ffi::c_int - 3 as ::core::ffi::c_int
                    && ((*target).op1_type as ::core::ffi::c_int
                        == (*last_op).result_type as ::core::ffi::c_int
                        && (*target).op1.var == (*last_op).result.var
                        || (*target).op1_type as ::core::ffi::c_int
                            == (*last_op).op1_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).op1.var)
                {
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                } else if (*target).opcode as ::core::ffi::c_int
                    == (*last_op).opcode as ::core::ffi::c_int
                    && (*target).result.var == (*last_op).result.var
                    && ((*target).op1_type as ::core::ffi::c_int
                        == (*last_op).result_type as ::core::ffi::c_int
                        && (*target).op1.var == (*last_op).result.var
                        || (*target).op1_type as ::core::ffi::c_int
                            == (*last_op).op1_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).op1.var)
                {
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                } else if (*target).opcode as ::core::ffi::c_int
                    == (if (*last_op).opcode as ::core::ffi::c_int == ZEND_JMPZ_EX {
                        ZEND_JMPNZ
                    } else {
                        ZEND_JMPZ
                    })
                    && ((*target).op1_type as ::core::ffi::c_int
                        == (*last_op).result_type as ::core::ffi::c_int
                        && (*target).op1.var == (*last_op).result.var
                        || (*target).op1_type as ::core::ffi::c_int
                            == (*last_op).op1_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).op1.var)
                {
                    next = *(*target_block)
                        .successors
                        .offset(1 as ::core::ffi::c_int as isize);
                } else if (*target).opcode as ::core::ffi::c_int
                    == (if (*last_op).opcode as ::core::ffi::c_int == ZEND_JMPZ_EX {
                        ZEND_JMPNZ_EX
                    } else {
                        ZEND_JMPZ_EX
                    })
                    && (*target).result.var == (*last_op).result.var
                    && ((*target).op1_type as ::core::ffi::c_int
                        == (*last_op).result_type as ::core::ffi::c_int
                        && (*target).op1.var == (*last_op).result.var
                        || (*target).op1_type as ::core::ffi::c_int
                            == (*last_op).op1_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).op1.var)
                {
                    next = *(*target_block)
                        .successors
                        .offset(1 as ::core::ffi::c_int as isize);
                } else {
                    if !((*target).opcode as ::core::ffi::c_int == ZEND_BOOL
                        && ((*target).op1_type as ::core::ffi::c_int
                            == (*last_op).result_type as ::core::ffi::c_int
                            && (*target).op1.var == (*last_op).result.var
                            || (*target).op1_type as ::core::ffi::c_int
                                == (*last_op).op1_type as ::core::ffi::c_int
                                && (*target).op1.var == (*last_op).op1.var))
                    {
                        break;
                    }
                    (*last_op).result.var = (*target).result.var;
                    next = *(*target_block)
                        .successors
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                if !(!in_hitlist(next, jmp_hitlist, jmp_hitlist_count) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    != 0)
                {
                    break;
                }
                let fresh11 = jmp_hitlist_count;
                jmp_hitlist_count = jmp_hitlist_count + 1;
                *jmp_hitlist.offset(fresh11 as isize) = next;
                *(*block).successors.offset(0 as ::core::ffi::c_int as isize) = next;
                *opt_count = (*opt_count).wrapping_add(1);
                target_block = get_target_block(cfg, block, 0 as ::core::ffi::c_int, opt_count);
            }
            follow_block = get_follow_block(cfg, block, 1 as ::core::ffi::c_int, opt_count);
            if target_block == follow_block {
                (*last_op).opcode = ZEND_BOOL as uint8_t;
                (*last_op).op2.num = 0 as uint32_t;
                (*block).successors_count = 1 as ::core::ffi::c_int;
                *opt_count = (*opt_count).wrapping_add(1);
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn zend_t_usage(
    mut cfg: *mut zend_cfg,
    mut op_array: *mut zend_op_array,
    mut used_ext: zend_bitset,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut n: ::core::ffi::c_int = 0;
    let mut block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut next_block: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut var_num: uint32_t = 0;
    let mut bitset_len: uint32_t = 0;
    let mut usage: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut defined_here: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut checkpoint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut opline: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    let mut end: *mut zend_op = ::core::ptr::null_mut::<zend_op>();
    if crate::zend_type_core::value_is_zero((*op_array).T) {
        return;
    }
    checkpoint = zend_arena_checkpoint((*ctx).arena);
    bitset_len = zend_bitset_len(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T));
    defined_here = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (bitset_len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    ) as zend_bitset;
    zend_bitset_clear(defined_here, bitset_len);
    n = 1 as ::core::ffi::c_int;
    while n < (*cfg).blocks_count {
        block = (*cfg).blocks.offset(n as isize);
        if !(crate::zend_type_core::flags_are_clear((*block).flags, ZEND_BB_REACHABLE as uint32_t)) {
            opline = (*op_array).opcodes.offset((*block).start as isize) as *mut zend_op;
            end = opline.offset((*block).len as isize);
            if crate::zend_type_core::flags_are_clear((*block).flags, ZEND_BB_FOLLOW as uint32_t)
                || crate::zend_type_core::flags_any_set((*block).flags, ZEND_BB_TARGET as uint32_t)
            {
                zend_bitset_clear(defined_here, bitset_len);
            }
            while opline < end {
                if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
                    var_num = ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t;
                    if !zend_bitset_in(defined_here, var_num) {
                        zend_bitset_incl(used_ext, var_num);
                    }
                }
                if (*opline).op2_type as ::core::ffi::c_int == IS_VAR {
                    var_num = ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t;
                    if (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_R
                        || (*opline).opcode as ::core::ffi::c_int == ZEND_FE_FETCH_RW
                    {
                        zend_bitset_incl(defined_here, var_num);
                    } else if !zend_bitset_in(defined_here, var_num) {
                        zend_bitset_incl(used_ext, var_num);
                    }
                } else if (*opline).op2_type as ::core::ffi::c_int == IS_TMP_VAR {
                    var_num = ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t;
                    if !zend_bitset_in(defined_here, var_num) {
                        zend_bitset_incl(used_ext, var_num);
                    }
                }
                if (*opline).result_type as ::core::ffi::c_int == IS_VAR {
                    var_num = ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t;
                    zend_bitset_incl(defined_here, var_num);
                } else if (*opline).result_type as ::core::ffi::c_int == IS_TMP_VAR {
                    var_num = ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t;
                    match (*opline).opcode as ::core::ffi::c_int {
                        ZEND_ADD_ARRAY_ELEMENT | ZEND_ADD_ARRAY_UNPACK | ZEND_ROPE_ADD => {
                            if !zend_bitset_in(defined_here, var_num) {
                                zend_bitset_incl(used_ext, var_num);
                            }
                        }
                        _ => {
                            zend_bitset_incl(defined_here, var_num);
                        }
                    }
                }
                opline = opline.offset(1);
            }
        }
        n += 1;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_BLOCK_PASS_VARS as zend_long) {
        let mut printed: bool = 0 as ::core::ffi::c_int != 0;
        let mut i: uint32_t = 0;
        i = (*op_array).last_var as uint32_t;
        while i < (*op_array).T {
            if zend_bitset_in(used_ext, i) {
                if !printed {
                    fprintf(
                        stderr,
                        b"NON-LOCAL-VARS: %d\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                    );
                    printed = 1 as ::core::ffi::c_int != 0;
                } else {
                    fprintf(
                        stderr,
                        b", %d\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        if printed {
            fprintf(stderr, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    usage = defined_here;
    next_block = ::core::ptr::null_mut::<zend_basic_block>();
    n = (*cfg).blocks_count;
    while n > 0 as ::core::ffi::c_int {
        n -= 1;
        block = (*cfg).blocks.offset(n as isize);
        if (*block).flags & ZEND_BB_REACHABLE as uint32_t == 0 || crate::zend_type_core::value_is_zero((*block).len) {
            continue;
        }
        end = (*op_array).opcodes.offset((*block).start as isize) as *mut zend_op;
        opline = end
            .offset((*block).len as isize)
            .offset(-(1 as ::core::ffi::c_int as isize));
        if crate::zend_type_core::ptr_is_absent(next_block.is_null())
            || crate::zend_type_core::flags_are_clear((*next_block).flags, ZEND_BB_FOLLOW as uint32_t)
            || crate::zend_type_core::flags_any_set((*next_block).flags, ZEND_BB_TARGET as uint32_t)
        {
            zend_bitset_copy(usage, used_ext, bitset_len);
        } else if (*block).successors_count > 1 as ::core::ffi::c_int {
            zend_bitset_union(usage, used_ext, bitset_len);
        }
        next_block = block;
        while opline >= end {
            if (*opline).result_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
                if !zend_bitset_in(
                    usage,
                    ((*opline).result.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                ) {
                    match (*opline).opcode as ::core::ffi::c_int {
                        ZEND_ASSIGN_OP
                        | ZEND_ASSIGN_DIM_OP
                        | ZEND_ASSIGN_OBJ_OP
                        | ZEND_ASSIGN_STATIC_PROP_OP
                        | ZEND_PRE_INC
                        | ZEND_PRE_DEC
                        | ZEND_ASSIGN
                        | ZEND_ASSIGN_REF
                        | ZEND_DO_FCALL
                        | ZEND_DO_ICALL
                        | ZEND_DO_UCALL
                        | ZEND_DO_FCALL_BY_NAME => {
                            (*opline).result_type = IS_UNUSED as uint8_t;
                        }
                        ZEND_POST_INC
                        | ZEND_POST_DEC
                        | ZEND_POST_INC_OBJ
                        | ZEND_POST_DEC_OBJ
                        | ZEND_POST_INC_STATIC_PROP
                        | ZEND_POST_DEC_STATIC_PROP => {
                            (*opline).opcode = ((*opline).opcode as ::core::ffi::c_int
                                - 2 as ::core::ffi::c_int)
                                as uint8_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                        }
                        ZEND_QM_ASSIGN | ZEND_BOOL | ZEND_BOOL_NOT => {
                            zend_optimizer_convert_to_free_op1(op_array, opline as *mut zend_op);
                        }
                        ZEND_JMPZ_EX | ZEND_JMPNZ_EX => {
                            (*opline).opcode = ((*opline).opcode as ::core::ffi::c_int
                                - 3 as ::core::ffi::c_int)
                                as uint8_t;
                            (*opline).result_type = IS_UNUSED as uint8_t;
                            (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        }
                        ZEND_ADD_ARRAY_ELEMENT | ZEND_ADD_ARRAY_UNPACK | ZEND_ROPE_ADD => {
                            zend_bitset_incl(
                                usage,
                                ((*opline).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t,
                            );
                        }
                        _ => {}
                    }
                } else {
                    match (*opline).opcode as ::core::ffi::c_int {
                        ZEND_ADD_ARRAY_ELEMENT | ZEND_ADD_ARRAY_UNPACK | ZEND_ROPE_ADD => {}
                        _ => {
                            zend_bitset_excl(
                                usage,
                                ((*opline).result.var as usize)
                                    .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                    .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                    as uint32_t,
                            );
                        }
                    }
                }
            }
            if (*opline).op2_type as ::core::ffi::c_int == IS_VAR {
                match (*opline).opcode as ::core::ffi::c_int {
                    ZEND_FE_FETCH_R | ZEND_FE_FETCH_RW => {
                        zend_bitset_excl(
                            usage,
                            ((*opline).op2.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t,
                        );
                    }
                    _ => {
                        zend_bitset_incl(
                            usage,
                            ((*opline).op2.var as usize)
                                .wrapping_div(::core::mem::size_of::<zval>() as usize)
                                .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                                as uint32_t,
                        );
                    }
                }
            } else if (*opline).op2_type as ::core::ffi::c_int == IS_TMP_VAR {
                zend_bitset_incl(
                    usage,
                    ((*opline).op2.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            if (*opline).op1_type as ::core::ffi::c_int & (IS_VAR | IS_TMP_VAR) != 0 {
                zend_bitset_incl(
                    usage,
                    ((*opline).op1.var as usize)
                        .wrapping_div(::core::mem::size_of::<zval>() as usize)
                        .wrapping_sub(ZEND_CALL_FRAME_SLOT as usize)
                        as uint32_t,
                );
            }
            opline = opline.offset(-1);
        }
    }
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
}
unsafe extern "C" fn zend_merge_blocks(
    mut op_array: *mut zend_op_array,
    mut cfg: *mut zend_cfg,
    mut opt_count: *mut uint32_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut bb: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut prev: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    i = 0 as ::core::ffi::c_int;
    while i < (*cfg).blocks_count {
        b = (*cfg).blocks.offset(i as isize);
        if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
            if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_FOLLOW as uint32_t)
                && (*b).flags & (ZEND_BB_TARGET | ZEND_BB_PROTECTED) as uint32_t == 0
                && crate::zend_type_core::ptr_is_present(prev.is_null())
                && (*prev).successors_count == 1 as ::core::ffi::c_int
                && *(*prev).successors.offset(0 as ::core::ffi::c_int as isize) == i
            {
                let mut last_op: *mut zend_op = (*op_array)
                    .opcodes
                    .offset((*prev).start as isize)
                    .offset((*prev).len as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize));
                if crate::zend_type_core::value_is_nonzero((*prev).len)
                    && (*last_op).opcode as ::core::ffi::c_int == ZEND_JMP
                {
                    (*last_op).opcode = ZEND_NOP as uint8_t;
                    (*last_op).op1_type = IS_UNUSED as uint8_t;
                    (*last_op).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*last_op).op2_type = IS_UNUSED as uint8_t;
                    (*last_op).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    (*last_op).result_type = IS_UNUSED as uint8_t;
                    (*last_op).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                }
                bb = prev.offset(1 as ::core::ffi::c_int as isize);
                while bb != b {
                    let mut op: *mut zend_op = (*op_array).opcodes.offset((*bb).start as isize);
                    let mut end: *mut zend_op = op.offset((*bb).len as isize);
                    while op < end {
                        if (*op).op1_type as ::core::ffi::c_int == IS_CONST {
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*op).op1.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*op).op1.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                        }
                        if (*op).op2_type as ::core::ffi::c_int == IS_CONST {
                            zval_ptr_dtor_nogc(
                                (*op_array).literals.offset((*op).op2.constant as isize)
                                    as *mut zval,
                            );
                            (*(*op_array).literals.offset((*op).op2.constant as isize))
                                .u1
                                .type_info = IS_NULL as uint32_t;
                        }
                        (*op).opcode = ZEND_NOP as uint8_t;
                        (*op).op1_type = IS_UNUSED as uint8_t;
                        (*op).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*op).op2_type = IS_UNUSED as uint8_t;
                        (*op).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*op).result_type = IS_UNUSED as uint8_t;
                        (*op).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        op = op.offset(1);
                    }
                    (*bb).len = 0 as uint32_t;
                    bb = bb.offset(1);
                }
                (*prev).flags |= (*b).flags & ZEND_BB_EXIT as uint32_t;
                (*prev).len = (*b)
                    .start
                    .wrapping_add((*b).len)
                    .wrapping_sub((*prev).start);
                (*prev).successors_count = (*b).successors_count;
                if (*b).successors != &raw mut (*b).successors_storage as *mut ::core::ffi::c_int {
                    (*prev).successors = (*b).successors;
                    (*b).successors = &raw mut (*b).successors_storage as *mut ::core::ffi::c_int;
                } else {
                    memcpy(
                        (*prev).successors as *mut ::core::ffi::c_void,
                        (*b).successors as *const ::core::ffi::c_void,
                        ((*b).successors_count as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                    );
                }
                (*b).flags = 0 as uint32_t;
                (*b).len = 0 as uint32_t;
                (*b).successors_count = 0 as ::core::ffi::c_int;
                *opt_count = (*opt_count).wrapping_add(1);
            } else {
                prev = b;
            }
        }
        i += 1;
    }
}
pub const PASSES: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_optimize_cfg(
    mut op_array: *mut zend_op_array,
    mut ctx: *mut zend_optimizer_ctx,
) {
    let mut cfg: zend_cfg = _zend_cfg {
        blocks_count: 0,
        edges_count: 0,
        blocks: ::core::ptr::null_mut::<zend_basic_block>(),
        predecessors: ::core::ptr::null_mut::<::core::ffi::c_int>(),
        map: ::core::ptr::null_mut::<uint32_t>(),
        flags: 0,
    };
    let mut blocks: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut end: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut b: *mut zend_basic_block = ::core::ptr::null_mut::<zend_basic_block>();
    let mut pass: ::core::ffi::c_int = 0;
    let mut bitset_len: uint32_t = 0;
    let mut usage: zend_bitset = ::core::ptr::null_mut::<zend_ulong>();
    let mut checkpoint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut Tsource: *mut *mut zend_op = ::core::ptr::null_mut::<*mut zend_op>();
    let mut opt_count: uint32_t = 0;
    let mut jmp_hitlist: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    checkpoint = zend_arena_checkpoint((*ctx).arena);
    zend_build_cfg(&raw mut (*ctx).arena, op_array, 0 as uint32_t, &raw mut cfg);
    if (cfg.blocks_count as uint32_t)
        .wrapping_mul(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T))
        > (64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int)
            as uint32_t
    {
        zend_arena_release(&raw mut (*ctx).arena, checkpoint);
        return;
    }
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_BEFORE_BLOCK_PASS as zend_long) {
        zend_dump_op_array(
            op_array,
            ZEND_DUMP_CFG as uint32_t,
            b"before block pass\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut cfg as *const ::core::ffi::c_void,
        );
    }
    bitset_len = zend_bitset_len(((*op_array).last_var as uint32_t).wrapping_add((*op_array).T));
    Tsource = zend_arena_calloc(
        &raw mut (*ctx).arena,
        ((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t,
        ::core::mem::size_of::<*mut zend_op>() as size_t,
    ) as *mut *mut zend_op;
    usage = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (bitset_len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    ) as zend_bitset;
    jmp_hitlist = zend_arena_alloc(
        &raw mut (*ctx).arena,
        (cfg.blocks_count as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    ) as *mut ::core::ffi::c_int;
    blocks = cfg.blocks;
    end = blocks.offset(cfg.blocks_count as isize);
    pass = 0 as ::core::ffi::c_int;
    while pass < PASSES {
        opt_count = 0 as uint32_t;
        zend_bitset_clear(usage, bitset_len);
        zend_t_usage(&raw mut cfg, op_array, usage, ctx);
        b = blocks;
        while b < end {
            if !(crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_REACHABLE as uint32_t)) {
                if crate::zend_type_core::flags_are_clear((*b).flags, ZEND_BB_FOLLOW as uint32_t)
                    || crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_TARGET as uint32_t)
                {
                    memset(
                        Tsource as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        (((*op_array).last_var as uint32_t).wrapping_add((*op_array).T) as size_t)
                            .wrapping_mul(::core::mem::size_of::<*mut zend_op>() as size_t),
                    );
                }
                zend_optimize_block(
                    b,
                    op_array,
                    usage,
                    &raw mut cfg,
                    Tsource,
                    &raw mut opt_count,
                );
            }
            b = b.offset(1);
        }
        b = blocks;
        while b < end {
            if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_UNREACHABLE_FREE as uint32_t) {
                let mut i: uint32_t = (*b).start;
                while i < (*b).start.wrapping_add((*b).len) {
                    let mut opline: *mut zend_op =
                        (*op_array).opcodes.offset(i as isize) as *mut zend_op;
                    if !zend_optimizer_is_loop_var_free(opline) {
                        (*opline).opcode = ZEND_NOP as uint8_t;
                        (*opline).op1_type = IS_UNUSED as uint8_t;
                        (*opline).op1.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).op2_type = IS_UNUSED as uint8_t;
                        (*opline).op2.num = -(1 as ::core::ffi::c_int) as uint32_t;
                        (*opline).result_type = IS_UNUSED as uint8_t;
                        (*opline).result.num = -(1 as ::core::ffi::c_int) as uint32_t;
                    }
                    i = i.wrapping_add(1);
                }
            }
            if (*b).flags & (ZEND_BB_REACHABLE as uint32_t | ZEND_BB_UNREACHABLE_FREE as uint32_t)
                != 0
            {
                strip_nops(op_array, b);
            }
            b = b.offset(1);
        }
        opt_count = 0 as uint32_t;
        b = blocks;
        while b < end {
            if crate::zend_type_core::flags_any_set((*b).flags, ZEND_BB_REACHABLE as uint32_t) {
                zend_jmp_optimization(b, op_array, &raw mut cfg, jmp_hitlist, &raw mut opt_count);
            }
            b = b.offset(1);
        }
        zend_cfg_remark_reachable_blocks(op_array, &raw mut cfg);
        zend_merge_blocks(op_array, &raw mut cfg, &raw mut opt_count);
        if crate::zend_type_core::value_is_zero(opt_count) {
            break;
        }
        pass += 1;
    }
    assemble_code_blocks(&raw mut cfg, op_array, ctx);
    if crate::zend_type_core::flags_any_set((*ctx).debug_level, ZEND_DUMP_AFTER_BLOCK_PASS as zend_long) {
        zend_dump_op_array(
            op_array,
            (ZEND_DUMP_CFG | ZEND_DUMP_HIDE_UNREACHABLE) as uint32_t,
            b"after block pass\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut cfg as *const ::core::ffi::c_void,
        );
    }
    zend_arena_release(&raw mut (*ctx).arena, checkpoint);
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
